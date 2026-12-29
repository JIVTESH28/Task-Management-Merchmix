//! Task rules, assignment, notifications and the per-user cache.

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

#[sqlx::test]
async fn full_workflow_matches_the_brief(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 5).await;
    let (_, all) = app.get("/tasks", &admin).await;
    assert_eq!(all["total"], 5);

    let (status, assigned) = app.assign(&admin, &ids[..3], BOND).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(assigned["assigned_count"], 3);
    assert_eq!(assigned["tasks"][0]["assigned_to"], BOND);

    let reply = app.post("/tasks", &bond, json!({ "title": "Mine" })).await;
    assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    assert_eq!(reply.1["error"]["message"], "Only admins can create tasks.");

    let (_, first) = app.get("/tasks/view-my-tasks", &bond).await;
    let (_, second) = app.get("/tasks/view-my-tasks", &bond).await;
    assert_eq!(first["user"], json!({ "email": BOND, "role": "staff" }));
    assert_eq!(first["summary"]["total_assigned_tasks"], 3);
    assert_eq!(first["cache"]["hit"], false);
    assert_eq!(second["cache"]["hit"], true);
    assert_eq!(first["tasks"], second["tasks"]);
    let mut seen: Vec<String> = first["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|task| text(&task["id"]))
        .collect();
    let mut expected = ids[..3].to_vec();
    seen.sort();
    expected.sort();
    assert_eq!(seen, expected);
}

#[sqlx::test]
async fn staff_cannot_use_admin_routes(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let bond = app.login(BOND, BOND_PASSWORD).await;
    for uri in ["/tasks", "/users"] {
        let reply = app.get(uri, &bond).await;
        assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    }
    for uri in ["/tasks", "/tasks/assign"] {
        let reply = app.post(uri, &bond, json!({ "not": "valid" })).await;
        assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    }
}

#[sqlx::test]
async fn creator_comes_from_the_token(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (_, me) = app.get("/auth/me", &admin).await;
    let body = json!({
        "title": "  Brief Q  ", "priority": "high", "status": "in_progress",
        "created_by_id": Uuid::new_v4(), "role": "staff",
    });
    let (status, task) = app.post("/tasks", &admin, body).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["title"], "Brief Q");
    assert_eq!(task["description"], "");
    assert_eq!(task["priority"], "high");
    assert_eq!(task["status"], "in_progress");
    assert!(task["assigned_to"].is_null());
    let creator: Uuid = sqlx::query_scalar("SELECT created_by_id FROM tasks")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(creator.to_string(), text(&me["id"]));
}

#[sqlx::test]
async fn assignment_and_updates_invalidate_the_cache(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 2).await;
    assert_eq!(app.my_tasks(&bond).await, (false, 0));
    assert_eq!(app.my_tasks(&bond).await, (true, 0));

    app.assign(&admin, &ids, BOND).await;
    assert_eq!(app.my_tasks(&bond).await, (false, 2));
    assert_eq!(app.my_tasks(&bond).await, (true, 2));

    let uri = format!("/tasks/{}", ids[0]);
    for (token, change) in [
        (&admin, json!({ "title": "Renamed" })),
        (&bond, json!({ "status": "done" })),
    ] {
        assert_eq!(app.patch(&uri, token, change).await.0, StatusCode::OK);
        assert_eq!(app.my_tasks(&bond).await, (false, 2));
        assert_eq!(app.my_tasks(&bond).await, (true, 2));
    }
    let (_, mine) = app.get("/tasks/view-my-tasks", &bond).await;
    let changed = mine["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["id"] == ids[0].as_str())
        .unwrap();
    assert_eq!(changed["title"], "Renamed");
    assert_eq!(changed["status"], "done");
}

#[sqlx::test]
async fn reassignment_invalidates_both_users(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let (other, other_token) = app.add_general_staff("q@example.com").await;
    let ids = app.create_tasks(&admin, 2).await;
    app.assign(&admin, &ids, BOND).await;
    for token in [&bond, &other_token] {
        app.my_tasks(token).await;
        assert!(app.my_tasks(token).await.0);
    }
    app.assign(&admin, &ids[..1], &other.email).await;
    assert_eq!(app.my_tasks(&bond).await, (false, 1));
    assert_eq!(app.my_tasks(&other_token).await, (false, 1));
}

