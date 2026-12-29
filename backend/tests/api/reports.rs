//! Progress report numbers, filters and staff isolation.

use axum::http::StatusCode;
use chrono::{Days, NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

const REPORT: &str = "/reports/progress";

/// A team with one board.
struct Place {
    team: Uuid,
    board: Uuid,
}

/// Two places, two staff users and nine tasks with known numbers.
///
/// The first user is only in the first team. The second user is in both.
struct Fixture {
    app: TestApp,
    admin: String,
    staff: [String; 2],
    places: [Place; 2],
}

/// Inserts a team with one board and the given members.
async fn insert_place(db: &PgPool, name: &str, members: &[Uuid]) -> Place {
    let (team, board) = sqlx::query_as(
        "WITH team AS (INSERT INTO teams (name) VALUES ($1) RETURNING id),
              member AS (INSERT INTO team_members (team_id, user_id)
                         SELECT team.id, unnest($2::uuid[]) FROM team),
              board AS (INSERT INTO boards (team_id, name) SELECT id, 'Board' FROM team
                        RETURNING id)
         SELECT team.id, board.id FROM team, board",
    )
    .bind(name)
    .bind(members)
    .fetch_one(db)
    .await
    .unwrap();
    Place { team, board }
}

/// Inserts nine tasks. The columns due, created and completed count days from today.
async fn insert_tasks(db: &PgPool, places: &[Place; 2], users: [Uuid; 2]) {
    sqlx::query(
        "INSERT INTO tasks (title, board_id, assigned_to_id, status, priority, due_date,
                            created_at, completed_at, created_by_id)
         SELECT 'Task', board, assignee, status::task_status, priority::task_priority,
                (now() AT TIME ZONE 'UTC')::date + due,
                now() - make_interval(days => created), now() - make_interval(days => completed),
                $3
         FROM (VALUES
             ($1, $3, 'todo', 'high', -1, 0, NULL::int),
             ($1, $3, 'in_progress', 'medium', 0, 1, NULL),
             ($1, $3, 'done', 'low', -5, 29, 0),
             ($1, $4, 'in_review', 'medium', 7, 30, NULL),
             ($1, NULL, 'todo', 'low', 8, 40, NULL),
             ($2, $4, 'todo', 'high', -30, 0, NULL),
             ($2, $4, 'done', 'high', NULL, 50, 29),
             ($2, $4, 'done', 'high', 1, 50, 30),
             ($2, NULL, 'in_progress', 'medium', NULL, 0, NULL)
         ) AS row (board, assignee, status, priority, due, created, completed)",
    )
    .bind(places[0].board)
    .bind(places[1].board)
    .bind(users[0])
    .bind(users[1])
    .execute(db)
    .await
    .unwrap();
}

/// Builds the fixture.
async fn fixture(db: PgPool) -> Fixture {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (first, first_token) = app.add_staff("a@example.com").await;
    let (second, second_token) = app.add_staff("b@example.com").await;
    let places = [
        insert_place(&db, "One", &[first.id, second.id]).await,
        insert_place(&db, "Two", &[second.id]).await,
    ];
    insert_tasks(&db, &places, [first.id, second.id]).await;
    Fixture {
        app,
        admin,
        staff: [first_token, second_token],
        places,
    }
}

