# Teams, reports and time tracking worklog

## In one minute

- Teams, invites and the progress report follow `API_CONTRACT.md` and the folder rules in `ARCHITECTURE.md`.
- Staff see only their own teams and their own numbers. Anything else looks missing (404).
- An invite link works once, even when several people use it at the same moment.
- The report runs three grouped queries, however many tasks there are.
- Timers, logged time, history, calendar, performance, accomplishments and burndown are merged.
- `seed_demo` fills a separate demo database for screenshots.

## What was built

| Feature | Files, in `backend/src/` |
|---|---|
| Teams and members | `teams.rs` in `handlers/`, `workflows/`, `repositories/`, `models/` |
| Invites | `invites.rs` in the same four folders, and ` src/helpers/secret_token.rs` |
| Progress report | `reports.rs` in the same four folders |
| Timers and logged time | `time_entries.rs` in the same folders, and `models/time_entry.rs` |
| Task history | `history.rs` in the same four folders |
| Calendar and burndown | `calendar.rs` in the same four folders |
| Performance and accomplishments | `performance.rs` in the same four folders |
| Demo data | `bin/seed_demo.rs` |

The tests are `teams.rs`, `invites.rs`, `reports.rs`, `time_entries.rs` (8) and `performance.rs` (5) in `backend/tests/api/`.

## Rules to know

- **Removing a member:** this locks the membership row, then checks for open tasks. Code that gives a person an open task must lock the same row with `FOR SHARE` or `FOR KEY SHARE` until it commits.
- **Reopening a task:** the assignee must still be in the board's team. Task edit and move check this.
- **Invites:** the database keeps only the SHA-256 of the token. The token is checked before the password is hashed.
- **Expired invites:** they are hidden from the list and replaced by a new invite for the same email.
- **Percentages:** these round down, so 100% means everything is done.
- **People in the report:** `by_assignee` lists only people with at least one task. Unassigned tasks count in the totals only.

- **Timers:** each person has one running timer. Starts lock the person's row, so parallel starts run one after another.
- **12-hour limit:** a timer older than 12 hours counts as finished with 12 hours, even before it is saved.
- **History:** a task is copied before a change and compared after it, in the same transaction. Equal values write nothing.
- **Date history:** a missing date shows as `none`, as in `none / 2027-01-05`.
- **Performance:** tasks and minutes are added up separately, then joined, so no minute counts twice.

## Demo data for screenshots

It makes 5 people, 3 teams, 4 boards and 44 tasks, with history and time. It refuses any database that is not empty or whose name does not end in `_demo`.

```bash
docker exec taskapp-db-1 createdb -U taskapp taskapp_demo
cd backend
APP_ENV=development DEMO_DATABASE_URL="$(grep '^DATABASE_URL=' ../.env | cut -d= -f2- | sed 's|/[^/]*$|/taskapp_demo|')" cargo run --bin seed_demo
```

## Speed of the report

Measured on 50,000 tasks and 1,000 users in a temporary database, since deleted:

| Who | Database time for all three queries |
|---|---|
| Admin, all tasks | About 90 ms |
| Staff, own tasks | Under 1 ms |

⚠️ The admin report reads every task. If many admins open it at once on a large database, cache it for a few seconds.
