//! Shared harness: an in-process app and short helpers for requests and login.

use std::time::Duration;

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use taskapp::{
    config::{Config, Environment},
    models::user::{Role, User},
    repositories::{sessions, users},
    router,
    state::AppState,
};
use tower::ServiceExt;
use uuid::Uuid;

pub const ADMIN: &str = "admin@example.com";
pub const BOND: &str = "jamesbond@example.com";
pub const ADMIN_PASSWORD: &str = "Test-Admin-1";
pub const BOND_PASSWORD: &str = "Test-Bond-1";

/// Status and JSON body of a response. An empty body becomes null.
pub type Reply = (StatusCode, Value);

/// The application under test with its state.
pub struct TestApp {
    pub state: AppState,
    pub router: Router,
}

/// Returns development settings with a random Redis key prefix.
pub fn config() -> Config {
    Config {
        environment: Environment::Development,
        host: [127, 0, 0, 1].into(),
        port: 0,
        request_read_timeout: Duration::from_secs(1),
        cors_origins: vec!["http://localhost:3000".into()],
        database_url: String::new(),
        db_max_connections: 5,
        db_min_connections: 0,
        db_acquire_timeout: Duration::from_secs(5),
        redis_url: dotenvy::var("REDIS_URL").expect("REDIS_URL must be set"),
        redis_key_prefix: format!("test:{}:", Uuid::new_v4()),
        cache_ttl: Duration::from_secs(30),
        jwt_secret: "test-jwt-secret-0123456789abcdef0123".into(),
        jwt_ttl: Duration::from_secs(600),
        refresh_ttl: Duration::from_secs(1200),
        otp_hmac_secret: "test-otp-secret-0123456789abcdef0123".into(),
        otp_ttl: Duration::from_secs(30),
        otp_max_attempts: 5,
        seed_admin_password: Some(ADMIN_PASSWORD.into()),
        seed_bond_password: Some(BOND_PASSWORD.into()),
    }
}

impl TestApp {
    /// Builds the app with default test settings.
    pub fn new(db: PgPool) -> Self {
        Self::with_config(db, config())
    }

    /// Builds the app with the given settings.
    pub fn with_config(db: PgPool, config: Config) -> Self {
        let state = AppState::new(config, db).expect("state builds");
        let router = router::build(state.clone()).expect("router builds");
        Self { state, router }
    }

    /// Builds the app and seeds both users.
    pub async fn seeded(db: PgPool) -> Self {
        let app = Self::new(db);
        let (status, _) = app.post("/seed/users", "", json!({})).await;
        assert_eq!(status, StatusCode::OK);
        app
    }

