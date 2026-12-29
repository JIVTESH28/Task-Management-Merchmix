//! Invites: single use, hashed tokens, expiry and conflicts.

use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

const EMAIL: &str = "q@example.com";
const PASSWORD: &str = "gadgets-1234";

/// Creates an invite for the address into the teams and returns the reply.
async fn invite(app: &TestApp, admin: &str, email: &str, team_ids: Value) -> Reply {
    let body = json!({
        "email": email, "full_name": "Q Branch", "role": "staff", "team_ids": team_ids,
    });
    app.post("/invites", admin, body).await
}

/// Creates an invite without teams and returns its token.
async fn secret_token(app: &TestApp, admin: &str) -> String {
    let (status, body) = invite(app, admin, EMAIL, json!([])).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    text(&body["token"])
}

/// Accepts an invite with the usual password and returns the reply.
async fn accept(app: &TestApp, token: &str) -> Reply {
    let body = json!({ "token": token, "password": PASSWORD });
    app.post("/invites/accept", "", body).await
}

/// Looks up who the token is for and returns the reply.
async fn preview(app: &TestApp, token: &str) -> Reply {
    app.post("/invites/preview", "", json!({ "token": token }))
        .await
}

/// Moves every invite's expiry into the past.
async fn expire_all(db: &PgPool) {
    sqlx::query("UPDATE invites SET expires_at = now() - interval '1 second'")
        .execute(db)
        .await
        .unwrap();
}

/// Counts users with the invited address.
async fn count_users(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users WHERE email = $1")
        .bind(EMAIL)
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test]
async fn invite_management_is_admin_only(db: PgPool) {
    let app = TestApp::new(db);
    let (_, staff) = app.add_staff("m@example.com").await;
    let one = format!("/invites/{}", Uuid::new_v4());
    for (method, uri) in [
        (Method::POST, "/invites"),
        (Method::GET, "/invites"),
        (Method::DELETE, &one),
    ] {
        let reply = app.send(method.clone(), uri, "", "{}".into()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
        let reply = app.send(method, uri, &staff, "{}".into()).await;
        assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    }
}

#[sqlx::test]
async fn invited_user_joins_only_invited_teams_that_still_exist(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let mut teams = Vec::new();
    for name in ["Kept", "Deleted", "Unrelated"] {
        let (_, team) = app.post("/teams", &admin, json!({ "name": name })).await;
        teams.push(text(&team["id"]));
    }
    let (status, created) = invite(&app, &admin, " Q@Example.com ", json!(teams[..2])).await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["email"], EMAIL);
    let token = text(&created["token"]);
    sqlx::query("DELETE FROM teams WHERE name = 'Deleted'")
        .execute(&db)
        .await
        .unwrap();

    let expected = json!({ "email": EMAIL, "full_name": "Q Branch" });
    assert_eq!(preview(&app, &token).await, (StatusCode::OK, expected));
    let (status, user) = accept(&app, &token).await;
    assert_eq!(status, StatusCode::CREATED, "{user}");
    let expected =
        json!({ "id": user["id"], "full_name": "Q Branch", "email": EMAIL, "role": "staff" });
    assert_eq!(user, expected);
    let session = app.login(EMAIL, PASSWORD).await;
    let (_, own) = app.get("/teams", &session).await;
    let expected = json!([{ "id": teams[0], "name": "Kept", "member_count": 2 }]);
    assert_eq!(own["teams"], expected);
}

#[sqlx::test]
async fn only_the_token_hash_is_stored_and_shown_once(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let token = secret_token(&app, &admin).await;
    assert_eq!(token.len(), 64);

    let (row, hash_matches, days): (String, bool, f64) = sqlx::query_as(
        "SELECT i::text, token_hash = sha256(convert_to($1, 'UTF8')),
                (extract(epoch FROM expires_at - created_at) / 86400)::float8
         FROM invites i",
    )
    .bind(&token)
    .fetch_one(&db)
    .await
    .unwrap();
    assert!(hash_matches);
    assert!(!row.contains(&token));
    assert_eq!(days, 7.0);
    let (_, list) = app.get("/invites", &admin).await;
    assert_eq!(list["invites"][0]["email"], EMAIL);
    assert_eq!(list["invites"][0].as_object().unwrap().len(), 5);
    assert!(!list.to_string().contains(&token));
}

