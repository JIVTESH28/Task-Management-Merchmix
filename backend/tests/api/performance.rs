//! Calendar, burndown, performance and accomplishments against known data.

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::support::*;

const MARCH: &str = "from=2026-03-01&to=2026-03-31";
const ROUTES: [&str; 4] = [
    "/calendar",
    "/reports/burndown",
    "/reports/performance",
    "/reports/accomplishments",
];

/// Two teams with a board each. Ann is in both and Ben only in the first.
struct Fixture {
    app: TestApp,
    admin: String,
    ann: String,
    ben: String,
    teams: [Uuid; 2],
    boards: [Uuid; 2],
}

/// Inserts a team with one board and the members. Returns both IDs.
async fn insert_team(db: &PgPool, name: &str, members: &[Uuid]) -> (Uuid, Uuid) {
    sqlx::query_as(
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
    .unwrap()
}

/// Inserts tasks and time for March 2026. Task F has two entries, by two people.
async fn insert_work(db: &PgPool, boards: [Uuid; 2], ann: Uuid, ben: Uuid) {
    let statements = [
        "INSERT INTO tasks (title, board_id, assigned_to_id, status, created_at, start_date,
                            due_date, completed_at, created_by_id)
         SELECT title, board, assignee, CASE WHEN done IS NULL THEN 'todo' ELSE 'done' END,
                created::timestamptz, start::date, due::date, done::timestamptz, $3
         FROM (VALUES
             ('A', $1, $3, '2026-02-10Z', '2026-02-20', '2026-03-02', '2026-03-02 23:59:59Z'),
             ('B', $1, $3, '2026-02-10Z', NULL, '2026-03-05', '2026-03-06 00:00:00Z'),
             ('C', $2, $3, '2026-03-03Z', '2026-03-31', NULL, NULL),
             ('D', $1, $4, '2026-01-01Z', '2026-01-05', '2026-01-09', '2026-03-31 23:59:59Z'),
             ('E', $1, $4, '2026-01-01Z', '2026-01-05', '2026-01-09', '2026-04-01 00:00:00Z'),
             ('F', $2, $3, '2026-02-28 23:59:59Z', NULL, NULL, '2026-03-10 12:00:00Z'),
             ('G', $2, NULL, '2026-03-10Z', '2026-02-01', '2026-05-01', NULL),
             ('H', $1, NULL, '2026-04-01Z', NULL, '2026-04-01', NULL)
         ) AS row (title, board, assignee, created, start, due, done)",
        "INSERT INTO time_entries (task_id, user_id, source, work_date, minutes)
         SELECT t.id, user_id, 'manual', day::date, minutes
         FROM (VALUES
             ('A', $3, '2026-03-01', 60), ('A', $3, '2026-03-02', 30),
             ('F', $3, '2026-03-10', 20), ('F', $4, '2026-03-10', 100),
             ('D', $4, '2026-02-28', 500), ('D', $4, '2026-03-31', 7)
         ) AS row (title, user_id, day, minutes)
         JOIN tasks t USING (title)
         WHERE t.board_id IN ($1, $2)",
    ];
    for statement in statements {
        sqlx::query(statement)
            .bind(boards[0])
            .bind(boards[1])
            .bind(ann)
            .bind(ben)
            .execute(db)
            .await
            .unwrap();
    }
}

/// Builds the fixture.
async fn fixture(db: PgPool) -> Fixture {
    let app = TestApp::seeded(db.clone()).await;
    let admin = app.login(ADMIN, ADMIN_PASSWORD).await;
    let (ann, ann_token) = app.add_staff("ann@example.com").await;
    let (ben, ben_token) = app.add_staff("ben@example.com").await;
    let one = insert_team(&db, "One", &[ann.id, ben.id]).await;
    let two = insert_team(&db, "Two", &[ann.id]).await;
    insert_work(&db, [one.1, two.1], ann.id, ben.id).await;
    Fixture {
        app,
        admin,
        ann: ann_token,
        ben: ben_token,
        teams: [one.0, two.0],
        boards: [one.1, two.1],
    }
}

/// Fetches March for the route with extra filters.
async fn march(app: &TestApp, route: &str, filter: &str, token: &str) -> Value {
    let (status, body) = app.get(&format!("{route}?{MARCH}{filter}"), token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body
}

/// Returns the sorted titles of a JSON list of tasks.
fn titles<'a>(tasks: impl IntoIterator<Item = &'a Value>) -> Vec<String> {
    let mut titles: Vec<_> = tasks.into_iter().map(|task| text(&task["title"])).collect();
    titles.sort();
    titles
}