    /// Sends a request with raw text as the JSON body. An empty token sends no Authorization.
    pub async fn send(&self, method: Method, uri: &str, token: &str, body: String) -> Reply {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        if !token.is_empty() {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let request = request.body(Body::from(body)).expect("request builds");
        let (status, _, body) = self.exchange(request).await;
        (status, body)
    }

    /// Sends a request without a body and returns the response headers.
    pub async fn headers(&self, method: Method, uri: &str, extra: &[(&str, &str)]) -> HeaderMap {
        let request = extra
            .iter()
            .fold(
                Request::builder().method(method).uri(uri),
                |request, (name, value)| request.header(*name, *value),
            )
            .body(Body::empty())
            .expect("request builds");
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("infallible");
        response.headers().clone()
    }

    /// Sends a bodyless POST with the refresh cookie. Returns status, headers and JSON body.
    pub async fn post_cookie(
        &self,
        uri: &str,
        refresh_token: &str,
        origin: Option<&str>,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut request = Request::builder().method(Method::POST).uri(uri);
        if !refresh_token.is_empty() {
            request = request.header(header::COOKIE, format!("taskapp_refresh={refresh_token}"));
        }
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        self.exchange(request.body(Body::empty()).expect("request builds"))
            .await
    }

    /// Sends a request and returns the status, headers and JSON body.
    async fn exchange(&self, request: Request<Body>) -> (StatusCode, HeaderMap, Value) {
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("infallible");
        let (status, headers) = (response.status(), response.headers().clone());
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        let body = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).expect("body is JSON")
        };
        (status, headers, body)
    }

    /// Completes both login steps and returns the access token, refresh token and cookie header.
    pub async fn sign_in(&self, email: &str, password: &str) -> (String, String, String) {
        let challenge = self.start_login(email, password).await;
        let code = self.latest_code(email).await;
        let request = Request::builder()
            .method(Method::POST)
            .uri("/auth/verify-2fa")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "login_challenge_id": challenge, "code": code }).to_string(),
            ))
            .expect("request builds");
        let (status, headers, body) = self.exchange(request).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let cookie = headers[header::SET_COOKIE]
            .to_str()
            .expect("text")
            .to_owned();
        (text(&body["access_token"]), refresh_token(&headers), cookie)
    }

    /// Opens a session directly and returns an access token for it.
    pub async fn token_for(&self, user_id: Uuid) -> String {
        let session_id = sessions::create(&self.state.db, user_id, 600.0)
            .await
            .expect("session opened");
        self.state
            .tokens
            .issue(user_id, session_id, Duration::from_secs(600))
            .expect("token")
    }

    /// Sends a GET request.
    pub async fn get(&self, uri: &str, token: &str) -> Reply {
        self.send(Method::GET, uri, token, String::new()).await
    }

    /// Sends a POST request with a JSON body.
    pub async fn post(&self, uri: &str, token: &str, body: Value) -> Reply {
        self.send(Method::POST, uri, token, body.to_string()).await
    }

    /// Sends a PATCH request with a JSON body.
    pub async fn patch(&self, uri: &str, token: &str, body: Value) -> Reply {
        self.send(Method::PATCH, uri, token, body.to_string()).await
    }

    /// Submits a password and returns the challenge ID.
    pub async fn start_login(&self, email: &str, password: &str) -> String {
        let (status, body) = self
            .post(
                "/auth/login",
                "",
                json!({ "email": email, "password": password }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        text(&body["login_challenge_id"])
    }

    /// Reads the newest code sent to the address.
    pub async fn latest_code(&self, email: &str) -> String {
        let (status, body) = self
            .get(&format!("/dev/email-logs/latest?email={email}"), "")
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        text(&body["code"])
    }

    /// Submits a code for a challenge.
    pub async fn verify(&self, challenge_id: &str, code: &str) -> Reply {
        let body = json!({ "login_challenge_id": challenge_id, "code": code });
        self.post("/auth/verify-2fa", "", body).await
    }

    /// Completes both login steps and returns the access token.
    pub async fn login(&self, email: &str, password: &str) -> String {
        let challenge = self.start_login(email, password).await;
        let code = self.latest_code(email).await;
        let (status, body) = self.verify(&challenge, &code).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        text(&body["access_token"])
    }

    /// Logs in as Admin and James Bond and returns both tokens.
    pub async fn login_both(&self) -> (String, String) {
        tokio::join!(
            self.login(ADMIN, ADMIN_PASSWORD),
            self.login(BOND, BOND_PASSWORD)
        )
    }

    /// Creates numbered tasks and returns their IDs.
    pub async fn create_tasks(&self, admin: &str, count: usize) -> Vec<String> {
        let mut ids = Vec::with_capacity(count);
        for number in 1..=count {
            let body = json!({ "title": format!("Task {number}") });
            let (status, task) = self.post("/tasks", admin, body).await;
            assert_eq!(status, StatusCode::CREATED, "{task}");
            ids.push(text(&task["id"]));
        }
        ids
    }

    /// Assigns the tasks to the address.
    pub async fn assign(&self, admin: &str, ids: &[String], email: &str) -> Reply {
        let body = json!({ "task_ids": ids, "assignee_email": email });
        self.post("/tasks/assign", admin, body).await
    }

    /// Returns (cache hit, number of tasks) from view-my-tasks.
    pub async fn my_tasks(&self, token: &str) -> (bool, usize) {
        let (status, body) = self.get("/tasks/view-my-tasks", token).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let count = body["tasks"].as_array().expect("tasks").len();
        assert_eq!(body["summary"]["total_assigned_tasks"], count);
        (body["cache"]["hit"].as_bool().expect("hit"), count)
    }

    /// Adds a staff user to the General team and returns it with a token.
    pub async fn add_general_staff(&self, email: &str) -> (User, String) {
        let (user, token) = self.add_staff(email).await;
        users::join_general_team(&self.state.db, &[user.id])
            .await
            .expect("membership added");
        (user, token)
    }

    /// Adds a staff user without a team and returns it with a token.
    pub async fn add_staff(&self, email: &str) -> (User, String) {
        let id = sqlx::query_scalar(
            "INSERT INTO users (full_name, email, hashed_password, role)
             VALUES ('Extra Staff', $1, 'unused', 'staff') RETURNING id",
        )
        .bind(email)
        .fetch_one(&self.state.db)
        .await
        .expect("user inserted");
        let user = User {
            id,
            full_name: "Extra Staff".into(),
            email: email.into(),
            role: Role::Staff,
        };
        let token = self.token_for(user.id).await;
        (user, token)
    }
}

/// Returns a JSON string value as an owned string.
pub fn text(value: &Value) -> String {
    value.as_str().expect("a string").to_owned()
}

/// Returns a six-digit code that differs from the given one.
pub fn wrong_code(code: &str) -> &'static str {
    if code == "000000" { "000001" } else { "000000" }
}

/// Checks the status and the contract's error shape.
pub fn assert_error(reply: &Reply, status: StatusCode, code: &str) {
    assert_eq!(reply.0, status, "{}", reply.1);
    assert_eq!(reply.1["error"]["code"], code, "{}", reply.1);
    assert!(reply.1["error"]["message"].is_string(), "{}", reply.1);
}

/// Returns the refresh token that a response sets, or an empty string when it clears it.
pub fn refresh_token(headers: &HeaderMap) -> String {
    let cookie = headers[header::SET_COOKIE].to_str().expect("text");
    let (pair, _) = cookie.split_once(';').expect("attributes");
    pair.strip_prefix("taskapp_refresh=")
        .expect("refresh cookie")
        .to_owned()
}