#[sqlx::test]
async fn slow_reader_cannot_restore_old_data(db: PgPool) {
    let app = TestApp::new(db);
    let (user, _) = app.add_general_staff("q@example.com").await;
    let cache = &app.state.task_cache;
    let old_slot = cache.open(user.id).await.unwrap();
    cache.invalidate([user.id]).await;
    cache.write(&old_slot, &[]).await;
    let new_slot = cache.open(user.id).await.unwrap();
    assert!(cache.read(&new_slot).await.is_none());
    cache.write(&new_slot, &[]).await;
    assert_eq!(cache.read(&new_slot).await, Some(vec![]));
}

#[sqlx::test]
async fn assignment_is_all_or_nothing(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 2).await;

    let with_unknown = [ids[0].clone(), Uuid::new_v4().to_string()];
    let reply = app.assign(&admin, &with_unknown, BOND).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let reply = app.assign(&admin, &ids, "ghost@example.com").await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let reply = app.assign(&admin, &[], BOND).await;
    assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    assert_eq!(app.my_tasks(&bond).await.1, 0);
    let (_, inbox) = app.get("/notifications", &bond).await;
    assert_eq!(inbox["unread_count"], 0);

    let repeated = [ids[0].clone(), ids[0].clone(), ids[1].clone()];
    let (status, body) = app.assign(&admin, &repeated, BOND).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["assigned_count"], 2);
}

#[sqlx::test]
async fn overlapping_assignments_do_not_deadlock(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let (other, other_token) = app.add_general_staff("q@example.com").await;
    let ids = app.create_tasks(&admin, 10).await;
    let reversed: Vec<String> = ids.iter().rev().cloned().collect();
    for _ in 0..5 {
        let (first, second) = tokio::join!(
            app.assign(&admin, &ids, BOND),
            app.assign(&admin, &reversed, &other.email)
        );
        assert_eq!((first.0, second.0), (StatusCode::OK, StatusCode::OK));
    }
    let total = app.my_tasks(&bond).await.1 + app.my_tasks(&other_token).await.1;
    assert_eq!(total, 10);
}

#[sqlx::test]
async fn staff_edit_only_the_status_of_their_own_tasks(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let (_, other_token) = app.add_general_staff("q@example.com").await;
    let ids = app.create_tasks(&admin, 1).await;
    app.assign(&admin, &ids, BOND).await;
    let uri = format!("/tasks/{}", ids[0]);

    let (status, task) = app
        .patch(&uri, &bond, json!({ "status": "in_progress" }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(task["status"], "in_progress");
    assert_eq!(task["assigned_to"], BOND);
    let change = json!({ "status": "done", "title": "Hijack" });
    let reply = app.patch(&uri, &bond, change.clone()).await;
    assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");

    let unknown = format!("/tasks/{}", Uuid::new_v4());
    for body in [json!({ "status": "done" }), change] {
        let hidden = app.patch(&uri, &other_token, body.clone()).await;
        let missing = app.patch(&unknown, &other_token, body).await;
        assert_error(&hidden, StatusCode::NOT_FOUND, "not_found");
        assert_eq!(hidden, missing);
    }
}

#[sqlx::test]
async fn new_assignees_are_notified_once(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 3).await;
    app.assign(&admin, &ids[..2], BOND).await;
    app.assign(&admin, &ids, BOND).await;

    let (_, inbox) = app.get("/notifications", &bond).await;
    assert_eq!(inbox["unread_count"], 3);
    let newest = &inbox["notifications"][0];
    assert_eq!(newest["task_id"], ids[2].as_str());
    assert_eq!(newest["message"], "You were assigned \"Task 3\".");
    assert_eq!(newest["read"], false);

    let (status, body) = app.post("/notifications/read", &admin, json!({})).await;
    assert_eq!((status, body), (StatusCode::NO_CONTENT, json!(null)));
    let (_, inbox) = app.get("/notifications", &bond).await;
    assert_eq!(inbox["unread_count"], 3);
    app.post("/notifications/read", &bond, json!({})).await;
    let (_, inbox) = app.get("/notifications", &bond).await;
    assert_eq!(inbox["unread_count"], 0);
    assert_eq!(inbox["notifications"][0]["read"], true);
}

#[sqlx::test]
async fn task_list_pages_newest_first(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 5).await;
    let (_, page) = app.get("/tasks?limit=2&offset=1", &admin).await;
    assert_eq!(page["total"], 5);
    assert_eq!(page["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(page["tasks"][0]["id"], ids[3].as_str());
    let (_, past_the_end) = app.get("/tasks?offset=50", &admin).await;
    assert_eq!(past_the_end["total"], 5);
    assert_eq!(past_the_end["tasks"], json!([]));
    for query in ["limit=0", "limit=101", "limit=x", "offset=-1"] {
        let reply = app.get(&format!("/tasks?{query}"), &admin).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}