/// Returns [assigned, completed, on_time, late, overdue, minutes] of the row with this value.
fn numbers(rows: &Value, field: &str, value: &str) -> [i64; 6] {
    let matching: Vec<_> = rows
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row[field] == value)
        .collect();
    assert_eq!(matching.len(), 1, "{field}={value}");
    [
        "assigned",
        "completed",
        "on_time",
        "late",
        "overdue",
        "minutes",
    ]
    .map(|name| matching[0][name].as_i64().unwrap())
}

#[sqlx::test]
async fn filters_and_periods_are_checked(db: PgPool) {
    let Fixture {
        app,
        admin,
        ben,
        teams,
        boards,
        ..
    } = fixture(db).await;
    for route in ROUTES {
        let own = format!("{route}?{MARCH}&team_id={}", teams[0]);
        assert_eq!(app.get(&own, &ben).await.0, StatusCode::OK);
        let hidden = format!("{route}?{MARCH}&team_id={}", teams[1]);
        let unknown = format!("{route}?{MARCH}&team_id={}", Uuid::new_v4());
        for (uri, token) in [(&hidden, &ben), (&unknown, &admin)] {
            let reply = app.get(uri, token).await;
            assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
        }
        for query in [
            "",
            "?from=2026-03-02&to=2026-03-01",
            "?from=2026-01-01&to=2027-01-02",
            "?from=x&to=2026-01-02",
        ] {
            let reply = app.get(&format!("{route}{query}"), &admin).await;
            assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
        }
    }
    for route in &ROUTES[..2] {
        let hidden = format!("{route}?{MARCH}&board_id={}", boards[1]);
        let reply = app.get(&hidden, &ben).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
        let mixed = format!("{hidden}&team_id={}", teams[0]);
        let reply = app.get(&mixed, &admin).await;
        assert_error(&reply, StatusCode::NOT_FOUND, "not_found");
    }
    for page in ["limit=0", "limit=101", "offset=-1"] {
        let uri = format!("/reports/accomplishments?{MARCH}&{page}");
        let reply = app.get(&uri, &admin).await;
        assert_error(&reply, StatusCode::BAD_REQUEST, "validation_error");
    }
}

#[sqlx::test]
async fn calendar_covers_ranges_single_dates_and_late_finishes(db: PgPool) {
    let Fixture {
        app,
        admin,
        ben,
        teams,
        boards,
        ..
    } = fixture(db).await;
    let list = |body: &Value| titles(body["tasks"].as_array().unwrap());
    let all = march(&app, "/calendar", "", &admin).await;
    assert_eq!(list(&all), ["A", "B", "C", "D", "F", "G"]);
    assert_eq!(all["truncated"], false);
    let day = |date: &str, completed: i64, minutes: i64| json!({ "date": date, "completed": completed, "minutes": minutes });
    let expected = json!([
        day("2026-03-01", 0, 60),
        day("2026-03-02", 1, 30),
        day("2026-03-06", 1, 0),
        day("2026-03-10", 1, 120),
        day("2026-03-31", 1, 7),
    ]);
    assert_eq!(all["days"], expected);

    let team = march(&app, "/calendar", &format!("&team_id={}", teams[1]), &admin).await;
    let board = march(
        &app,
        "/calendar",
        &format!("&board_id={}", boards[1]),
        &admin,
    )
    .await;
    assert_eq!(list(&team), ["C", "F", "G"]);
    assert_eq!(team, board);
    let by_email = march(&app, "/calendar", "&assignee_email=BEN@example.com", &admin).await;
    let own = march(&app, "/calendar", "", &ben).await;
    assert_eq!(list(&own), ["D"]);
    assert_eq!(own["days"], by_email["days"]);
    let expected = json!([day("2026-03-10", 0, 100), day("2026-03-31", 1, 7)]);
    assert_eq!(own["days"], expected);
    let others = march(&app, "/calendar", "&assignee_email=ann@example.com", &ben).await;
    assert_eq!(
        (&others["tasks"], &others["days"]),
        (&json!([]), &json!([]))
    );
}

