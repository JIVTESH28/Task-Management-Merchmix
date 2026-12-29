//! Seeding, login, codes and tokens.

use std::collections::HashSet;

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

#[sqlx::test]
async fn seeding_creates_both_users_and_is_repeatable(db: PgPool) {
    let app = TestApp::new(db.clone());
    let (status, first) = app.post("/seed/users", "", json!({})).await;
    let (_, second) = app.post("/seed/users", "", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first, second);
    assert_eq!(first["users"][0]["email"], ADMIN);
    assert_eq!(first["users"][0]["role"], "admin");
    assert_eq!(first["users"][1]["full_name"], "James Bond");
    assert_eq!(first["users"][1]["role"], "staff");
    assert!(!first.to_string().contains("argon2"));
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(count, 2);
}

#[sqlx::test]
async fn login_returns_a_challenge_and_no_token(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let body = json!({ "email": " Admin@Example.com ", "password": ADMIN_PASSWORD });
    let (status, body) = app.post("/auth/login", "", body).await;
    assert_eq!(status, StatusCode::OK);
    let keys: HashSet<_> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        HashSet::from(["login_challenge_id", "expires_in_seconds", "message"])
    );

    // Random IDs and timestamps are left out because they can contain any six digits.
    let code = app.latest_code(ADMIN).await;
    let logged: serde_json::Value = sqlx::query_scalar(
        "SELECT to_jsonb(e) - 'id' - 'login_challenge_id' - 'created_at' FROM email_logs e",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(logged["to_email"], ADMIN);
    assert!(!logged.to_string().contains(&code));
}

#[sqlx::test]
async fn right_code_returns_a_working_token(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(BOND, BOND_PASSWORD).await;
    let code = app.latest_code(BOND).await;
    let (status, body) = app.verify(&challenge, &code).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["token_type"], "Bearer");
    assert_eq!(body["user"]["email"], BOND);
    let (status, me) = app.get("/auth/me", &text(&body["access_token"])).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me, body["user"]);
}

#[sqlx::test]
async fn unknown_email_and_wrong_password_look_the_same(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let wrong = json!({ "email": ADMIN, "password": "nope" });
    let unknown = json!({ "email": "ghost@example.com", "password": "nope" });
    let wrong = app.post("/auth/login", "", wrong).await;
    let unknown = app.post("/auth/login", "", unknown).await;
    assert_error(&wrong, StatusCode::UNAUTHORIZED, "invalid_credentials");
    assert_eq!(wrong, unknown);
}

#[sqlx::test]
async fn wrong_code_is_rejected_but_leaves_the_challenge_open(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    let reply = app.verify(&challenge, wrong_code(&code)).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
    assert_eq!(app.verify(&challenge, &code).await.0, StatusCode::OK);
}

#[sqlx::test]
async fn expired_code_is_rejected(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    sqlx::query("UPDATE login_challenges SET expires_at = now() - interval '1 second'")
        .execute(&db)
        .await
        .unwrap();
    let reply = app.verify(&challenge, &code).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
}

#[sqlx::test]
async fn reused_code_is_rejected(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    assert_eq!(app.verify(&challenge, &code).await.0, StatusCode::OK);
    let reply = app.verify(&challenge, &code).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
}

#[sqlx::test]
async fn code_works_only_for_its_own_challenge(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin_challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let unknown_challenge = Uuid::new_v4().to_string();
    app.start_login(BOND, BOND_PASSWORD).await;
    let bond_code = app.latest_code(BOND).await;
    if bond_code != app.latest_code(ADMIN).await {
        let reply = app.verify(&admin_challenge, &bond_code).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
    }
    let reply = app.verify(&unknown_challenge, &bond_code).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
}

#[sqlx::test]
async fn parallel_right_codes_succeed_exactly_once(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    let (a, b, c, d) = tokio::join!(
        app.verify(&challenge, &code),
        app.verify(&challenge, &code),
        app.verify(&challenge, &code),
        app.verify(&challenge, &code),
    );
    let successes = [a, b, c, d]
        .iter()
        .filter(|reply| reply.0 == StatusCode::OK)
        .count();
    assert_eq!(successes, 1);
}

