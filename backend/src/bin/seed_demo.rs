//! Fills an empty demo database with a team's work, for screenshots only.
//!
//! Dates are relative to today. Runs on the same day give the same tasks, history and time.

use std::{collections::HashMap, env, str::FromStr};

use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use sqlx::{
    PgConnection, PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use taskapp::{
    helpers::password::PasswordService,
    models::user::{Role, SeedUser},
    repositories::users,
};
use uuid::Uuid;

const ADMIN_PASSWORD: &str = "Admin@12345";
const STAFF_PASSWORD: &str = "Bond@12345";
const GENERAL_ID: Uuid = Uuid::from_u128(1);
const DAY_START_HOUR: i64 = 9;
const MAX_DAY_MINUTES: i64 = 8 * 60;

const PEOPLE: [(&str, &str); 5] = [
    ("Admin", "admin@example.com"),
    ("James Bond", "jamesbond@example.com"),
    ("Maya Patel", "maya@example.com"),
    ("Leo Martin", "leo@example.com"),
    ("Sara Kim", "sara@example.com"),
];
const ADMIN: usize = 0;
const BOND: Option<usize> = Some(1);
const MAYA: Option<usize> = Some(2);
const LEO: Option<usize> = Some(3);
const SARA: Option<usize> = Some(4);

/// New teams with the people in them. Everyone is also in General.
const TEAMS: [(&str, &[usize]); 2] = [("Product", &[0, 1, 2, 3]), ("Operations", &[0, 1, 2, 4])];
/// New boards with the index of their team.
const BOARDS: [(&str, usize); 3] = [("Website", 0), ("Mobile app", 0), ("Support", 1)];
const GENERAL: usize = 0;
const WEBSITE: usize = 1;
const MOBILE: usize = 2;
const SUPPORT: usize = 3;

/// Statuses a task went through, in order.
type Path = &'static [&'static str];
const TODO: Path = &["todo"];
const WORKING: Path = &["todo", "in_progress"];
const REVIEW: Path = &["todo", "in_progress", "in_review"];
const TESTING: Path = &["todo", "in_progress", "in_test"];
const RETRY: Path = &["todo", "in_progress", "in_test", "retry"];
const DONE: Path = &["todo", "in_progress", "in_review", "done"];
const DONE_TESTED: Path = &["todo", "in_progress", "in_test", "done"];
const DONE_RETRIED: Path = &["todo", "in_progress", "in_test", "retry", "in_test", "done"];

/// Title, board, assignee, priority, [created, start, due, last day of work], path.
/// Days count from today. The last day matters only for finished tasks.
type Row = (
    &'static str,
    usize,
    Option<usize>,
    &'static str,
    [i64; 4],
    Path,
);

