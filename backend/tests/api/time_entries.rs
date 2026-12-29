//! Timers, logged time and task history.

use axum::http::{Method, StatusCode};
use chrono::{Days, NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::support::*;

const GENERAL: &str = "00000000-0000-0000-0000-000000000001";

/// Starts the caller's timer on the task and returns the reply.
async fn start(app: &TestApp, token: &str, task: &str) -> Reply {
    app.post(&format!("/tasks/{task}/timer"), token, json!({}))
        .await
}

/// Moves the start of every running timer back in time.
async fn age_timers(db: &PgPool, minutes: i32) {
    sqlx::query(
        "UPDATE time_entries SET started_at = started_at - make_interval(mins => $1)
         WHERE minutes IS NULL",
    )
    .bind(minutes)
    .execute(db)
    .await
    .unwrap();
}

/// Returns the task's history as (kind, from, to), oldest first.
async fn history(app: &TestApp, token: &str, task: &str) -> Vec<(String, Value, Value)> {
    let (status, body) = app.get(&format!("/tasks/{task}/history"), token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let mut events: Vec<_> = body["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|event| {
            let (from, to) = (event["from"].clone(), event["to"].clone());
            (text(&event["kind"]), from, to)
        })
        .collect();
    events.reverse();
    events
}

/// Counts rows in the table.
async fn count(db: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(&format!("SELECT count(*) FROM {table}"))
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test]
async fn time_and_history_follow_task_access(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let (_, other) = app.add_general_staff("q@example.com").await;
    let ids = app.create_tasks(&admin, 1).await;
    app.assign(&admin, &ids, BOND).await;
    let task = format!("/tasks/{}", ids[0]);
    let (_, entry) = start(&app, &bond, &ids[0]).await;
    let entry = format!("/time/{}", text(&entry["id"]));
    let log = json!({ "work_date": Utc::now().date_naive(), "minutes": 5 }).to_string();
    let hidden = [
        (Method::POST, format!("{task}/timer")),
        (Method::GET, format!("{task}/time")),
        (Method::POST, format!("{task}/time")),
        (Method::GET, format!("{task}/history")),
        (Method::DELETE, entry.clone()),
    ];
    for (method, uri) in &hidden {
        let reply = app.send(method.clone(), uri, "", log.clone()).await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
        let reply = app.send(method.clone(), uri, &other, log.clone()).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }
    for uri in [
        "/timer",
        "/calendar",
        "/reports/burndown",
        "/reports/performance",
    ] {
        let reply = app.get(uri, "").await;
        assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
    }
    let reply = app.post("/timer/stop", "", json!({})).await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");

    for (method, uri) in &hidden[1..] {
        let (status, body) = app.send(method.clone(), uri, &admin, log.clone()).await;
        assert!(status.is_success(), "{method} {uri} {body}");
    }
}

#[sqlx::test]
async fn staff_see_only_their_own_time(db: PgPool) {
    let app = TestApp::seeded(db).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 1).await;
    app.assign(&admin, &ids, BOND).await;
    let uri = format!("/tasks/{}/time", ids[0]);
    let today = Utc::now().date_naive();
    for (token, minutes) in [(&admin, 30), (&bond, 45)] {
        let body = json!({ "work_date": today, "minutes": minutes, "note": " Wrote it " });
        let (status, entry) = app.post(&uri, token, body).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(
            (&entry["source"], &entry["note"]),
            (&json!("manual"), &json!("Wrote it"))
        );
        assert_eq!(entry["task_title"], "Task 1");
    }
    let (_, all) = app.get(&uri, &admin).await;
    let (_, own) = app.get(&uri, &bond).await;
    assert_eq!(
        (&all["total_minutes"], &own["total_minutes"]),
        (&json!(75), &json!(45))
    );
    assert_eq!(own["entries"].as_array().unwrap().len(), 1);
    assert_eq!(own["entries"][0]["user_name"], "James Bond");

    let entry = format!("/time/{}", text(&own["entries"][0]["id"]));
    let reply = app.send(Method::DELETE, &entry, &bond, String::new()).await;
    assert_eq!(reply, (StatusCode::NO_CONTENT, json!(null)));
    for body in [
        json!({ "work_date": today, "minutes": 0 }),
        json!({ "work_date": today, "minutes": 1441 }),
        json!({ "work_date": today + Days::new(2), "minutes": 5 }),
        json!({ "work_date": today, "minutes": 5, "note": "x".repeat(501) }),
        json!({ "work_date": today, "minutes": 5, "note": "a\0b" }),
    ] {
        let reply = app.post(&uri, &admin, body).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}

#[sqlx::test]
async fn starting_a_timer_saves_the_previous_one(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 2).await;
    let (status, first) = start(&app, &admin, &ids[0]).await;
    assert_eq!(status, StatusCode::CREATED);
    assert!(first["minutes"].is_null());
    let (_, again) = start(&app, &admin, &ids[0]).await;
    assert_eq!(again["id"], first["id"]);

    age_timers(&db, 90).await;
    let (_, second) = start(&app, &admin, &ids[1]).await;
    let (_, timer) = app.get("/timer", &admin).await;
    assert_eq!(timer["entry"]["id"], second["id"]);
    let (_, saved) = app.get(&format!("/tasks/{}/time", ids[0]), &admin).await;
    assert_eq!(saved["entries"].as_array().unwrap().len(), 1);
    // The few milliseconds since the start round up to one more minute.
    assert_eq!(saved["total_minutes"], 91);

    let note = json!({ "note": "Done" });
    let (status, stopped) = app.post("/timer/stop", &admin, note).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&stopped["minutes"], &stopped["note"]),
        (&json!(1), &json!("Done"))
    );
    let reply = app.post("/timer/stop", &admin, json!({})).await;
    assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(app.get("/timer", &admin).await.1, json!({ "entry": null }));
}

