//! Error shapes, environments and behaviour when a dependency is down.

use std::time::{Duration, Instant};

use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use taskapp::{
    config::Environment,
    server::{self, Limits},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, copy_bidirectional},
    net::{TcpListener, TcpStream},
    sync::oneshot,
    time::timeout,
};
use uuid::Uuid;

use crate::support::*;

#[sqlx::test]
async fn bad_input_uses_the_error_shape(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let long_title = json!({ "title": "x".repeat(201) }).to_string();
    let long_description = json!({ "title": "x", "description": "x".repeat(5001) }).to_string();
    let too_large = json!({ "title": "x".repeat(100_000) }).to_string();
    let task = format!("/tasks/{}", Uuid::new_v4());
    let cases = [
        (Method::POST, "/auth/login", "{broken"),
        (Method::POST, "/auth/login", "{}"),
        (
            Method::POST,
            "/auth/login",
            r#"{"email":"bad","password":"x"}"#,
        ),
        (
            Method::POST,
            "/auth/login",
            r#"{"email":"a\u0000@b.c","password":"x"}"#,
        ),
        (
            Method::POST,
            "/auth/verify-2fa",
            r#"{"login_challenge_id":"1","code":"123456"}"#,
        ),
        (Method::POST, "/tasks", r#"{"title":" "}"#),
        (Method::POST, "/tasks", r#"{"title":"a\u0000b"}"#),
        (
            Method::POST,
            "/tasks",
            r#"{"title":"a","priority":"urgent"}"#,
        ),
        (Method::POST, "/tasks", &long_title),
        (Method::POST, "/tasks", &long_description),
        (
            Method::POST,
            "/tasks/assign",
            r#"{"task_ids":["1"],"assignee_email":"a@b.c"}"#,
        ),
        (Method::PATCH, "/tasks/not-a-uuid", r#"{"status":"done"}"#),
        (Method::PATCH, &task, "{}"),
        (Method::GET, "/dev/email-logs/latest?email=%00@a", ""),
    ];
    for (method, uri, body) in cases {
        let reply = app.send(method, uri, &admin, body.to_owned()).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    let reply = app.send(Method::POST, "/tasks", &admin, too_large).await;
    assert_error(&reply, StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large");
    let missing = app.patch(&task, &admin, json!({ "status": "done" })).await;
    assert_error(&missing, StatusCode::NOT_FOUND, "not_found");
}

#[sqlx::test]
async fn unknown_routes_and_methods_use_the_error_shape(db: PgPool) {
    let app = TestApp::new(db);
    let reply = app.get("/nope", "").await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    for uri in ["/tasks", "/health"] {
        let reply = app.send(Method::DELETE, uri, "", String::new()).await;
        assert_error(&reply, StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed");
    }
}

#[sqlx::test]
async fn dev_routes_are_hidden_in_production(db: PgPool) {
    let mut config = config();
    config.environment = Environment::Production;
    let app = TestApp::with_config(db, config);
    let seed = app.post("/seed/users", "", json!({})).await;
    assert_error(&seed, StatusCode::NOT_FOUND, "not_found");
    let mail = app.get("/dev/email-logs/latest", "").await;
    assert_error(&mail, StatusCode::NOT_FOUND, "not_found");
    let (_, docs) = app.get("/api-docs/openapi.json", "").await;
    assert!(docs["paths"]["/tasks"].is_object());
    assert!(docs["paths"]["/seed/users"].is_null());
}

#[sqlx::test]
async fn task_lists_work_without_redis(db: PgPool) {
    let seeded = TestApp::seeded(db.clone()).await;
    let (admin, bond) = seeded.login_both().await;
    let mut config = config();
    config.redis_url = "redis://127.0.0.1:1".into();
    let app = TestApp::with_config(db, config);

    let ids = app.create_tasks(&admin, 3).await;
    assert_eq!(app.assign(&admin, &ids, BOND).await.0, StatusCode::OK);
    assert_eq!(app.my_tasks(&bond).await, (false, 3));
    assert_eq!(app.my_tasks(&bond).await, (false, 3));
    let (status, health) = app.get("/health", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        health,
        json!({ "status": "degraded", "database": "up", "redis": "down" })
    );
}

#[sqlx::test]
async fn exhausted_pool_returns_503(options: PgPoolOptions, connect: PgConnectOptions) {
    let db = options
        .max_connections(1)
        .acquire_timeout(Duration::from_millis(200))
        .connect_with(connect)
        .await
        .unwrap();
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let held = db.acquire().await.unwrap();
    for uri in ["/users", "/health"] {
        let reply = app.get(uri, &admin).await;
        assert_error(&reply, StatusCode::SERVICE_UNAVAILABLE, "unavailable");
    }
    drop(held);
    assert_eq!(app.get("/health", "").await.0, StatusCode::OK);
}

#[sqlx::test]
async fn browsers_may_delete_and_read_retry_after(db: PgPool) {
    let app = TestApp::new(db);
    let origin = ("origin", "http://localhost:3000");
    let preflight = [origin, ("access-control-request-method", "DELETE")];
    let headers = app.headers(Method::OPTIONS, "/tasks", &preflight).await;
    assert_eq!(headers["access-control-allow-origin"], origin.1);
    let methods = headers["access-control-allow-methods"].to_str().unwrap();
    for method in ["GET", "POST", "PATCH", "DELETE"] {
        assert!(methods.contains(method), "{methods}");
    }

    let headers = app.headers(Method::GET, "/health", &[origin]).await;
    assert_eq!(headers["access-control-expose-headers"], "retry-after");
    let stranger = [("origin", "http://evil.test")];
    let headers = app.headers(Method::GET, "/health", &stranger).await;
    assert!(!headers.contains_key("access-control-allow-origin"));
}

/// Starts a TCP relay to Redis on a port. Aborting the handle cuts it and its connections.
async fn relay_redis(port: u16) -> tokio::task::JoinHandle<()> {
    let url = config().redis_url;
    let target = url.trim_start_matches("redis://").to_owned();
    let listener = TcpListener::bind(("127.0.0.1", port)).await.unwrap();
    tokio::spawn(async move {
        let mut links = tokio::task::JoinSet::new();
        while let Ok((mut client, _)) = listener.accept().await {
            let target = target.clone();
            links.spawn(async move {
                let mut server = TcpStream::connect(target).await.unwrap();
                copy_bidirectional(&mut client, &mut server).await.ok();
            });
        }
    })
}

#[sqlx::test]
async fn lists_changed_during_a_redis_outage_are_not_served_stale(db: PgPool) {
    let port = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let relay = relay_redis(port).await;
    let mut config = config();
    config.redis_url = format!("redis://127.0.0.1:{port}");
    let app = TestApp::with_config(db, config);
    app.post("/seed/users", "", json!({})).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 2).await;
    app.assign(&admin, &ids[..1], BOND).await;
    app.my_tasks(&bond).await;
    assert_eq!(app.my_tasks(&bond).await, (true, 1));

    relay.abort();
    relay.await.unwrap_err();
    app.assign(&admin, &ids, BOND).await;
    assert_eq!(app.my_tasks(&bond).await, (false, 2));

    let _relay = relay_redis(port).await;
    let mut hit = false;
    for _ in 0..20 {
        let (now_hit, count) = app.my_tasks(&bond).await;
        assert_eq!(count, 2);
        hit |= now_hit;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(hit, "the cache works again");
}

#[sqlx::test]
async fn slow_clients_are_cut_off_and_cannot_block_shutdown(db: PgPool) {
    let app = TestApp::new(db);
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let limits = Limits {
        header_read: Duration::from_secs(1),
        finish: Duration::from_millis(500),
    };
    let server = tokio::spawn(server::serve(listener, app.router, limits, async {
        stopped.await.ok();
    }));
    let connect = async |text: &str| {
        let mut stream = TcpStream::connect(address).await.unwrap();
        stream.write_all(text.as_bytes()).await.unwrap();
        stream
    };
    let half_body = "POST /auth/login HTTP/1.1\r\nHost: x\r\n\
                     Content-Type: application/json\r\nContent-Length: 50\r\n\r\n{";
    for text in ["GET /health HTTP/1.1\r\nHost:", half_body] {
        let mut stream = connect(text).await;
        let mut reply = Vec::new();
        timeout(Duration::from_secs(3), stream.read_to_end(&mut reply))
            .await
            .expect("the server closes the connection")
            .ok();
    }

    let _half_headers = connect("GET /health HTTP/1.1\r\nHost:").await;
    let _half_body = connect(half_body).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    let started = Instant::now();
    stop.send(()).unwrap();
    timeout(Duration::from_secs(2), server)
        .await
        .expect("the server stops")
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(1));
}