#[rustfmt::skip]
const TASKS: [Row; 44] = [
    ("Plan the website launch", WEBSITE, BOND, "high", [-60, -58, -50, -51], DONE),
    ("Agree on the page list", WEBSITE, BOND, "medium", [-60, -57, -53, -54], DONE),
    ("Write the launch brief", WEBSITE, MAYA, "medium", [-59, -56, -52, -52], DONE),
    ("Design the home page", WEBSITE, MAYA, "high", [-58, -52, -44, -41], DONE),
    ("Build the page header", WEBSITE, LEO, "medium", [-55, -48, -40, -42], DONE_TESTED),
    ("Build the page footer", WEBSITE, LEO, "low", [-55, -41, -36, -37], DONE_TESTED),
    ("Add the contact form", WEBSITE, BOND, "high", [-48, -40, -32, -29], DONE_RETRIED),
    ("Check colours and contrast", WEBSITE, MAYA, "medium", [-44, -36, -30, -31], DONE),
    ("Speed up image loading", WEBSITE, LEO, "medium", [-38, -30, -22, -23], DONE_TESTED),
    ("Write the help pages", WEBSITE, BOND, "medium", [-30, -21, -12, -13], DONE),
    ("Launch checklist", WEBSITE, BOND, "high", [-24, -14, 6, 0], WORKING),
    ("Test the forms on phones", WEBSITE, BOND, "high", [-24, -12, -3, 0], RETRY),
    ("Fix broken links", WEBSITE, LEO, "medium", [-20, -9, -7, -6], DONE_TESTED),
    ("Prepare the launch email", WEBSITE, BOND, "medium", [-12, 4, 11, 0], TODO),
    ("Plan the mobile app", MOBILE, LEO, "high", [-57, -54, -47, -48], DONE),
    ("Draw the sign-in screens", MOBILE, MAYA, "high", [-54, -46, -38, -39], DONE),
    ("Build the sign-in screens", MOBILE, LEO, "high", [-50, -36, -25, -24], DONE_RETRIED),
    ("Show tasks as a list", MOBILE, BOND, "medium", [-46, -34, -26, -26], DONE_TESTED),
    ("Show tasks as a board", MOBILE, BOND, "medium", [-40, -25, -15, -17], DONE_TESTED),
    ("Add push messages", MOBILE, LEO, "medium", [-34, -20, -8, -5], DONE_TESTED),
    ("Keep tasks when offline", MOBILE, LEO, "high", [-26, -13, 2, 0], TESTING),
    ("Add a dark theme", MOBILE, MAYA, "low", [-22, -11, 3, 0], REVIEW),
    ("Write store descriptions", MOBILE, MAYA, "medium", [-16, 3, 12, 0], TODO),
    ("Publish the first test version", MOBILE, LEO, "high", [-10, 8, 20, 0], TODO),
    ("Set up the support inbox", SUPPORT, SARA, "high", [-59, -57, -52, -53], DONE),
    ("Write reply templates", SUPPORT, SARA, "medium", [-55, -50, -43, -44], DONE),
    ("Sort open customer requests", SUPPORT, SARA, "medium", [-47, -42, -35, -32], DONE),
    ("Train the new helpers", SUPPORT, MAYA, "medium", [-42, -29, -21, -21], DONE),
    ("Collect common questions", SUPPORT, SARA, "low", [-36, -28, -19, -20], DONE),
    ("Set reply time goals", SUPPORT, BOND, "medium", [-28, -11, -9, -8], DONE),
    ("Answer waiting requests", SUPPORT, SARA, "high", [-21, -10, -2, 0], WORKING),
    ("Review last month's requests", SUPPORT, SARA, "medium", [-18, -16, -10, -11], DONE),
    ("Plan weekend cover", SUPPORT, SARA, "medium", [-9, 5, 15, 0], TODO),
    ("Survey ten customers", SUPPORT, MAYA, "low", [-14, -6, 5, 0], WORKING),
    ("Order new laptops", GENERAL, Some(ADMIN), "medium", [-52, -49, -42, -43], DONE),
    ("Update the staff handbook", GENERAL, SARA, "low", [-39, -26, -14, -12], DONE),
    ("Book the team day", GENERAL, BOND, "low", [-25, -19, -11, -14], DONE),
    ("Review tool costs", GENERAL, LEO, "medium", [-17, -4, 4, 0], WORKING),
    ("Prepare the monthly report", GENERAL, Some(ADMIN), "high", [-8, -5, 1, 0], REVIEW),
    ("Choose a new meeting tool", GENERAL, None, "low", [-7, 10, 24, 0], TODO),
    ("Plan next quarter", GENERAL, Some(ADMIN), "high", [-6, 14, 28, 0], TODO),
    ("Renew the security training", GENERAL, BOND, "medium", [-13, -8, -4, 0], TODO),
    ("Save filters on the board", MOBILE, BOND, "medium", [-18, -9, 4, 0], TESTING),
    ("Show task counts per person", MOBILE, BOND, "medium", [-15, -7, 2, 0], REVIEW),
];

/// Subtask and parent, as places in `TASKS`.
const SUBTASKS: [(usize, usize); 8] = [
    (1, 0),
    (2, 0),
    (11, 10),
    (12, 10),
    (13, 10),
    (15, 16),
    (22, 23),
    (25, 27),
];

/// Source, target and kind of each link, as places in `TASKS`.
const LINKS: [(usize, usize, &str); 7] = [
    (3, 4, "blocks"),
    (14, 16, "blocks"),
    (11, 13, "blocks"),
    (20, 23, "blocks"),
    (7, 21, "relates_to"),
    (28, 9, "relates_to"),
    (40, 39, "relates_to"),
];

