//! Teams, membership rules and the race between removal and assignment.

use std::time::Duration;

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

/// Creates a team and returns its ID.
async fn create_team(app: &TestApp, admin: &str, name: &str) -> String {
    let (status, team) = app.post("/teams", admin, json!({ "name": name })).await;
    assert_eq!(status, StatusCode::CREATED, "{team}");
    text(&team["id"])
}

/// Adds one user to the team and returns the reply.
async fn join(app: &TestApp, admin: &str, team: &str, user_id: Uuid) -> Reply {
    let uri = format!("/teams/{team}/members");
    app.post(&uri, admin, json!({ "user_ids": [user_id] }))
        .await
}

/// Removes one user from the team and returns the reply.
async fn leave(app: &TestApp, token: &str, team: &str, user_id: Uuid) -> Reply {
    let uri = format!("/teams/{team}/members/{user_id}");
    app.send(Method::DELETE, &uri, token, String::new()).await
}

/// Inserts a board in the team with one task for the user. Returns the task ID.
async fn insert_task(db: &PgPool, team: &str, user_id: Uuid, status: &str) -> Uuid {
    sqlx::query_scalar(
        "WITH board AS (
             INSERT INTO boards (team_id, name) VALUES ($1::text::uuid, gen_random_uuid()::text)
             RETURNING id
         )
         INSERT INTO tasks (title, status, created_by_id, assigned_to_id, board_id)
         SELECT 'Task', $3::text::task_status, $2, $2, id FROM board
         RETURNING id",
    )
    .bind(team)
    .bind(user_id)
    .bind(status)
    .fetch_one(db)
    .await
    .unwrap()
}

/// Returns one field of every item in a JSON list.
fn pluck(list: &Value, field: &str) -> Vec<String> {
    let items = list.as_array().expect("a list");
    items.iter().map(|item| text(&item[field])).collect()
}

/// Returns the teams the caller sees, leaving out the built-in General team.
async fn visible_teams(app: &TestApp, token: &str) -> Vec<Value> {
    let (_, mut body) = app.get("/teams", token).await;
    let teams = body["teams"].as_array_mut().expect("teams");
    teams.retain(|team| team["name"] != "General");
    teams.clone()
}