#[sqlx::test]
async fn burndown_has_every_day_and_counts_older_tasks(db: PgPool) {
    let Fixture {
        app,
        admin,
        ann,
        teams,
        ..
    } = fixture(db).await;
    let all = march(&app, "/reports/burndown", "", &admin).await;
    let days = all["days"].as_array().unwrap();
    assert_eq!(days.len(), 31);
    let on = |days: &[Value], day: usize| {
        let row = &days[day - 1];
        ["remaining", "added", "completed"].map(|field| row[field].as_i64().unwrap())
    };
    assert_eq!(days[30]["date"], "2026-03-31");
    // A, B, D, E and F were open when the month began.
    let expected = [
        [5, 0, 0],
        [4, 0, 1],
        [5, 1, 0],
        [4, 0, 1],
        [4, 1, 1],
        [3, 0, 1],
    ];
    assert_eq!([1, 2, 3, 6, 10, 31].map(|day| on(days, day)), expected);
    for pair in days.windows(2) {
        let value = |row: &Value, field: &str| row[field].as_i64().unwrap();
        let change = value(&pair[1], "added") - value(&pair[1], "completed");
        assert_eq!(
            value(&pair[1], "remaining"),
            value(&pair[0], "remaining") + change
        );
    }
    let filter = format!("&team_id={}", teams[1]);
    let own = march(&app, "/reports/burndown", &filter, &ann).await;
    let own = own["days"].as_array().unwrap();
    assert_eq!([1, 3, 10].map(|day| on(own, day)[0]), [1, 2, 1]);
}

#[sqlx::test]
async fn performance_counts_a_person_in_two_teams_once(db: PgPool) {
    let Fixture {
        app,
        admin,
        ann,
        teams,
        ..
    } = fixture(db).await;
    let route = "/reports/performance";
    let all = march(&app, route, "", &admin).await;
    let (people, all_teams) = (&all["people"], &all["teams"]);
    assert_eq!(
        numbers(people, "email", "ann@example.com"),
        [4, 3, 1, 1, 0, 110]
    );
    assert_eq!(
        numbers(people, "email", "ben@example.com"),
        [2, 1, 0, 1, 0, 107]
    );
    assert_eq!(numbers(people, "email", ADMIN), [0; 6]);
    assert_eq!(people.as_array().unwrap().len(), 4);
    assert_eq!(numbers(all_teams, "name", "One"), [4, 3, 1, 2, 1, 97]);
    assert_eq!(numbers(all_teams, "name", "Two"), [2, 1, 0, 0, 1, 120]);
    assert_eq!(all_teams[1]["members"], 2);

    let team = march(&app, route, &format!("&team_id={}", teams[1]), &admin).await;
    assert_eq!(team["people"].as_array().unwrap().len(), 1);
    assert_eq!(
        numbers(&team["people"], "email", "ann@example.com"),
        [2, 1, 0, 0, 0, 20]
    );
    assert_eq!(team["teams"].as_array().unwrap().len(), 1);

    let own = march(&app, route, "", &ann).await;
    assert_eq!(own["people"].as_array().unwrap().len(), 1);
    assert_eq!(
        numbers(&own["people"], "email", "ann@example.com"),
        [4, 3, 1, 1, 0, 110]
    );
    assert_eq!(numbers(&own["teams"], "name", "One"), [2, 2, 1, 1, 0, 90]);
    assert_eq!(numbers(&own["teams"], "name", "Two"), [2, 1, 0, 0, 0, 20]);
    assert!(own["teams"][0]["members"].is_null());
}

#[sqlx::test]
async fn accomplishments_are_paged_and_scoped(db: PgPool) {
    let Fixture {
        app, admin, ann, ..
    } = fixture(db).await;
    let route = "/reports/accomplishments";
    let all = march(&app, route, "", &admin).await;
    let items = all["items"].as_array().unwrap();
    assert_eq!(all["total"], 4);
    let row = |item: &Value| {
        let minutes = item["minutes"].as_i64().unwrap();
        (
            text(&item["task"]["title"]),
            item["on_time"].clone(),
            minutes,
        )
    };
    let rows: Vec<_> = items.iter().map(row).collect();
    let expected = [
        ("D".to_owned(), json!(false), 507),
        ("F".to_owned(), json!(null), 120),
        ("B".to_owned(), json!(false), 0),
        ("A".to_owned(), json!(true), 90),
    ];
    assert_eq!(rows, expected);
    assert_eq!(
        (&items[1]["team_name"], &items[1]["board_name"]),
        (&json!("Two"), &json!("Board"))
    );

    let page = march(&app, route, "&limit=1&offset=1", &admin).await;
    assert_eq!((&page["total"], &page["items"][0]), (&json!(4), &items[1]));
    let past = march(&app, route, "&offset=9", &admin).await;
    assert_eq!((&past["total"], &past["items"]), (&json!(4), &json!([])));
    let by_email = march(&app, route, "&assignee_email=ben@example.com", &admin).await;
    assert_eq!(by_email["total"], 1);
    let own = march(&app, route, "", &ann).await;
    let own: Vec<_> = own["items"].as_array().unwrap().iter().map(row).collect();
    assert_eq!(own[0], ("F".to_owned(), json!(null), 20));
    assert_eq!(own.len(), 3);
}