#[sqlx::test]
async fn parallel_acceptance_creates_one_user(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let token = secret_token(&app, &admin).await;
    let (a, b, c, d) = tokio::join!(
        accept(&app, &token),
        accept(&app, &token),
        accept(&app, &token),
        accept(&app, &token)
    );
    let mut statuses = [a.0, b.0, c.0, d.0];
    statuses.sort();
    assert_eq!(statuses[0], StatusCode::CREATED);
    // A late request can find the new user before it finds the used token.
    let lost = [StatusCode::NOT_FOUND, StatusCode::CONFLICT];
    assert!(statuses[1..].iter().all(|status| lost.contains(status)));
    assert_eq!(count_users(&db).await, 1);
}

#[sqlx::test]
async fn wrong_used_and_expired_tokens_look_the_same(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let wrong = accept(&app, &"0".repeat(64)).await;
    assert_error(&wrong, StatusCode::NOT_FOUND, "not_found");

    let expired = secret_token(&app, &admin).await;
    expire_all(&db).await;
    assert_eq!(preview(&app, &expired).await, wrong);
    assert_eq!(accept(&app, &expired).await, wrong);
    let used = secret_token(&app, &admin).await;
    assert_eq!(accept(&app, &used).await.0, StatusCode::CREATED);
    for token in ["", "not a token", &used] {
        assert_eq!(accept(&app, token).await, wrong, "{token}");
        assert_eq!(preview(&app, token).await, wrong, "{token}");
    }
    assert_eq!(count_users(&db).await, 1);
}

#[sqlx::test]
async fn expired_invites_are_hidden_and_do_not_block(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    secret_token(&app, &admin).await;
    let reply = invite(&app, &admin, EMAIL, json!([])).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");

    expire_all(&db).await;
    assert_eq!(app.get("/invites", &admin).await.1["invites"], json!([]));
    let token = secret_token(&app, &admin).await;
    assert_eq!(preview(&app, &token).await.0, StatusCode::OK);
}

#[sqlx::test]
async fn existing_emails_conflict(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let reply = invite(&app, &admin, "JamesBond@example.com", json!([])).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");

    let token = secret_token(&app, &admin).await;
    app.add_staff(EMAIL).await;
    let reply = accept(&app, &token).await;
    assert_error(&reply, StatusCode::CONFLICT, "conflict");
    let still_pending: bool = sqlx::query_scalar("SELECT accepted_at IS NULL FROM invites")
        .fetch_one(&db)
        .await
        .unwrap();
    assert!(still_pending);
}

#[sqlx::test]
async fn deleted_invites_stop_working(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (_, created) = invite(&app, &admin, EMAIL, json!([])).await;
    let uri = format!("/invites/{}", text(&created["id"]));
    let reply = app.send(Method::DELETE, &uri, &admin, String::new()).await;
    assert_eq!(reply, (StatusCode::NO_CONTENT, json!(null)));
    let reply = app.send(Method::DELETE, &uri, &admin, String::new()).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    let reply = accept(&app, &text(&created["token"])).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn bad_invite_input_is_rejected(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let valid = json!({ "email": EMAIL, "full_name": "Q", "role": "staff", "team_ids": [] });
    let too_many: Vec<Uuid> = (0..101).map(|_| Uuid::new_v4()).collect();
    for (field, value) in [
        ("email", json!("nope")),
        ("full_name", json!(" ")),
        ("full_name", json!("x".repeat(201))),
        ("role", json!("owner")),
        ("team_ids", json!(["x"])),
        ("team_ids", json!(too_many)),
    ] {
        let mut body = valid.clone();
        body[field] = value;
        let reply = app.post("/invites", &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    let reply = invite(&app, &admin, EMAIL, json!([Uuid::new_v4()])).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn password_limits_match_login(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let token = secret_token(&app, &admin).await;
    for (length, expected) in [
        (9, StatusCode::BAD_REQUEST),
        (129, StatusCode::BAD_REQUEST),
        (128, StatusCode::CREATED),
    ] {
        let body = json!({ "token": token, "password": "é".repeat(length) });
        assert_eq!(app.post("/invites/accept", "", body).await.0, expected);
    }
    app.login(EMAIL, &"é".repeat(128)).await;
}