#[sqlx::test]
async fn attempts_run_out(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    for _ in 0..5 {
        app.verify(&challenge, wrong_code(&code)).await;
    }
    let reply = app.verify(&challenge, &code).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_code");
}

#[sqlx::test]
async fn parallel_wrong_codes_cannot_exceed_the_limit(db: PgPool) {
    let app = std::sync::Arc::new(TestApp::seeded(db.clone()).await);
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    let guesses: Vec<_> = (0..20)
        .map(|_| {
            let (app, challenge) = (app.clone(), challenge.clone());
            let guess = wrong_code(&code);
            tokio::spawn(async move { app.verify(&challenge, guess).await.0 })
        })
        .collect();
    for guess in guesses {
        assert_eq!(guess.await.unwrap(), StatusCode::UNAUTHORIZED);
    }
    let attempts: i32 = sqlx::query_scalar("SELECT attempts FROM login_challenges")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(attempts, 5);
    assert_eq!(
        app.verify(&challenge, &code).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn email_filter_separates_concurrent_logins(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin_challenge, bond_challenge) = tokio::join!(
        app.start_login(ADMIN, ADMIN_PASSWORD),
        app.start_login(BOND, BOND_PASSWORD)
    );
    for (email, challenge) in [(ADMIN, admin_challenge), (BOND, bond_challenge)] {
        let (_, log) = app
            .get(&format!("/dev/email-logs/latest?email={email}"), "")
            .await;
        assert_eq!(log["to"], email);
        assert_eq!(log["login_challenge_id"], challenge);
    }
    let (status, _) = app.get("/dev/email-logs/latest", "").await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test]
async fn missing_forged_and_orphaned_tokens_are_unauthorized(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    for token in ["", "not-a-token"] {
        for uri in [
            "/auth/me",
            "/tasks",
            "/tasks/view-my-tasks",
            "/notifications",
        ] {
            let reply = app.get(uri, token).await;
            assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
        }
    }
    let token = app.login(ADMIN, ADMIN_PASSWORD).await;
    sqlx::query("DELETE FROM users WHERE email = $1")
        .bind(ADMIN)
        .execute(&db)
        .await
        .unwrap();
    let me = app.get("/auth/me", &token).await;
    assert_error(&me, StatusCode::UNAUTHORIZED, "unauthorized");
    let create = app
        .post("/tasks", &token, json!({ "title": "Orphan" }))
        .await;
    assert_error(&create, StatusCode::UNAUTHORIZED, "unauthorized");
}

#[sqlx::test]
async fn failed_logins_are_limited_per_email(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let wrong = json!({ "email": ADMIN, "password": "wrong" });
    let right = json!({ "email": ADMIN, "password": ADMIN_PASSWORD });
    for _ in 0..9 {
        let reply = app.post("/auth/login", "", wrong.clone()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_credentials");
    }
    app.login(ADMIN, ADMIN_PASSWORD).await;
    for _ in 0..10 {
        let reply = app.post("/auth/login", "", wrong.clone()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_credentials");
    }
    for body in [wrong, right] {
        let reply = app.post("/auth/login", "", body).await;
        assert_error(&reply, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    }
    app.login(BOND, BOND_PASSWORD).await;
}

#[sqlx::test]
async fn failed_logins_are_limited_per_address(db: PgPool) {
    let app = TestApp::seeded(db).await;
    app.login(ADMIN, ADMIN_PASSWORD).await;
    for number in 0..50 {
        let body = json!({ "email": format!("user{number}@example.com"), "password": "x" });
        let reply = app.post("/auth/login", "", body).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_credentials");
    }
    let body = json!({ "email": BOND, "password": BOND_PASSWORD });
    let reply = app.post("/auth/login", "", body).await;
    assert_error(&reply, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
}

#[sqlx::test]
async fn login_limit_holds_without_redis(db: PgPool) {
    let mut config = config();
    config.redis_url = "redis://127.0.0.1:1".into();
    let app = TestApp::with_config(db, config);
    let body = json!({ "email": ADMIN, "password": "wrong" });
    for _ in 0..10 {
        let reply = app.post("/auth/login", "", body.clone()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "invalid_credentials");
    }
    let reply = app.post("/auth/login", "", body).await;
    assert_error(&reply, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
}