#[sqlx::test]
async fn team_routes_check_the_role(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (user, staff) = app.add_staff("q@example.com").await;
    let team = create_team(&app, &admin, "Hidden").await;
    let members = format!("/teams/{team}/members");
    let member = format!("{members}/{}", user.id);
    for (method, uri, staff_status) in [
        (Method::GET, "/teams", StatusCode::OK),
        (Method::POST, "/teams", StatusCode::FORBIDDEN),
        (Method::GET, &members, StatusCode::NOT_FOUND),
        (Method::POST, &members, StatusCode::FORBIDDEN),
        (Method::DELETE, &member, StatusCode::FORBIDDEN),
    ] {
        let body = r#"{"not":"valid"}"#;
        let reply = app.send(method.clone(), uri, "", body.into()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
        let reply = app.send(method.clone(), uri, &staff, body.into()).await;
        assert_eq!(reply.0, staff_status, "{method} {uri}");
    }
}

#[sqlx::test]
async fn staff_see_only_their_own_teams(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (user, staff) = app.add_staff("q@example.com").await;
    let own = create_team(&app, &admin, "Own").await;
    let hidden = create_team(&app, &admin, "Hidden").await;
    assert_eq!(visible_teams(&app, &staff).await, Vec::<Value>::new());

    join(&app, &admin, &own, user.id).await;
    let expected = [json!({ "id": own, "name": "Own", "member_count": 2 })];
    assert_eq!(visible_teams(&app, &staff).await, expected);
    let (_, all) = app.get("/teams", &admin).await;
    assert_eq!(pluck(&all["teams"], "name"), ["General", "Hidden", "Own"]);

    let (status, body) = app.get(&format!("/teams/{own}/members"), &staff).await;
    assert_eq!(status, StatusCode::OK);
    let emails = pluck(&body["members"], "email");
    assert_eq!(emails, [ADMIN, user.email.as_str()]);
    let unknown = format!("/teams/{}/members", Uuid::new_v4());
    let hidden = app.get(&format!("/teams/{hidden}/members"), &staff).await;
    assert_error(&hidden, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(hidden, app.get(&unknown, &staff).await);
    assert_eq!(hidden, app.get(&unknown, &admin).await);
}

#[sqlx::test]
async fn creator_joins_and_names_are_unique(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let body = json!({ "name": "  Design " });
    let (status, team) = app.post("/teams", &admin, body).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = text(&team["id"]);
    let expected = json!({ "id": id, "name": "Design", "member_count": 1 });
    assert_eq!(team, expected);
    let (_, body) = app.get(&format!("/teams/{id}/members"), &admin).await;
    assert_eq!(pluck(&body["members"], "email"), [ADMIN]);

    let body = json!({ "name": "Design" });
    let reply = app.post("/teams", &admin, body).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");
    for name in ["", "  ", "a\0b", &"x".repeat(101)] {
        let reply = app.post("/teams", &admin, json!({ "name": name })).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}

#[sqlx::test]
async fn adding_members_is_repeatable_and_all_or_nothing(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (first, _) = app.add_staff("a@example.com").await;
    let (second, _) = app.add_staff("b@example.com").await;
    let team = create_team(&app, &admin, "Design").await;
    let uri = format!("/teams/{team}/members");

    let with_unknown = json!({ "user_ids": [first.id, Uuid::new_v4()] });
    let reply = app.post(&uri, &admin, with_unknown).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let (_, body) = app.get(&uri, &admin).await;
    assert_eq!(pluck(&body["members"], "email"), [ADMIN]);

    for _ in 0..2 {
        let ids = json!({ "user_ids": [first.id, second.id, first.id] });
        let (status, body) = app.post(&uri, &admin, ids).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["members"].as_array().unwrap().len(), 3);
    }
    let reply = join(&app, &admin, &Uuid::new_v4().to_string(), first.id).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(reply.1["error"]["message"], "Team not found.");
    let too_many: Vec<Uuid> = (0..101).map(|_| Uuid::new_v4()).collect();
    for ids in [json!([]), json!(["x"]), json!(too_many)] {
        let reply = app.post(&uri, &admin, json!({ "user_ids": ids })).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}

#[sqlx::test]
async fn members_with_open_tasks_cannot_be_removed(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (user, staff) = app.add_staff("q@example.com").await;
    let team = create_team(&app, &admin, "Design").await;
    let other = create_team(&app, &admin, "Other").await;
    join(&app, &admin, &team, user.id).await;
    join(&app, &admin, &other, user.id).await;
    let task = insert_task(&db, &team, user.id, "in_review").await;

    let reply = leave(&app, &admin, &team, user.id).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");
    let removed = (StatusCode::NO_CONTENT, json!(null));
    assert_eq!(leave(&app, &admin, &other, user.id).await, removed);

    sqlx::query("UPDATE tasks SET status = 'done', completed_at = now() WHERE id = $1")
        .bind(task)
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(leave(&app, &admin, &team, user.id).await, removed);
    assert_eq!(visible_teams(&app, &staff).await, Vec::<Value>::new());
    let reply = leave(&app, &admin, &team, user.id).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn removal_waits_for_an_assignment_in_progress(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (user, _) = app.add_staff("q@example.com").await;
    let team = create_team(&app, &admin, "Design").await;
    join(&app, &admin, &team, user.id).await;
    let task = insert_task(&db, &team, user.id, "done").await;

    let mut assignment = db.begin().await.unwrap();
    sqlx::query(
        "SELECT 1 FROM team_members WHERE team_id = $1::text::uuid AND user_id = $2 FOR KEY SHARE",
    )
    .bind(&team)
    .bind(user.id)
    .execute(&mut *assignment)
    .await
    .unwrap();
    let removal = leave(&app, &admin, &team, user.id);
    tokio::pin!(removal);
    let early = tokio::time::timeout(Duration::from_millis(300), &mut removal).await;
    assert!(early.is_err(), "removal must wait for the lock");

    sqlx::query("UPDATE tasks SET status = 'todo' WHERE id = $1")
        .bind(task)
        .execute(&mut *assignment)
        .await
        .unwrap();
    assignment.commit().await.unwrap();
    assert_error(&removal.await, StatusCode::CONFLICT, "conflict");
}

#[sqlx::test]
async fn parallel_assignment_and_removal_never_both_succeed(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (user, _) = app.add_staff("q@example.com").await;
    let team = create_team(&app, &admin, "Design").await;
    let creator = app.get("/auth/me", &admin).await.1["id"].clone();
    let creator = text(&creator).parse().unwrap();
    for round in 0..10 {
        join(&app, &admin, &team, user.id).await;
        let task = insert_task(&db, &team, creator, "todo").await.to_string();
        let ids = [task];
        let (assigned, removed) = tokio::join!(
            app.assign(&admin, &ids, &user.email),
            leave(&app, &admin, &team, user.id)
        );
        let outcome = (assigned.0, removed.0);
        let allowed = [
            (StatusCode::OK, StatusCode::CONFLICT),
            (StatusCode::BAD_REQUEST, StatusCode::NO_CONTENT),
        ];
        assert!(allowed.contains(&outcome), "round {round}: {outcome:?}");
        sqlx::query("UPDATE tasks SET status = 'done' WHERE id = $1::text::uuid")
            .bind(&ids[0])
            .execute(&db)
            .await
            .unwrap();
    }
}