const NOTES: [&str; 5] = [
    "First version",
    "Worked through feedback",
    "Checked with the team",
    "Tidied up details",
    "",
];

/// Refuses anything but an empty demo database, then fills it in one transaction.
#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    ensure!(
        env::var("APP_ENV").is_ok_and(|value| value == "development"),
        "refused: APP_ENV must be development"
    );
    let url = env::var("DEMO_DATABASE_URL").context("refused: DEMO_DATABASE_URL is not set")?;
    let db = connect(&url).await?;
    sqlx::migrate!().run(&db).await?;

    let mut transaction = db.begin().await?;
    sqlx::query("LOCK TABLE tasks IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *transaction)
        .await?;
    let tasks: i64 = sqlx::query_scalar("SELECT count(*) FROM tasks")
        .fetch_one(&mut *transaction)
        .await?;
    ensure!(tasks == 0, "refused: the database already holds tasks");
    let people = insert_people(&mut transaction).await?;
    let boards = insert_places(&mut transaction, &people).await?;
    insert_statuses(&mut transaction).await?;
    insert_work(&mut transaction, &people, &boards).await?;
    transaction.commit().await?;
    println!("Seeded {} tasks for {} people.", TASKS.len(), PEOPLE.len());
    Ok(())
}

/// Connects only when the URL and the server both name a database ending in `_demo`.
async fn connect(url: &str) -> Result<PgPool> {
    let options = PgConnectOptions::from_str(url)
        .map_err(|_| anyhow::anyhow!("DEMO_DATABASE_URL is not valid"))?;
    ensure!(
        options.get_database().is_some_and(is_demo),
        "refused: the database name must end in _demo"
    );
    let db = PgPoolOptions::new()
        .max_connections(2)
        .connect_with(options)
        .await?;
    let name: String = sqlx::query_scalar("SELECT current_database()::text")
        .fetch_one(&db)
        .await?;
    ensure!(is_demo(&name), "refused: connected to {name}");
    Ok(db)
}

/// Reports whether the database name marks a demo database.
fn is_demo(name: &str) -> bool {
    name.ends_with("_demo")
}

/// Creates the people in General and returns their IDs in order.
async fn insert_people(db: &mut PgConnection) -> Result<Vec<Uuid>> {
    let passwords = PasswordService::new()?;
    let admin_hash = passwords.hash(ADMIN_PASSWORD.into()).await?;
    let staff_hash = passwords.hash(STAFF_PASSWORD.into()).await?;
    let mut ids = Vec::new();
    for (place, (full_name, email)) in PEOPLE.into_iter().enumerate() {
        let (role, hash) = match place {
            ADMIN => (Role::Admin, &admin_hash),
            _ => (Role::Staff, &staff_hash),
        };
        let user = SeedUser {
            full_name,
            email,
            hashed_password: hash.clone(),
            role,
        };
        ids.push(users::upsert(&mut *db, &user).await?.id);
    }
    users::join_general_team(&mut *db, &ids).await?;
    Ok(ids)
}