#[sqlx::test]
async fn parallel_starts_leave_one_running_timer(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 4).await;
    let replies = tokio::join!(
        start(&app, &admin, &ids[0]),
        start(&app, &admin, &ids[1]),
        start(&app, &admin, &ids[2]),
        start(&app, &admin, &ids[3])
    );
    for reply in [replies.0, replies.1, replies.2, replies.3] {
        assert_eq!(reply.0, StatusCode::CREATED, "{}", reply.1);
    }
    let (total, running): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE minutes IS NULL) FROM time_entries",
    )
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!((total, running), (4, 1));
}

#[sqlx::test]
async fn timers_end_after_twelve_hours(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let ids = app.create_tasks(&admin, 2).await;
    let time = format!("/tasks/{}/time", ids[0]);
    start(&app, &admin, &ids[0]).await;
    age_timers(&db, 800).await;
    assert_eq!(app.get("/timer", &admin).await.1, json!({ "entry": null }));
    let (_, read) = app.get(&time, &admin).await;
    assert_eq!(read["total_minutes"], 720);
    assert_eq!(read["entries"][0]["minutes"], 720);

    let (_, restarted) = start(&app, &admin, &ids[0]).await;
    assert_ne!(restarted["id"], read["entries"][0]["id"]);
    assert_eq!(app.get(&time, &admin).await.1["total_minutes"], 720);
    age_timers(&db, 800).await;
    start(&app, &admin, &ids[1]).await;
    assert_eq!(app.get(&time, &admin).await.1["total_minutes"], 1440);
    age_timers(&db, 800).await;
    let (_, stopped) = app.post("/timer/stop", &admin, json!({})).await;
    assert_eq!(stopped["minutes"], 720);
}

#[sqlx::test]
async fn reassignment_saves_the_old_assignees_timer(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let (other, _) = app.add_general_staff("q@example.com").await;
    let ids = app.create_tasks(&admin, 2).await;
    app.assign(&admin, &ids, BOND).await;
    start(&app, &bond, &ids[0]).await;
    start(&app, &admin, &ids[0]).await;
    age_timers(&db, 10).await;

    app.assign(&admin, &ids, BOND).await;
    assert!(app.get("/timer", &bond).await.1["entry"].is_object());
    app.assign(&admin, &ids[1..], &other.email).await;
    assert!(app.get("/timer", &bond).await.1["entry"].is_object());
    app.assign(&admin, &ids, &other.email).await;
    assert!(app.get("/timer", &bond).await.1["entry"].is_null());
    assert!(app.get("/timer", &admin).await.1["entry"].is_object());
    let (_, time) = app.get(&format!("/tasks/{}/time", ids[0]), &admin).await;
    assert_eq!(time["total_minutes"], 11);
}

