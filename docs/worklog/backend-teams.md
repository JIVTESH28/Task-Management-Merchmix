# Teams, invites and reports worklog

## In one minute

- Teams, invites and the progress report follow `API_CONTRACT.md` and the folder rules in `ARCHITECTURE.md`.
- Staff see only their own teams and their own numbers. Anything else looks missing (404).
- An invite link works once, even when several people use it at the same moment.
- The report runs three grouped queries, however many tasks there are.

## What was built

| Feature | Files, in `backend/src/` |
|---|---|
| Teams and members | `teams.rs` in `handlers/`, `workflows/`, `repositories/`, `models/` |
| Invites | `invites.rs` in the same four folders, and ` src/helpers/secret_token.rs` |
| Progress report | `reports.rs` in the same four folders |

The tests are `teams.rs`, `invites.rs` and `reports.rs` in `backend/tests/api/`.

## Rules to know

- **Removing a member:** this locks the membership row, then checks for open tasks. Code that gives a person an open task must lock the same row with `FOR SHARE` or `FOR KEY SHARE` until it commits.
- ⚠️ **Reopening a task, still open:** after a member is removed, their done tasks can be moved back to an open status. That leaves an open task with someone outside the team. Task edit and move need the same lock and check when a task leaves `done`.
- **Invites:** the database keeps only the SHA-256 of the token. The token is checked before the password is hashed.
- **Expired invites:** they are hidden from the list and replaced by a new invite for the same email.
- **Percentages:** these round down, so 100% means everything is done.
- **People in the report:** `by_assignee` lists only people with at least one task. Unassigned tasks count in the totals only.

## Speed of the report

Measured on 50,000 tasks and 1,000 users in a temporary database, since deleted:

| Who | Database time for all three queries |
|---|---|
| Admin, all tasks | About 90 ms |
| Staff, own tasks | Under 1 ms |

⚠️ The admin report reads every task. If many admins open it at once on a large database, cache it for a few seconds.
