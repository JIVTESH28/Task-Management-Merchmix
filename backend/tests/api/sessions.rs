//! Challenge limits, access tokens, refresh rotation and logout.

use std::{
    io::Write,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::http::{Method, StatusCode, header};
use serde_json::json;
use sqlx::PgPool;
use taskapp::{config::Environment, workflows::cleanup};
use tracing_subscriber::fmt::MakeWriter;
use uuid::Uuid;

use crate::support::*;

/// Moves the time at which refresh tokens were replaced into the past.
async fn age_replaced_tokens(db: &PgPool, seconds: f64) {
    sqlx::query("UPDATE refresh_tokens SET replaced_at = replaced_at - make_interval(secs => $1)")
        .bind(seconds)
        .execute(db)
        .await
        .unwrap();
}

/// Returns the status of a request made with the access token.
async fn status_of(app: &TestApp, access_token: &str) -> StatusCode {
    app.get("/auth/me", access_token).await.0
}

#[sqlx::test]
async fn new_login_cancels_the_earlier_challenge(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let first = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let first_code = app.latest_code(ADMIN).await;
    let second = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let second_code = app.latest_code(ADMIN).await;
    let cancelled = app.verify(&first, &first_code).await;
    assert_error(&cancelled, StatusCode::UNAUTHORIZED, "invalid_code");
    let unknown = app.verify(&Uuid::new_v4().to_string(), &first_code).await;
    assert_eq!(cancelled, unknown);
    assert_eq!(app.verify(&second, &second_code).await.0, StatusCode::OK);
}

#[sqlx::test]
async fn parallel_logins_leave_one_open_challenge(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let login = || app.start_login(ADMIN, ADMIN_PASSWORD);
    tokio::join!(login(), login(), login(), login());
    let open: i64 =
        sqlx::query_scalar("SELECT count(*) FROM login_challenges WHERE cancelled_at IS NULL")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(open, 1);
}

#[sqlx::test]
async fn wrong_codes_are_limited_across_challenges(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    for _ in 0..2 {
        let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
        let guess = wrong_code(&app.latest_code(ADMIN).await);
        let guess = || app.verify(&challenge, guess);
        let replies = tokio::join!(guess(), guess(), guess(), guess(), guess());
        assert_error(&replies.0, StatusCode::UNAUTHORIZED, "invalid_code");
    }
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let code = app.latest_code(ADMIN).await;
    let reply = app.verify(&challenge, &code).await;
    assert_error(&reply, StatusCode::TOO_MANY_REQUESTS, "rate_limited");
    app.login(BOND, BOND_PASSWORD).await;

    sqlx::query("UPDATE wrong_codes SET failed_at = failed_at - interval '15 minutes'")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(app.verify(&challenge, &code).await.0, StatusCode::OK);
}

#[sqlx::test]
async fn only_access_tokens_work_as_bearer(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let challenge = app.start_login(ADMIN, ADMIN_PASSWORD).await;
    let (access, refresh, _) = app.sign_in(ADMIN, ADMIN_PASSWORD).await;
    assert_eq!(status_of(&app, &access).await, StatusCode::OK);
    for token in [challenge, refresh] {
        let reply = app.get("/auth/me", &token).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
    }
}

#[sqlx::test]
async fn expired_access_token_is_rejected(db: PgPool) {
    let mut config = config();
    config.jwt_ttl = Duration::from_secs(1);
    let app = TestApp::with_config(db, config);
    app.post("/seed/users", "", json!({})).await;
    let (access, refresh, _) = app.sign_in(ADMIN, ADMIN_PASSWORD).await;
    tokio::time::sleep(Duration::from_millis(2_100)).await;
    assert_eq!(status_of(&app, &access).await, StatusCode::UNAUTHORIZED);
    let (status, _, body) = app.post_cookie("/auth/refresh", &refresh, None).await;
    assert_eq!(status, StatusCode::OK);
    let access = text(&body["access_token"]);
    assert_eq!(status_of(&app, &access).await, StatusCode::OK);
}

#[sqlx::test]
async fn refresh_replaces_the_token(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (_, first, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let (status, headers, body) = app.post_cookie("/auth/refresh", &first, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(body["user"]["email"], BOND);
    let second = refresh_token(&headers);
    assert_ne!(first, second);
    assert!(!body.to_string().contains(&second));
    age_replaced_tokens(&db, 60.0).await;
    let (status, _, _) = app.post_cookie("/auth/refresh", &second, None).await;
    assert_eq!(status, StatusCode::OK);
}

#[sqlx::test]
async fn late_reuse_ends_the_whole_session(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (other_access, _, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let (first_access, stolen, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let (_, headers, body) = app.post_cookie("/auth/refresh", &stolen, None).await;
    let current = refresh_token(&headers);
    age_replaced_tokens(&db, 11.0).await;

    let (status, headers, body_after) = app.post_cookie("/auth/refresh", &stolen, None).await;
    assert_error(
        &(status, body_after),
        StatusCode::UNAUTHORIZED,
        "unauthorized",
    );
    assert_eq!(refresh_token(&headers), "");
    let (status, _, _) = app.post_cookie("/auth/refresh", &current, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for access in [first_access, text(&body["access_token"])] {
        assert_eq!(status_of(&app, &access).await, StatusCode::UNAUTHORIZED);
    }
    assert_eq!(status_of(&app, &other_access).await, StatusCode::OK);
}

#[sqlx::test]
async fn quick_repeat_and_parallel_refreshes_work(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (_, token, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let refresh = || app.post_cookie("/auth/refresh", &token, None);
    let (a, b, c, d) = tokio::join!(refresh(), refresh(), refresh(), refresh());
    for (status, headers, _) in [a, b, c, d] {
        assert_eq!(status, StatusCode::OK);
        let next = refresh_token(&headers);
        let (status, _, _) = app.post_cookie("/auth/refresh", &next, None).await;
        assert_eq!(status, StatusCode::OK);
    }
    let sessions: i64 = sqlx::query_scalar("SELECT count(DISTINCT session_id) FROM refresh_tokens")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(sessions, 1);
}

#[sqlx::test]
async fn parallel_refreshes_leave_one_current_token(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (_, token, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let refresh = || app.post_cookie("/auth/refresh", &token, None);
    let (a, b, c, d) = tokio::join!(refresh(), refresh(), refresh(), refresh());
    let current: i64 =
        sqlx::query_scalar("SELECT count(*) FROM refresh_tokens WHERE replaced_at IS NULL")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(current, 1);

    age_replaced_tokens(&db, 11.0).await;
    let mut lasting = 0;
    for (status, headers, _) in [a, b, c, d] {
        assert_eq!(status, StatusCode::OK);
        let next = refresh_token(&headers);
        let (status, _, _) = app.post_cookie("/auth/refresh", &next, None).await;
        lasting += usize::from(status == StatusCode::OK);
    }
    assert!(lasting <= 1);
}

#[sqlx::test]
async fn parallel_late_reuse_never_yields_a_token(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (_, token, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    app.post_cookie("/auth/refresh", &token, None).await;
    age_replaced_tokens(&db, 11.0).await;
    let refresh = || app.post_cookie("/auth/refresh", &token, None);
    let (a, b, c) = tokio::join!(refresh(), refresh(), refresh());
    for (status, _, _) in [a, b, c] {
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[sqlx::test]
async fn rotation_never_extends_the_session(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let expiry = async || -> chrono::DateTime<chrono::Utc> {
        sqlx::query_scalar("SELECT expires_at FROM auth_sessions")
            .fetch_one(&db)
            .await
            .unwrap()
    };
    let (_, first, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let before = expiry().await;
    let (_, headers, _) = app.post_cookie("/auth/refresh", &first, None).await;
    assert_eq!(expiry().await, before);

    sqlx::query("UPDATE auth_sessions SET expires_at = now() + interval '30 seconds'")
        .execute(&db)
        .await
        .unwrap();
    let second = refresh_token(&headers);
    let (_, headers, body) = app.post_cookie("/auth/refresh", &second, None).await;
    assert!(body["expires_in_seconds"].as_u64().unwrap() <= 30);
    let access = text(&body["access_token"]);
    sqlx::query("UPDATE auth_sessions SET expires_at = now()")
        .execute(&db)
        .await
        .unwrap();
    let last = refresh_token(&headers);
    let (status, _, _) = app.post_cookie("/auth/refresh", &last, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(status_of(&app, &access).await, StatusCode::UNAUTHORIZED);
}

#[sqlx::test]
async fn logout_ends_both_tokens(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (access, refresh, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let (status, headers, _) = app.post_cookie("/auth/logout", &refresh, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.starts_with("taskapp_refresh=; Max-Age=0; Path=/auth;"));
    assert_eq!(status_of(&app, &access).await, StatusCode::UNAUTHORIZED);
    let (status, _, _) = app.post_cookie("/auth/refresh", &refresh, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for token in ["", "unknown", &refresh] {
        let (status, _, _) = app.post_cookie("/auth/logout", token, None).await;
        assert_eq!(status, StatusCode::NO_CONTENT);
    }
}

#[sqlx::test]
async fn missing_and_unknown_refresh_tokens_clear_the_cookie(db: PgPool) {
    let app = TestApp::new(db);
    for token in ["", "unknown"] {
        let (status, headers, body) = app.post_cookie("/auth/refresh", token, None).await;
        assert_error(&(status, body), StatusCode::UNAUTHORIZED, "unauthorized");
        assert_eq!(refresh_token(&headers), "");
    }
}

#[sqlx::test]
async fn foreign_origins_cannot_use_the_cookie(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (access, token, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    for uri in ["/auth/refresh", "/auth/logout"] {
        for origin in [
            "http://evil.test",
            "null",
            "http://localhost:3000.evil.test",
        ] {
            let (status, _, body) = app.post_cookie(uri, &token, Some(origin)).await;
            assert_error(&(status, body), StatusCode::FORBIDDEN, "forbidden");
        }
    }
    assert_eq!(status_of(&app, &access).await, StatusCode::OK);
    let allowed = "http://localhost:3000";
    let (status, headers, _) = app
        .post_cookie("/auth/refresh", &token, Some(allowed))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers["access-control-allow-credentials"], "true");
    assert_eq!(headers["access-control-allow-origin"], allowed);
}

#[sqlx::test]
async fn cookie_is_secure_outside_development(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (_, token, cookie) = app.sign_in(BOND, BOND_PASSWORD).await;
    let flags = "; Max-Age=1200; Path=/auth; HttpOnly; SameSite=Strict";
    assert_eq!(cookie, format!("taskapp_refresh={token}{flags}"));

    let mut config = config();
    config.environment = Environment::Production;
    let production = TestApp::with_config(db, config);
    let (_, headers, _) = production.post_cookie("/auth/refresh", &token, None).await;
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.ends_with("; Path=/auth; HttpOnly; SameSite=Strict; Secure"));
}

#[sqlx::test]
async fn role_change_and_removal_take_effect_at_once(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let set_role = async |role: &str, email: &str| {
        sqlx::query("UPDATE users SET role = $1::user_role WHERE email = $2")
            .bind(role)
            .bind(email)
            .execute(&db)
            .await
            .unwrap();
    };
    set_role("staff", ADMIN).await;
    set_role("admin", BOND).await;
    let reply = app.post("/tasks", &admin, json!({ "title": "No" })).await;
    assert_error(&reply, StatusCode::FORBIDDEN, "forbidden");
    let (status, _) = app.post("/tasks", &bond, json!({ "title": "Yes" })).await;
    assert_eq!(status, StatusCode::CREATED);
}

#[sqlx::test]
async fn cleanup_removes_only_expired_rows(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    app.sign_in(ADMIN, ADMIN_PASSWORD).await;
    sqlx::raw_sql(
        "UPDATE auth_sessions SET expires_at = now() - interval '1 second';
         UPDATE login_challenges SET expires_at = now() - interval '2 days';",
    )
    .execute(&db)
    .await
    .unwrap();
    let (access, _, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    cleanup::remove_expired(&app.state).await.unwrap();
    for table in [
        "auth_sessions",
        "refresh_tokens",
        "login_challenges",
        "email_logs",
    ] {
        let count: i64 = sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
            .fetch_one(&db)
            .await
            .unwrap();
        assert_eq!(count, 1, "{table}");
    }
    assert_eq!(status_of(&app, &access).await, StatusCode::OK);
}

/// Collects log output in memory.
#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for LogBuffer {
    /// Appends the bytes.
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    /// Does nothing, as nothing is buffered elsewhere.
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = Self;

    /// Returns another handle to the same memory.
    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

#[sqlx::test]
async fn logs_hold_no_tokens_or_hashes(db: PgPool) {
    let logs = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(logs.clone())
        .finish();
    // Tests share log call sites, so only a subscriber for the whole process sees every event.
    tracing::subscriber::set_global_default(subscriber).unwrap();

    let app = TestApp::seeded(db.clone()).await;
    let (access, first, _) = app.sign_in(BOND, BOND_PASSWORD).await;
    let (_, headers, body) = app.post_cookie("/auth/refresh", &first, None).await;
    age_replaced_tokens(&db, 11.0).await;
    app.post_cookie("/auth/refresh", &first, None).await;
    app.send(Method::GET, "/auth/me", &access, String::new())
        .await;
    let hashes: Vec<String> = sqlx::query_scalar(
        "SELECT encode(token_hash, 'hex') FROM refresh_tokens
         UNION ALL SELECT encode(code_hash, 'hex') FROM login_challenges",
    )
    .fetch_all(&db)
    .await
    .unwrap();

    let logs = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("old refresh token reused"));
    let secrets = [
        access,
        text(&body["access_token"]),
        first,
        refresh_token(&headers),
        BOND_PASSWORD.to_owned(),
    ];
    for secret in secrets.iter().chain(&hashes) {
        assert!(!logs.contains(secret.as_str()));
    }
}