/// Creates the teams and boards. Returns the board IDs in order, General first.
async fn insert_places(db: &mut PgConnection, people: &[Uuid]) -> Result<Vec<Uuid>> {
    for (place, (name, members)) in TEAMS.into_iter().enumerate() {
        let members: Vec<_> = members.iter().map(|&member| people[member]).collect();
        sqlx::query("INSERT INTO teams (id, name, created_by_id) VALUES ($1, $2, $3)")
            .bind(demo_id(1, place))
            .bind(name)
            .bind(people[ADMIN])
            .execute(&mut *db)
            .await?;
        sqlx::query("INSERT INTO team_members (team_id, user_id) SELECT $1, unnest($2::uuid[])")
            .bind(demo_id(1, place))
            .bind(members)
            .execute(&mut *db)
            .await?;
    }
    let mut ids = vec![GENERAL_ID];
    for (place, (name, team)) in BOARDS.into_iter().enumerate() {
        let id = demo_id(2, place);
        sqlx::query(
            "INSERT INTO boards (id, team_id, name, created_by_id) VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(demo_id(1, team))
        .bind(name)
        .bind(people[ADMIN])
        .execute(&mut *db)
        .await?;
        ids.push(id);
    }
    Ok(ids)
}

/// Adds "In test" and "Retry" before the finished statuses.
async fn insert_statuses(db: &mut PgConnection) -> Result<()> {
    sqlx::query("UPDATE statuses SET position = position + 2 WHERE category = 'done'")
        .execute(&mut *db)
        .await?;
    sqlx::query(
        "INSERT INTO statuses (key, name, category, position)
         SELECT v.key, v.name, 'active', v.step + max(s.position)
         FROM statuses s, (VALUES ('in_test', 'In test', 1), ('retry', 'Retry', 2))
                          AS v (key, name, step)
         WHERE s.category = 'active'
         GROUP BY v.key, v.name, v.step",
    )
    .execute(&mut *db)
    .await?;
    Ok(())
}

/// Creates the tasks with their history and time, then the subtasks and links.
async fn insert_work(db: &mut PgConnection, people: &[Uuid], boards: &[Uuid]) -> Result<()> {
    let today = Utc::now().date_naive();
    let mut booked = HashMap::new();
    for (place, row) in TASKS.iter().enumerate() {
        let events = history(row, today);
        insert_task(db, place, row, &events, people, boards, today).await?;
        insert_events(db, place, &events, people).await?;
        insert_time(db, place, row, people, today, &mut booked).await?;
    }
    for (child, parent) in SUBTASKS {
        sqlx::query("UPDATE tasks SET parent_id = $2 WHERE id = $1")
            .bind(demo_id(3, child))
            .bind(demo_id(3, parent))
            .execute(&mut *db)
            .await?;
    }
    for (source, target, kind) in LINKS {
        sqlx::query(
            "INSERT INTO task_links (source_id, target_id, kind)
             VALUES ($1, $2, $3::task_link_kind)",
        )
        .bind(demo_id(3, source))
        .bind(demo_id(3, target))
        .bind(kind)
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

/// One entry in a task's history.
struct Event {
    at: DateTime<Utc>,
    /// Place in `PEOPLE`.
    actor: usize,
    kind: &'static str,
    from: Option<&'static str>,
    to: Option<&'static str>,
}

/// Returns a task's history, oldest first: created, assigned, then each step of its path.
fn history(row: &Row, today: NaiveDate) -> Vec<Event> {
    let &(_, _, assignee, _, [created, start, _, _], path) = row;
    let created = at(today, created, 8 * 60);
    let mut events = vec![Event {
        at: created,
        actor: ADMIN,
        kind: "created",
        from: None,
        to: None,
    }];
    let Some(assignee) = assignee else {
        return events;
    };
    events.push(Event {
        at: created + Duration::minutes(5),
        actor: ADMIN,
        kind: "assignee",
        from: None,
        to: Some(PEOPLE[assignee].0),
    });
    let first = at(today, start, 8 * 60 + 30);
    let last = at(today, last_day(row), 18 * 60);
    // A finished task ends on its last step. An open one is still in its last step.
    let gaps = path.len() as i32 - 1 - i32::from(is_done(row));
    events.extend(path.windows(2).zip(0..).map(|(step, number)| Event {
        at: first + (last - first) * number / gaps.max(1),
        actor: assignee,
        kind: "status",
        from: Some(step[0]),
        to: Some(step[1]),
    }));
    events
}

/// Stores a task whose status and dates follow from its history.
async fn insert_task(
    db: &mut PgConnection,
    place: usize,
    row: &Row,
    events: &[Event],
    people: &[Uuid],
    boards: &[Uuid],
    today: NaiveDate,
) -> Result<()> {
    let &(title, board, assignee, priority, [_, start, due, _], path) = row;
    let updated = events[events.len() - 1].at;
    let description = format!(
        "{title}.\n\nFinished when the result is checked and the {} knows about it.",
        ["whole company", "web team", "app team", "support team"][board]
    );
    sqlx::query(
        "INSERT INTO tasks (id, title, description, status, priority, created_by_id, assigned_to_id,
                            created_at, updated_at, board_id, start_date, due_date, completed_at,
                            position)
         VALUES ($1, $2, $3, $4, $5::task_priority, $6, $7, $8, $9, $10, $11, $12, $13, $14)",
    )
    .bind(demo_id(3, place))
    .bind(title)
    .bind(description)
    .bind(path[path.len() - 1])
    .bind(priority)
    .bind(people[ADMIN])
    .bind(assignee.map(|assignee| people[assignee]))
    .bind(events[0].at)
    .bind(updated)
    .bind(boards[board])
    .bind(today + Duration::days(start))
    .bind(today + Duration::days(due))
    .bind(is_done(row).then_some(updated))
    .bind((place + 1) as f64 * 1024.0)
    .execute(&mut *db)
    .await?;
    Ok(())
}

/// Stores a task's history.
async fn insert_events(
    db: &mut PgConnection,
    place: usize,
    events: &[Event],
    people: &[Uuid],
) -> Result<()> {
    for (number, event) in events.iter().enumerate() {
        sqlx::query(
            "INSERT INTO task_events (id, task_id, actor_id, kind, from_value, to_value, created_at)
             VALUES ($1, $2, $3, $4::task_event_kind, $5, $6, $7)",
        )
        .bind(demo_id(4, place * 100 + number))
        .bind(demo_id(3, place))
        .bind(people[event.actor])
        .bind(event.kind)
        .bind(event.from)
        .bind(event.to)
        .bind(event.at)
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

/// Logs planning time for tasks in `todo`, and work on every second day for the others.
///
/// A person's entries on one day follow each other.
async fn insert_time(
    db: &mut PgConnection,
    place: usize,
    row: &Row,
    people: &[Uuid],
    today: NaiveDate,
    booked: &mut HashMap<(usize, i64), i64>,
) -> Result<()> {
    let &(_, _, Some(assignee), _, [created, start, _, _], path) = row else {
        return Ok(());
    };
    let (first, last) = match path.len() {
        1 => (created, created),
        _ => (start, last_day(row)),
    };
    for day in (first..=last).step_by(2) {
        let number = (day - first) as usize;
        let minutes = 45 + (place * 37 + number * 23) as i64 % 150;
        let used = booked.entry((assignee, day)).or_default();
        if *used + minutes > MAX_DAY_MINUTES {
            continue;
        }
        let started = at(today, day, DAY_START_HOUR * 60 + *used);
        let is_timer = (place + number / 2).is_multiple_of(2);
        *used += minutes;
        sqlx::query(
            "INSERT INTO time_entries (id, task_id, user_id, source, work_date, started_at, minutes,
                                       note, created_at)
             VALUES ($1, $2, $3, $4::time_source, $5, $6, $7, $8, $9)",
        )
        .bind(demo_id(5, place * 100 + number))
        .bind(demo_id(3, place))
        .bind(people[assignee])
        .bind(if is_timer { "timer" } else { "manual" })
        .bind(started.date_naive())
        .bind(is_timer.then_some(started))
        .bind(minutes as i32)
        .bind(if path.len() == 1 { "Planning" } else { NOTES[(place + number) % NOTES.len()] })
        .bind(started)
        .execute(&mut *db)
        .await?;
    }
    Ok(())
}

/// Reports whether the task ended.
fn is_done(row: &Row) -> bool {
    row.5.ends_with(&["done"])
}

/// Returns the last day with work: the finishing day, or yesterday for open tasks.
fn last_day(row: &Row) -> i64 {
    if is_done(row) { row.4[3] } else { -1 }
}

/// Returns the time on a day counted from today.
fn at(today: NaiveDate, day: i64, minute: i64) -> DateTime<Utc> {
    today.and_time(NaiveTime::MIN).and_utc() + Duration::days(day) + Duration::minutes(minute)
}

/// Returns a fixed ID for the numbered row of a kind.
fn demo_id(kind: u128, number: usize) -> Uuid {
    Uuid::from_u128(0xdec0_0000_0000_4000_8000_0000_0000_0000 | kind << 40 | number as u128)
}