/// Fetches a report and checks that it covers 30 days without gaps, ending today.
async fn report(app: &TestApp, query: &str, token: &str) -> Value {
    let (status, body) = app.get(&format!("{REPORT}{query}"), token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let days = body["daily"].as_array().unwrap();
    let dates: Vec<NaiveDate> = days
        .iter()
        .map(|day| text(&day["date"]).parse().unwrap())
        .collect();
    let today = Utc::now().date_naive();
    let expected: Vec<NaiveDate> = (0..30).rev().map(|ago| today - Days::new(ago)).collect();
    assert_eq!(dates, expected);
    body
}

/// Returns (created, completed) for a day counted back from today.
fn day(report: &Value, days_ago: usize) -> (i64, i64) {
    let day = &report["daily"][29 - days_ago];
    (
        day["created"].as_i64().unwrap(),
        day["completed"].as_i64().unwrap(),
    )
}

/// Returns [total, completed, completion_percent, overdue, due_soon].
fn totals(report: &Value) -> [i64; 5] {
    [
        "total",
        "completed",
        "completion_percent",
        "overdue",
        "due_soon",
    ]
    .map(|field| report[field].as_i64().unwrap())
}

/// Returns the expected by_assignee entry for a test user.
fn person(email: &str, total: i64, completed: i64, overdue: i64) -> Value {
    json!({
        "email": email, "full_name": "Extra Staff",
        "total": total, "completed": completed, "overdue": overdue,
    })
}

#[sqlx::test]
async fn admin_report_matches_known_data(db: PgPool) {
    let Fixture { app, admin, .. } = fixture(db).await;
    let report = report(&app, "", &admin).await;
    assert_eq!(totals(&report), [9, 3, 33, 2, 2]);
    let statuses = json!({ "todo": 3, "in_progress": 2, "in_review": 1, "done": 3 });
    assert_eq!(report["by_status"], statuses);
    let priorities = json!({ "low": 2, "medium": 3, "high": 4 });
    assert_eq!(report["by_priority"], priorities);
    let mut people = report["by_assignee"].as_array().unwrap().clone();
    people.sort_by_key(|person| text(&person["email"]));
    let expected = [
        person("a@example.com", 3, 1, 1),
        person("b@example.com", 4, 2, 1),
    ];
    assert_eq!(people, expected);
    let days = [0, 1, 2, 29].map(|ago| day(&report, ago));
    assert_eq!(days, [(3, 1), (1, 0), (0, 0), (1, 1)]);
}

#[sqlx::test]
async fn filters_narrow_the_report(db: PgPool) {
    let Fixture {
        app, admin, places, ..
    } = fixture(db).await;
    let [one, two] = &places;
    let both = format!("?team_id={}&board_id={}", one.team, one.board);
    for (query, expected) in [
        (format!("?team_id={}", one.team), [5, 1, 20, 1, 2]),
        (format!("?board_id={}", two.board), [4, 2, 50, 1, 0]),
        (both, [5, 1, 20, 1, 2]),
    ] {
        let report = report(&app, &query, &admin).await;
        assert_eq!(totals(&report), expected, "{query}");
    }
    for query in [
        format!("team_id={}", Uuid::new_v4()),
        format!("board_id={}", Uuid::new_v4()),
        format!("team_id={}&board_id={}", one.team, two.board),
    ] {
        let reply = app.get(&format!("{REPORT}?{query}"), &admin).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }
    let reply = app.get(&format!("{REPORT}?team_id=x"), &admin).await;
    assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
}

#[sqlx::test]
async fn staff_see_only_their_own_numbers(db: PgPool) {
    let Fixture {
        app, staff, places, ..
    } = fixture(db).await;
    let [first, second] = &staff;
    let mine = report(&app, "", first).await;
    assert_eq!(totals(&mine), [3, 1, 33, 1, 1]);
    let expected = json!([person("a@example.com", 3, 1, 1)]);
    assert_eq!(mine["by_assignee"], expected);
    assert_eq!(day(&mine, 0), (1, 1));
    let team = report(&app, &format!("?team_id={}", places[0].team), second).await;
    assert_eq!(totals(&team), [1, 0, 0, 0, 1]);
    let expected = json!([person("b@example.com", 1, 0, 0)]);
    assert_eq!(team["by_assignee"], expected);

    for query in [
        format!("team_id={}", places[1].team),
        format!("board_id={}", places[1].board),
    ] {
        let reply = app.get(&format!("{REPORT}?{query}"), first).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }
}

#[sqlx::test]
async fn empty_report_is_all_zeros(db: PgPool) {
    let app = TestApp::new(db);
    let (_, staff) = app.add_staff("a@example.com").await;
    let report = report(&app, "", &staff).await;
    assert_eq!(totals(&report), [0; 5]);
    let statuses = json!({ "todo": 0, "in_progress": 0, "in_review": 0, "done": 0 });
    assert_eq!(report["by_status"], statuses);
    let priorities = json!({ "low": 0, "medium": 0, "high": 0 });
    assert_eq!(report["by_priority"], priorities);
    assert_eq!(report["by_assignee"], json!([]));
    assert!((0..30).all(|ago| day(&report, ago) == (0, 0)));
}

#[sqlx::test]
async fn subtasks_count_as_tasks(db: PgPool) {
    let Fixture { app, admin, .. } = fixture(db.clone()).await;
    sqlx::query(
        "INSERT INTO tasks (title, created_by_id, board_id, parent_id)
         SELECT 'Subtask', created_by_id, board_id, id FROM tasks LIMIT 1",
    )
    .execute(&db)
    .await
    .unwrap();
    assert_eq!(totals(&report(&app, "", &admin).await)[0], 10);
}

#[sqlx::test]
async fn anonymous_callers_get_no_report(db: PgPool) {
    let reply = TestApp::new(db).get(REPORT, "").await;
    assert_error(&reply, StatusCode::UNAUTHORIZED, "unauthorized");
}
