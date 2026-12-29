//! Admin-defined task statuses.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::*;

const GENERAL: &str = "00000000-0000-0000-0000-000000000001";

/// Adds a status and returns the response.
async fn add(app: &TestApp, token: &str, name: &str, category: &str) -> (StatusCode, Value) {
    let body = json!({ "name": name, "category": category });
    app.post("/statuses", token, body).await
}

/// Deletes a status and returns the response.
async fn remove(app: &TestApp, token: &str, key: &str) -> (StatusCode, Value) {
    let uri = format!("/statuses/{key}");
    app.send(Method::DELETE, &uri, token, String::new()).await
}

/// Returns the status keys in board order, after checking that positions rise.
async fn keys(app: &TestApp, token: &str) -> Vec<String> {
    let (_, body) = app.get("/statuses", token).await;
    let statuses = body["statuses"].as_array().unwrap();
    assert!(statuses.is_sorted_by_key(|status| status["position"].as_i64()));
    statuses.iter().map(|status| text(&status["key"])).collect()
}

#[sqlx::test]
async fn added_status_works_on_boards_and_in_reports(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let (status, body) = add(&app, &admin, " In test ", "active").await;
    assert_eq!(status, StatusCode::CREATED);
    let expected = json!({ "key": "in_test", "name": "In test", "category": "active",
                           "position": 4, "built_in": false });
    assert_eq!(body, expected);
    let order = ["todo", "in_progress", "in_review", "in_test", "done"];
    assert_eq!(keys(&app, &bond).await, order);

    let ids = app.create_tasks(&admin, 2).await;
    app.assign(&admin, &ids, BOND).await;
    app.patch(
        &format!("/tasks/{}", ids[1]),
        &bond,
        json!({ "status": "done" }),
    )
    .await;
    let uri = format!("/tasks/{}/move", ids[0]);
    let (status, moved) = app.post(&uri, &bond, json!({ "status": "in_test" })).await;
    assert_eq!(
        (status, &moved["status"]),
        (StatusCode::OK, &json!("in_test"))
    );
    assert_eq!(moved["completed_at"], Value::Null);

    let (_, board) = app.get(&format!("/boards/{GENERAL}/tasks"), &admin).await;
    let columns: Vec<&Value> = board["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|task| &task["status"])
        .collect();
    assert_eq!(columns, ["in_test", "done"]);
    let (_, report) = app.get("/reports/progress", &admin).await;
    let counts = json!({ "todo": 0, "in_progress": 0, "in_review": 0, "in_test": 1, "done": 1 });
    assert_eq!(report["by_status"], counts);
    assert_eq!(report["completed"], 1);
}

#[sqlx::test]
async fn custom_done_status_completes_the_task(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    add(&app, &admin, "Released", "done").await;
    let body = json!({ "title": "Parent" });
    let (_, parent) = app.post("/tasks", &admin, body).await;
    let body = json!({ "title": "Child", "parent_id": parent["id"], "status": "released" });
    let (_, child) = app.post("/tasks", &admin, body).await;
    assert!(child["completed_at"].is_string());

    let uri = format!("/tasks/{}", text(&child["id"]));
    let (_, reopened) = app.patch(&uri, &admin, json!({ "status": "todo" })).await;
    assert_eq!(reopened["completed_at"], Value::Null);
    let (_, finished) = app
        .patch(&uri, &admin, json!({ "status": "released" }))
        .await;
    let (_, moved) = app
        .post(&format!("{uri}/move"), &admin, json!({ "status": "done" }))
        .await;
    assert!(finished["completed_at"].is_string());
    assert_eq!(moved["completed_at"], finished["completed_at"]);

    app.patch(&uri, &admin, json!({ "status": "released" }))
        .await;
    let uri = format!("/tasks/{}", text(&parent["id"]));
    let (_, detail) = app.get(&uri, &admin).await;
    assert_eq!(detail["task"]["subtasks_done"], 1);
    let (_, report) = app.get("/reports/progress", &admin).await;
    assert_eq!(
        (&report["completed"], &report["total"]),
        (&json!(1), &json!(2))
    );
}

#[sqlx::test]
async fn delete_is_refused_for_built_in_and_used_statuses(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    add(&app, &admin, "Retry", "todo").await;
    let body = json!({ "title": "Task", "status": "retry" });
    let (_, task) = app.post("/tasks", &admin, body).await;
    for key in ["todo", "in_progress", "in_review", "done", "retry"] {
        assert_error(
            &remove(&app, &admin, key).await,
            StatusCode::CONFLICT,
            "conflict",
        );
    }
    let uri = format!("/tasks/{}", text(&task["id"]));
    app.patch(&uri, &admin, json!({ "status": "todo" })).await;
    assert_eq!(
        remove(&app, &admin, "retry").await.0,
        StatusCode::NO_CONTENT
    );
    let gone = remove(&app, &admin, "retry").await;
    assert_error(&gone, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn rename_and_reorder_keep_the_key(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    add(&app, &admin, "In test", "active").await;
    let uri = "/statuses/in_test";
    let body = json!({ "name": "QA", "before_key": "in_progress" });
    let (status, changed) = app.patch(uri, &admin, body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&changed["key"], &changed["name"]),
        (&json!("in_test"), &json!("QA"))
    );
    let order = ["todo", "in_test", "in_progress", "in_review", "done"];
    assert_eq!(keys(&app, &admin).await, order);
    app.patch(uri, &admin, json!({ "before_key": null })).await;
    assert_eq!(keys(&app, &admin).await[4], "in_test");

    let (_, again) = add(&app, &admin, "In test", "active").await;
    assert_eq!(again["key"], "in_test_2");
    for name in ["qa", "to DO"] {
        let taken = add(&app, &admin, name, "active").await;
        assert_error(&taken, StatusCode::CONFLICT, "conflict");
    }
    let taken = app.patch(uri, &admin, json!({ "name": "in TEST" })).await;
    assert_error(&taken, StatusCode::CONFLICT, "conflict");
    for body in [
        json!({}),
        json!({ "name": " " }),
        json!({ "before_key": "nope" }),
    ] {
        let reply = app.patch(uri, &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    let unknown = app
        .patch("/statuses/nope", &admin, json!({ "name": "X" }))
        .await;
    assert_error(&unknown, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn unknown_statuses_are_refused(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let id = app.create_tasks(&admin, 1).await.remove(0);
    for status in ["nope", "Not A Key", "a\0b", ""] {
        let body = json!({ "title": "Task", "status": status });
        let replies = [
            app.post("/tasks", &admin, body.clone()).await,
            app.patch(&format!("/tasks/{id}"), &admin, body.clone())
                .await,
            app.post(&format!("/tasks/{id}/move"), &admin, body).await,
        ];
        for reply in replies {
            assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
        }
    }
}

#[sqlx::test]
async fn limit_and_names_hold_under_parallel_requests(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let same = || add(&app, &admin, "Same", "active");
    let (a, b, c) = tokio::join!(same(), same(), same());
    let created = [a, b, c]
        .iter()
        .filter(|r| r.0 == StatusCode::CREATED)
        .count();
    assert_eq!(created, 1);
    for number in 0..6 {
        add(&app, &admin, &format!("Extra {number}"), "active").await;
    }
    let last = |name| add(&app, &admin, name, "done");
    let (a, b, c) = tokio::join!(last("A"), last("B"), last("C"));
    let replies = [a.0, b.0, c.0];
    let count = |wanted| replies.iter().filter(|status| **status == wanted).count();
    assert_eq!(
        (count(StatusCode::CREATED), count(StatusCode::CONFLICT)),
        (1, 2)
    );
    assert_eq!(keys(&app, &admin).await.len(), 12);
}

#[sqlx::test]
async fn delete_during_a_move_ends_cleanly(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let id = app.create_tasks(&admin, 1).await.remove(0);
    let uri = format!("/tasks/{id}/move");
    for _ in 0..15 {
        add(&app, &admin, "Brief", "active").await;
        let (moved, deleted) = tokio::join!(
            app.post(&uri, &admin, json!({ "status": "brief" })),
            remove(&app, &admin, "brief")
        );
        match (moved.0, deleted.0) {
            (StatusCode::OK, StatusCode::CONFLICT) => {
                app.post(&uri, &admin, json!({ "status": "todo" })).await;
                remove(&app, &admin, "brief").await;
            }
            (StatusCode::BAD_REQUEST, StatusCode::NO_CONTENT) => {}
            other => panic!("unexpected answers {other:?}"),
        }
    }
}

#[sqlx::test]
async fn staff_cannot_change_statuses(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let bond = app.login(BOND, BOND_PASSWORD).await;
    let replies = [
        add(&app, &bond, "Mine", "active").await,
        app.patch("/statuses/todo", &bond, json!({ "name": "X" }))
            .await,
        remove(&app, &bond, "todo").await,
    ];
    for reply in replies {
        assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    }
    let anonymous = app.get("/statuses", "").await;
    assert_error(&anonymous, StatusCode::UNAUTHORIZED, "unauthorized");
}