#[sqlx::test]
async fn every_change_is_recorded_once(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let ids = app.create_tasks(&admin, 2).await;
    let uri = format!("/tasks/{}", ids[0]);
    app.assign(&admin, &ids, BOND).await;
    app.assign(&admin, &ids, BOND).await;
    let change = json!({ "title": "New", "priority": "high", "due_date": "2027-01-05" });
    for _ in 0..2 {
        let (status, _) = app.patch(&uri, &admin, change.clone()).await;
        assert_eq!(status, StatusCode::OK);
    }
    for _ in 0..2 {
        let body = json!({ "status": "in_progress" });
        let (status, _) = app.post(&format!("{uri}/move"), &bond, body).await;
        assert_eq!(status, StatusCode::OK);
    }
    app.patch(&uri, &admin, json!({ "due_date": null })).await;

    let mut events = history(&app, &bond, &ids[0]).await;
    // One edit writes its events within the same instant.
    events[2..5].sort_by(|a, b| a.0.cmp(&b.0));
    let event = |kind: &str, from: Value, to: Value| (kind.to_owned(), from, to);
    let expected = [
        event("created", json!(null), json!(null)),
        event("assignee", json!(null), json!("James Bond")),
        event("dates", json!(null), json!("none / 2027-01-05")),
        event("details", json!(null), json!(null)),
        event("priority", json!("medium"), json!("high")),
        event("status", json!("todo"), json!("in_progress")),
        event("dates", json!("none / 2027-01-05"), json!(null)),
    ];
    assert_eq!(events, expected);
    assert_eq!(history(&app, &admin, &ids[1]).await.len(), 2);
    let (_, body) = app.get(&format!("{uri}/history"), &admin).await;
    let actors: Vec<_> = body["events"].as_array().unwrap().iter().collect();
    assert_eq!(actors[1]["actor_name"], "James Bond");
    assert_eq!(actors[0]["actor_name"], "Admin");
}

#[sqlx::test]
async fn failed_changes_leave_no_history(db: PgPool) {
    let app = TestApp::seeded(db.clone()).await;
    let (admin, bond) = app.login_both().await;
    let body = json!({ "title": "A", "status": "done", "start_date": "2026-05-05" });
    let (_, task) = app.post("/tasks", &admin, body).await;
    let id = text(&task["id"]);
    let ids = [id.clone()];
    app.assign(&admin, &ids, BOND).await;
    start(&app, &bond, &id).await;
    let (_, me) = app.get("/auth/me", &bond).await;
    let member = format!("/teams/{GENERAL}/members/{}", text(&me["id"]));
    let reply = app
        .send(Method::DELETE, &member, &admin, String::new())
        .await;
    assert_eq!(reply.0, StatusCode::NO_CONTENT, "{}", reply.1);
    let events = count(&db, "task_events").await;

    let uri = format!("/tasks/{id}");
    let outsider = app.add_staff("q@example.com").await.0;
    let failures = [
        app.patch(&uri, &admin, json!({ "status": "todo", "title": "B" }))
            .await,
        app.post(&format!("{uri}/move"), &admin, json!({ "status": "todo" }))
            .await,
        app.patch(&uri, &admin, json!({ "due_date": "2026-05-04" }))
            .await,
        app.assign(&admin, &ids, &outsider.email).await,
    ];
    for reply in &failures {
        assert_error(reply, StatusCode::BAD_REQUEST, "validation_error");
    }
    assert_eq!(count(&db, "task_events").await, events);
    assert!(app.get("/timer", &bond).await.1["entry"].is_object());
    let today: NaiveDate = Utc::now().date_naive();
    let body = json!({ "work_date": today, "minutes": 5 });
    let reply = app.post(&format!("{uri}/time"), &bond, body).await;
    assert_eq!(reply.0, StatusCode::CREATED);
}
