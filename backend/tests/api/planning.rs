//! Boards, moves, subtasks, dates, links, and what staff may see of them.

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

const GENERAL: &str = "00000000-0000-0000-0000-000000000001";

/// Returns the task IDs in one column of the General board, top to bottom.
async fn column(app: &TestApp, token: &str, status: &str) -> Vec<String> {
    let (code, body) = app.get(&format!("/boards/{GENERAL}/tasks"), token).await;
    assert_eq!(code, StatusCode::OK, "{body}");
    body["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|task| task["status"] == status)
        .map(|task| text(&task["id"]))
        .collect()
}

/// Moves a task and returns the reply.
async fn move_to(app: &TestApp, token: &str, id: &str, body: Value) -> Reply {
    app.post(&format!("/tasks/{id}/move"), token, body).await
}

/// Creates a task from the body and returns its ID.
async fn create(app: &TestApp, admin: &str, body: Value) -> String {
    let (status, task) = app.post("/tasks", admin, body).await;
    assert_eq!(status, StatusCode::CREATED, "{task}");
    text(&task["id"])
}

/// Adds a board in a new team that nobody belongs to and returns its ID.
async fn foreign_board(app: &TestApp, admin: &str) -> String {
    let team: Uuid = sqlx::query_scalar("INSERT INTO teams (name) VALUES ('Secret') RETURNING id")
        .fetch_one(&app.state.db)
        .await
        .unwrap();
    let body = json!({ "team_id": team, "name": " Lab " });
    let (status, board) = app.post("/boards", admin, body).await;
    assert_eq!(status, StatusCode::CREATED, "{board}");
    assert_eq!(board["name"], "Lab");
    assert_eq!(board["team_name"], "Secret");
    text(&board["id"])
}

#[sqlx::test]
async fn boards_are_listed_by_team_membership(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let board = foreign_board(&app, &admin).await;
    let (_, all) = app.get("/boards", &admin).await;
    assert_eq!(all["boards"].as_array().unwrap().len(), 2);
    let (_, own) = app.get("/boards", &bond).await;
    assert_eq!(own["boards"].as_array().unwrap().len(), 1);
    assert_eq!(own["boards"][0]["id"], GENERAL);
    let (_, filtered) = app.get(&format!("/boards?team_id={GENERAL}"), &admin).await;
    assert_eq!(filtered["boards"].as_array().unwrap().len(), 1);

    let hidden = app.get(&format!("/boards/{board}/tasks"), &bond).await;
    assert_error(&hidden, StatusCode::NOT_FOUND, "not_found");
    let bad = app.get("/boards?team_id=1", &admin).await;
    assert_error(&bad, StatusCode::BAD_REQUEST, "validation_error");
}

#[sqlx::test]
async fn board_creation_is_checked(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let general = json!({ "team_id": GENERAL, "name": "General" });
    let reply = app.post("/boards", &admin, general.clone()).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");
    let reply = app.post("/boards", &bond, general).await;
    assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    let unknown = json!({ "team_id": Uuid::new_v4(), "name": "X" });
    let reply = app.post("/boards", &admin, unknown).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    for name in ["  ".to_owned(), "x".repeat(101)] {
        let body = json!({ "team_id": GENERAL, "name": name });
        let reply = app.post("/boards", &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}

#[sqlx::test]
async fn board_tasks_are_filtered_and_scoped(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let high = create(&app, &admin, json!({ "title": "A", "priority": "high" })).await;
    let done = create(&app, &admin, json!({ "title": "B", "status": "done" })).await;
    let low = create(&app, &admin, json!({ "title": "C", "priority": "low" })).await;
    app.assign(&admin, std::slice::from_ref(&low), BOND).await;

    let uri = format!("/boards/{GENERAL}/tasks");
    let ids = async |query: &str, token: &str| -> Vec<String> {
        let (_, body) = app.get(&format!("{uri}{query}"), token).await;
        assert_eq!(body["truncated"], false);
        body["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|task| text(&task["id"]))
            .collect()
    };
    assert_eq!(ids("", &admin).await, [high.clone(), low.clone(), done]);
    assert_eq!(ids("?priority=high", &admin).await, [high]);
    let by_email = format!("?assignee_email={BOND}");
    assert_eq!(ids(&by_email, &admin).await, ids("", &bond).await);
    assert_eq!(ids("", &bond).await, [low]);
    let other = format!("?assignee_email={ADMIN}");
    assert!(ids(&other, &bond).await.is_empty());
}

#[sqlx::test]
async fn long_boards_are_truncated(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    sqlx::query(
        "INSERT INTO tasks (title, created_by_id)
         SELECT 'T' || n, (SELECT id FROM users LIMIT 1) FROM generate_series(1, 501) n",
    )
    .execute(&db)
    .await
    .unwrap();
    let (_, body) = app.get(&format!("/boards/{GENERAL}/tasks"), &admin).await;
    assert_eq!(body["tasks"].as_array().unwrap().len(), 500);
    assert_eq!(body["truncated"], true);
}

#[sqlx::test]
async fn moves_place_tasks_where_asked(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 4).await;
    let [a, b, c, d] = [&ids[0], &ids[1], &ids[2], &ids[3]];
    assert_eq!(column(&app, &admin, "todo").await, ids);

    for (moved, target, expected) in [
        (d, json!({ "after_id": a, "before_id": b }), [a, d, b, c]),
        (c, json!({ "before_id": a }), [c, a, d, b]),
        (c, json!({ "after_id": b }), [a, d, b, c]),
        (a, json!({}), [d, b, c, a]),
    ] {
        let mut body = target;
        body["status"] = json!("todo");
        let (status, task) = move_to(&app, &admin, moved, body).await;
        assert_eq!(status, StatusCode::OK, "{task}");
        let expected: Vec<String> = expected.into_iter().cloned().collect();
        assert_eq!(column(&app, &admin, "todo").await, expected);
    }

    let (_, task) = move_to(&app, &admin, b, json!({ "status": "in_review" })).await;
    assert_eq!(task["status"], "in_review");
    let body = json!({ "status": "in_review", "after_id": b });
    move_to(&app, &admin, c, body).await;
    assert_eq!(
        column(&app, &admin, "in_review").await,
        [b.clone(), c.clone()]
    );
}

#[sqlx::test]
async fn neighbours_must_be_in_the_target_column(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 3).await;
    app.assign(&admin, &ids[..1], BOND).await;
    let board = foreign_board(&app, &admin).await;
    let elsewhere = create(&app, &admin, json!({ "title": "E", "board_id": board })).await;
    for body in [
        json!({ "status": "done", "after_id": ids[1] }),
        json!({ "status": "todo", "after_id": ids[0] }),
        json!({ "status": "todo", "before_id": elsewhere }),
        json!({ "status": "todo", "before_id": Uuid::new_v4() }),
        json!({ "status": "archived" }),
    ] {
        let reply = move_to(&app, &admin, &ids[0], body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    // Staff get the same answer for a hidden task as for an unknown one.
    let hidden = json!({ "status": "todo", "after_id": ids[1] });
    let unknown = json!({ "status": "todo", "after_id": Uuid::new_v4() });
    let hidden = move_to(&app, &bond, &ids[0], hidden).await;
    assert_error(&hidden, StatusCode::BAD_REQUEST, "validation_error");
    assert_eq!(hidden, move_to(&app, &bond, &ids[0], unknown).await);
    let reply = move_to(&app, &bond, &ids[1], json!({ "status": "done" })).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let (status, _) = move_to(&app, &bond, &ids[0], json!({ "status": "done" })).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test]
async fn tight_columns_are_spread_in_order(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 4).await;
    sqlx::query("UPDATE tasks SET position = 7")
        .execute(&db)
        .await
        .unwrap();
    let before = column(&app, &admin, "todo").await;
    let moved = ids.iter().find(|id| **id == before[3]).unwrap();
    let body = json!({ "status": "todo", "after_id": before[0] });
    assert_eq!(move_to(&app, &admin, moved, body).await.0, StatusCode::OK);
    let expected = [&before[0], &before[3], &before[1], &before[2]].map(String::clone);
    assert_eq!(column(&app, &admin, "todo").await, expected);
    let distinct: i64 = sqlx::query_scalar("SELECT count(DISTINCT position) FROM tasks")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(distinct, 4);
}

#[sqlx::test]
async fn parallel_moves_and_assignments_keep_one_clear_order(db: PgPool) {
    let app = Arc::new(TestApp::seeded(db.clone()).await);
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 10).await;
    sqlx::query("UPDATE tasks SET position = 7")
        .execute(&db)
        .await
        .unwrap();
    let mut work = tokio::task::JoinSet::new();
    for index in 1..ids.len() {
        let (app, admin, anchor, all) = (app.clone(), admin.clone(), ids[0].clone(), ids.clone());
        work.spawn(async move {
            let body = json!({ "status": "todo", "after_id": anchor });
            let moved = move_to(&app, &admin, &all[index], body).await.0;
            let assigned = app.assign(&admin, &all, BOND).await.0;
            (moved, assigned)
        });
    }
    while let Some(result) = work.join_next().await {
        assert_eq!(result.unwrap(), (StatusCode::OK, StatusCode::OK));
    }
    let order = column(&app, &admin, "todo").await;
    assert_eq!(order.len(), 10);
    let distinct: i64 = sqlx::query_scalar("SELECT count(DISTINCT position) FROM tasks")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(distinct, 10);
}

#[sqlx::test]
async fn completion_time_follows_the_status(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let id = &app.create_tasks(&admin, 1).await[0];
    let uri = format!("/tasks/{id}");
    let (_, done) = move_to(&app, &admin, id, json!({ "status": "done" })).await;
    assert!(done["completed_at"].is_string());
    let (_, renamed) = app.patch(&uri, &admin, json!({ "title": "Same" })).await;
    assert_eq!(renamed["completed_at"], done["completed_at"]);
    let (_, reopened) = app
        .patch(&uri, &admin, json!({ "status": "in_review" }))
        .await;
    assert!(reopened["completed_at"].is_null());
    let (_, done) = app.patch(&uri, &admin, json!({ "status": "done" })).await;
    assert!(done["completed_at"].is_string());
}

#[sqlx::test]
async fn dates_can_be_set_kept_and_cleared(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let dates = json!({ "title": "D", "start_date": "2027-01-10", "due_date": "2027-01-20" });
    let uri = format!("/tasks/{}", create(&app, &admin, dates).await);
    let (_, kept) = app.patch(&uri, &admin, json!({ "title": "D2" })).await;
    assert_eq!(kept["start_date"], "2027-01-10");
    assert_eq!(kept["due_date"], "2027-01-20");
    for body in [
        json!({ "due_date": "2027-01-09" }),
        json!({ "start_date": "2027-01-21" }),
        json!({ "due_date": "2027-02-30" }),
        json!({ "due_date": "+12027-01-01" }),
    ] {
        let reply = app.patch(&uri, &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    let (_, cleared) = app.patch(&uri, &admin, json!({ "start_date": null })).await;
    assert!(cleared["start_date"].is_null());
    assert_eq!(cleared["due_date"], "2027-01-20");
    let backwards = json!({ "title": "X", "start_date": "2027-01-02", "due_date": "2027-01-01" });
    let reply = app.post("/tasks", &admin, backwards).await;
    assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
}

#[sqlx::test]
async fn subtasks_go_one_level_deep_on_one_board(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let board = foreign_board(&app, &admin).await;
    let parent = create(&app, &admin, json!({ "title": "P", "board_id": board })).await;
    let child = create(&app, &admin, json!({ "title": "C", "parent_id": parent })).await;
    let (_, detail) = app.get(&format!("/tasks/{child}"), &admin).await;
    assert_eq!(detail["task"]["board_id"], board.as_str());
    assert_eq!(detail["parent"]["id"], parent.as_str());

    let elsewhere = create(&app, &admin, json!({ "title": "E" })).await;
    let other_parent = create(&app, &admin, json!({ "title": "O", "board_id": board })).await;
    for body in [
        json!({ "title": "X", "parent_id": child }),
        json!({ "title": "X", "parent_id": parent, "board_id": GENERAL }),
    ] {
        let reply = app.post("/tasks", &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    for (task, new_parent) in [
        (&parent, &parent),
        (&parent, &other_parent),
        (&other_parent, &child),
        (&elsewhere, &parent),
    ] {
        let body = json!({ "parent_id": new_parent });
        let reply = app.patch(&format!("/tasks/{task}"), &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    for body in [
        json!({ "title": "X", "parent_id": Uuid::new_v4() }),
        json!({ "title": "X", "board_id": Uuid::new_v4() }),
    ] {
        let reply = app.post("/tasks", &admin, body).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }

    let uri = format!("/tasks/{child}");
    let (_, moved) = app
        .patch(&uri, &admin, json!({ "parent_id": other_parent }))
        .await;
    assert_eq!(moved["parent_id"], other_parent.as_str());
    let (_, freed) = app.patch(&uri, &admin, json!({ "parent_id": null })).await;
    assert!(freed["parent_id"].is_null());
}

#[sqlx::test]
async fn parallel_parent_changes_never_nest_deeper(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    for _ in 0..10 {
        let ids = app.create_tasks(&admin, 3).await;
        let set = async |task: &str, parent: &str| {
            let body = json!({ "parent_id": parent });
            app.patch(&format!("/tasks/{task}"), &admin, body).await.0
        };
        let results = tokio::join!(
            set(&ids[0], &ids[1]),
            set(&ids[1], &ids[2]),
            set(&ids[2], &ids[0])
        );
        let accepted = [results.0, results.1, results.2]
            .iter()
            .filter(|status| **status == StatusCode::OK)
            .count();
        assert_eq!(accepted, 1);
    }
    let nested: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tasks c JOIN tasks p ON p.id = c.parent_id
         WHERE p.parent_id IS NOT NULL",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(nested, 0);
}

#[sqlx::test]
async fn deleting_a_task_removes_its_subtasks_and_clears_caches(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let parent = create(&app, &admin, json!({ "title": "P" })).await;
    let child = create(&app, &admin, json!({ "title": "C", "parent_id": parent })).await;
    app.assign(&admin, std::slice::from_ref(&child), BOND).await;
    app.my_tasks(&bond).await;
    assert_eq!(app.my_tasks(&bond).await, (true, 1));

    let delete = async |token: &str, id: &str| {
        app.send(
            Method::DELETE,
            &format!("/tasks/{id}"),
            token,
            String::new(),
        )
        .await
    };
    assert_error(
        &delete(&bond, &child).await,
        StatusCode::FORBIDDEN,
        "forbidden",
    );
    assert_eq!(delete(&admin, &parent).await.0, StatusCode::NO_CONTENT);
    assert_eq!(app.my_tasks(&bond).await, (false, 0));
    for id in [&parent, &child] {
        let reply = delete(&admin, id).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }
}

#[sqlx::test]
async fn links_read_from_both_sides(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 2).await;
    let uri = |id: &str| format!("/tasks/{id}/links");
    let body = json!({ "target_id": ids[1], "kind": "blocks" });
    let (status, link) = app.post(&uri(&ids[0]), &admin, body.clone()).await;
    assert_eq!(status, StatusCode::CREATED, "{link}");
    assert_eq!(link["relation"], "blocks");
    assert_eq!(link["task"]["id"], ids[1].as_str());
    let (_, detail) = app.get(&format!("/tasks/{}", ids[1]), &admin).await;
    assert_eq!(detail["links"][0]["relation"], "blocked_by");
    assert_eq!(detail["links"][0]["task"]["id"], ids[0].as_str());

    let reverse = json!({ "target_id": ids[0], "kind": "blocks" });
    for (from, body) in [(&ids[0], body.clone()), (&ids[1], reverse)] {
        let reply = app.post(&uri(from), &admin, body).await;
        assert_error(&reply, StatusCode::CONFLICT, "conflict");
    }
    let itself = json!({ "target_id": ids[0], "kind": "relates_to" });
    let reply = app.post(&uri(&ids[0]), &admin, itself).await;
    assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    let unknown = json!({ "target_id": Uuid::new_v4(), "kind": "relates_to" });
    let reply = app.post(&uri(&ids[0]), &admin, unknown).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let reply = app.post(&uri(&ids[0]), &bond, body).await;
    assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");

    let one = format!("{}/{}", uri(&ids[1]), text(&link["id"]));
    let (status, _) = app.send(Method::DELETE, &one, &admin, String::new()).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let reply = app.send(Method::DELETE, &one, &admin, String::new()).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn staff_never_see_relatives_that_are_not_theirs(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let parent = create(&app, &admin, json!({ "title": "Hidden parent" })).await;
    let mine = create(
        &app,
        &admin,
        json!({ "title": "Mine", "parent_id": parent }),
    )
    .await;
    let my_parent = create(&app, &admin, json!({ "title": "My parent" })).await;
    let child = |title| json!({ "title": title, "parent_id": my_parent, "status": "done" });
    create(&app, &admin, child("Hidden child")).await;
    let my_child = create(&app, &admin, child("My child")).await;
    let body = json!({ "target_id": parent, "kind": "relates_to" });
    app.post(&format!("/tasks/{mine}/links"), &admin, body)
        .await;
    let own = [mine.clone(), my_parent.clone(), my_child];
    app.assign(&admin, &own, BOND).await;

    let (_, seen_by_admin) = app.get(&format!("/tasks/{my_parent}"), &admin).await;
    assert_eq!(seen_by_admin["task"]["subtask_count"], 2);

    let mut replies = vec![
        app.get(&format!("/tasks/{mine}"), &bond).await,
        app.get(&format!("/tasks/{my_parent}"), &bond).await,
        app.get(&format!("/boards/{GENERAL}/tasks"), &bond).await,
        app.patch(
            &format!("/tasks/{mine}"),
            &bond,
            json!({ "status": "done" }),
        )
        .await,
        move_to(&app, &bond, &mine, json!({ "status": "todo" })).await,
    ];
    for (status, body) in &replies {
        assert_eq!(*status, StatusCode::OK, "{body}");
        assert!(!body.to_string().contains("Hidden"), "{body}");
        assert!(!body.to_string().contains(&parent), "{body}");
    }
    let detail = replies.remove(1).1;
    assert_eq!(detail["task"]["subtask_count"], 1);
    assert_eq!(detail["task"]["subtasks_done"], 1);
    assert_eq!(detail["subtasks"].as_array().unwrap().len(), 1);
    let reply = app.get(&format!("/tasks/{parent}"), &bond).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn assignees_must_belong_to_the_boards_team(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let board = foreign_board(&app, &admin).await;
    let inside = create(&app, &admin, json!({ "title": "In" })).await;
    let outside = create(&app, &admin, json!({ "title": "Out", "board_id": board })).await;
    let reply = app.assign(&admin, &[inside, outside], BOND).await;
    assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    assert_eq!(app.my_tasks(&bond).await.1, 0);
}

#[sqlx::test]
async fn abandoned_requests_still_finish_and_leave_nothing_behind(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 1).await;
    app.assign(&admin, &ids, BOND).await;
    app.my_tasks(&bond).await;

    // The row lock keeps the request waiting until after the client is gone.
    let mut blocker = db.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM tasks FOR UPDATE")
        .execute(&mut *blocker)
        .await
        .unwrap();
    let uri = format!("/tasks/{}", ids[0]);
    let request = app.patch(&uri, &admin, json!({ "title": "Late" }));
    let abandoned = tokio::time::timeout(std::time::Duration::from_millis(200), request).await;
    assert!(abandoned.is_err());
    assert_eq!(app.state.running.len(), 1);
    blocker.commit().await.unwrap();

    app.state.running.close();
    app.state.running.wait().await;
    let (_, mine) = app.get("/tasks/view-my-tasks", &bond).await;
    assert_eq!(mine["tasks"][0]["title"], "Late");
    assert_eq!(mine["cache"]["hit"], false);
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert_eq!(db.num_idle(), db.size() as usize);
}

#[sqlx::test]
async fn done_tasks_of_former_members_cannot_be_reopened(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 1).await;
    app.assign(&admin, &ids, BOND).await;
    let uri = format!("/tasks/{}", ids[0]);
    app.patch(&uri, &admin, json!({ "status": "done" })).await;
    let bond: Uuid = sqlx::query_scalar("SELECT id FROM users WHERE email = $1")
        .bind(BOND)
        .fetch_one(&db)
        .await
        .unwrap();
    let member = format!("/teams/{GENERAL}/members/{bond}");
    let (status, _) = app
        .send(Method::DELETE, &member, &admin, String::new())
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let open = json!({ "status": "todo" });
    let patched = app.patch(&uri, &admin, open.clone()).await;
    assert_error(&patched, StatusCode::BAD_REQUEST, "validation_error");
    let moved = move_to(&app, &admin, &ids[0], open).await;
    assert_error(&moved, StatusCode::BAD_REQUEST, "validation_error");
    let (_, detail) = app.get(&uri, &admin).await;
    assert_eq!(detail["task"]["status"], "done");
    let (status, _) = app.patch(&uri, &admin, json!({ "title": "Kept" })).await;
    assert_eq!(status, StatusCode::OK);
}
