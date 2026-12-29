# API contract

The backend and the UI both build against this file. Change it here first.

Base URL: `http://localhost:8080`. JSON everywhere. Field names are snake_case.
Protected routes need `Authorization: Bearer <jwt>`.

## Errors

Every error has the same shape:

```json
{ "error": { "code": "forbidden", "message": "Only admins can create tasks." } }
```

| Status | Code | When |
|---|---|---|
| 400 | `validation_error` | Bad or missing input, malformed JSON |
| 401 | `unauthorized` | Missing, invalid or expired JWT |
| 401 | `invalid_credentials` | Wrong email or password (same message for both) |
| 401 | `invalid_code` | 2FA code is wrong, expired, used, or out of attempts |
| 403 | `forbidden` | Role is not allowed |
| 405 | `method_not_allowed` | The route exists, but not for this method |
| 409 | `conflict` | The name, email or link already exists, or a limit is reached |
| 404 | `not_found` | Unknown record, or a dev route outside development |
| 413 | `payload_too_large` | Body over 64 KB |
| 429 | `rate_limited` | Too many failed logins. Sends `Retry-After` |
| 503 | `unavailable` | No database connection within the timeout |
| 500 | `internal` | Anything else. Details go to the log only |

## Types

- `role`: `admin` or `staff`
- `status`: the key of a status. Always there: `todo`, `in_progress`, `in_review`, `done`. Admins can add more, see "Statuses and burndown"
- `priority`: `low`, `medium`, `high`
- `Task`: `{ id, title, description, status, priority, assigned_to, assigned_to_name, board_id, parent_id, start_date, due_date, completed_at, position, subtask_count, subtasks_done, created_at, updated_at }`. `assigned_to` is an email or null. Dates are `YYYY-MM-DD` or null.
- `Team`: `{ id, name, member_count }`. `Board`: `{ id, team_id, team_name, name }`.
- `User`: `{ id, full_name, email, role }`

## Routes

| Route | Access | Request | Success |
|---|---|---|---|
| `GET /health` | public | | 200 `{status, database, redis}` |
| `POST /seed/users` | dev only | | 200 `{users: [User, User]}`. Safe to repeat |
| `POST /auth/login` | public | `{email, password}` | 200 `{login_challenge_id, expires_in_seconds, message}`. Never a token, in any environment |
| `GET /dev/email-logs/latest?email=` | dev only | `email` is optional | 200 `{to, subject, code, login_challenge_id, created_at}` |
| `POST /auth/verify-2fa` | public | `{login_challenge_id, code}` | 200 `{access_token, token_type, expires_in_seconds, user}`, and sets the refresh cookie |
| `POST /auth/refresh` | refresh cookie | no body | 200, same body as `verify-2fa`, and a new refresh cookie |
| `POST /auth/logout` | refresh cookie, optional | no body | 204. Ends this session and clears the cookie |
| `GET /auth/me` | signed in | | 200 `User` |
| `GET /users` | admin | | 200 `{users: [User]}` |
| `POST /tasks` | admin | `{title, description?, priority?, status?, board_id?, parent_id?, start_date?, due_date?}` | 201 `Task` |
| `GET /tasks?limit=&offset=` | admin | limit 1 to 100, default 50 | 200 `{tasks: [Task], total}` |
| `POST /tasks/assign` | admin | `{task_ids: [uuid], assignee_email}` | 200 `{tasks: [Task], assigned_count}` |
| `PATCH /tasks/{id}` | admin: any field. staff: `status` on own tasks | `{title?, description?, status?, priority?, start_date?, due_date?, parent_id?}`. Null clears a date or the parent | 200 `Task` |
| `GET /tasks/view-my-tasks` | signed in | | 200, see below |
| `GET /notifications` | signed in | | 200 `{notifications: [{id, message, task_id, read, created_at}], unread_count}`, newest 20 |
| `POST /notifications/read` | signed in | | 204. Marks all of the caller's as read |

Swagger UI is at `/docs`.

`GET /tasks/view-my-tasks`:

```json
{
  "user": { "email": "jamesbond@example.com", "role": "staff" },
  "tasks": [{ "id": "...", "title": "...", "status": "todo", "priority": "high", "assigned_to": "jamesbond@example.com" }],
  "summary": { "total_assigned_tasks": 3 },
  "cache": { "hit": false }
}
```

## Rules

- Seeded users: `admin@example.com` (Admin) and `jamesbond@example.com` (James Bond).
- Assignment is all or nothing. If one task ID is unknown, nothing is assigned.
- A staff member editing someone else's task gets 404, so task IDs do not leak.
- Assigning a task notifies the new assignee.

# Planning features

Inspired by Plane (github.com/makeplane/plane). Ideas only: Plane is AGPL-3.0, so none of its code is copied.

## Routes

| Route | Access | Request | Success |
|---|---|---|---|
| `GET /teams` | signed in. Staff: own teams | | 200 `{teams: [Team]}` |
| `POST /teams` | admin | `{name}` | 201 `Team`. The creator becomes a member |
| `GET /teams/{id}/members` | admin, or a member | | 200 `{members: [User]}` |
| `POST /teams/{id}/members` | admin | `{user_ids: [uuid]}` | 200 `{members: [User]}`. Safe to repeat |
| `DELETE /teams/{id}/members/{user_id}` | admin | | 204. 409 while they have open tasks in the team |
| `GET /boards?team_id=` | signed in. Staff: boards of own teams | | 200 `{boards: [Board]}` |
| `POST /boards` | admin | `{team_id, name}` | 201 `Board` |
| `GET /boards/{id}/tasks` | admin: all. staff: own tasks only | `?assignee_email=&priority=` | 200 `{board: Board, tasks: [Task], truncated}`, ordered by status then position, at most 500 |
| `GET /tasks/{id}` | admin, or the assignee | | 200 `{task: Task, parent: TaskRef or null, subtasks: [TaskRef], links: [{id, relation, task: TaskRef}]}` |
| `DELETE /tasks/{id}` | admin | | 204. Also deletes its subtasks |
| `POST /tasks/{id}/move` | admin, or the assignee | `{status, before_id?, after_id?}` | 200 `Task` |
| `POST /tasks/{id}/links` | admin | `{target_id, kind}` | 201 `{id, relation, task: TaskRef}` |
| `DELETE /tasks/{id}/links/{link_id}` | admin | | 204 |
| `POST /invites` | admin | `{email, full_name, role, team_ids}` | 201 `{id, email, token, expires_at}`. The token is shown once |
| `GET /invites` | admin | | 200 `{invites: [{id, email, full_name, role, expires_at}]}`, pending only |
| `DELETE /invites/{id}` | admin | | 204 |
| `POST /invites/preview` | public | `{token}` | 200 `{email, full_name}` |
| `POST /invites/accept` | public | `{token, password}` | 201 `User`. They then sign in normally |
| `GET /reports/progress?team_id=&board_id=` | admin: all. staff: own tasks only | | 200, see below |

- `TaskRef`: `{ id, title, status, assigned_to_name, due_date }`.
- `kind`: `blocks`, `relates_to`, `duplicates`. `relation` is seen from the open task: `blocks`, `blocked_by`, `relates_to`, `duplicates`, `duplicated_by`.

`GET /reports/progress`:

```json
{
  "total": 5, "completed": 1, "completion_percent": 20, "overdue": 1, "due_soon": 2,
  "by_status": { "todo": 2, "in_progress": 1, "in_review": 1, "done": 1 },
  "by_priority": { "low": 1, "medium": 2, "high": 2 },
  "by_assignee": [{ "email": "jamesbond@example.com", "full_name": "James Bond", "total": 3, "completed": 1, "overdue": 0 }],
  "daily": [{ "date": "2026-12-29", "created": 5, "completed": 1 }]
}
```

`daily` covers the last 30 days with no gaps, in UTC. `due_soon` means open and due today or in the next 7 days. `overdue` means open with a due date before today.

## Rules

- Staff see only tasks assigned to them, everywhere: boards, details, reports, parents, subtasks and links.
- A task assigned to someone needs that person in the board's team, otherwise 400. The same goes for the two seeded users, who are in the General team.
- A task without `board_id` goes to the General board, ID `00000000-0000-0000-0000-000000000001`.
- Subtasks go one level deep. A subtask is on the same board as its parent and cannot have its own subtasks.
- `due_date` cannot be before `start_date`.
- `completed_at` is set when a task becomes `done` and cleared when it leaves `done`.
- Moving: `after_id` is the task directly above and `before_id` the one directly below. With neither, the task goes to the end of the column. The server picks the position and spreads positions out again when the gap gets too small.
- Every change to a task (edit, move, delete, assign) clears the cache of the affected assignees.
- Invites last 7 days, work once, and only the token's SHA-256 hash is stored. Passwords are 10 to 128 characters.
- Login is limited to 10 failed tries per email and IP address in 5 minutes. A good login clears the count. One address can fail at most 50 times in 5 minutes across all emails. People behind one shared address share that limit. Passwords over 128 characters are rejected before hashing.

# Sign-in tokens

There are three, and each has one job.

| Token | What it is | Lives | Kept where |
|---|---|---|---|
| Challenge ID | Proves the password step passed. Gives no access | 5 minutes, one use | Browser memory. Database row with a keyed hash of the code |
| Access token | Signed JWT sent with each request | 15 minutes | Browser memory only |
| Refresh token | Random 256-bit value that gets a new access token | 7 days from sign-in, not extended | HttpOnly cookie. Only its SHA-256 hash in the database |

## Challenge rules

- Two-factor sign-in is always on. There is no setting to turn it off.
- A new login cancels the person's earlier unused challenges.
- Each challenge allows 5 tries. A person also gets at most 10 wrong codes in 15 minutes across all challenges, then 429 with `Retry-After`.
- Unknown, expired, used and cancelled challenges give the same 401 `invalid_code`.
- A challenge ID or refresh token is never accepted as a Bearer token.

## Access token rules

- HS256 only. The API checks signature, expiry, issuer, audience and token type.
- The role is read from the database user, so a changed role or removed user takes effect at once.
- It carries the session ID. Signing out ends that session, and its access tokens stop working at once.

## Refresh token rules

- Cookie: `taskapp_refresh`, `HttpOnly`, `SameSite=Strict`, `Path=/auth`, and `Secure` outside development.
- Every refresh replaces the token. The old one stops working.
- If an old token is used again more than 10 seconds after it was replaced, the whole session is ended, because it may be stolen. Within 10 seconds it is treated as a repeat request and works.
- `/auth/refresh` and `/auth/logout` reject a request whose `Origin` is present but not in the allowed list, with 403.
- A missing, unknown, expired or revoked token gives 401 `unauthorized` and clears the cookie.
- Tokens are never put in a URL, a log or a response body, except the access token in the two bodies above.
- CORS allows credentials for the listed origins only, never `*`.

# Calendar, time, history and performance

| Route | Access | Request | Success |
|---|---|---|---|
| `GET /timer` | signed in | | 200 `{entry: TimeEntry or null}`, the caller's running timer |
| `POST /tasks/{id}/timer` | admin, or the assignee | no body | 201 `TimeEntry`. Saves and stops the caller's other running timer first |
| `POST /timer/stop` | signed in | `{note?}` | 200 `TimeEntry`. 404 when nothing is running |
| `GET /tasks/{id}/time` | admin: everyone's. assignee: own | | 200 `{entries: [TimeEntry], total_minutes}`, newest first, at most 200 |
| `POST /tasks/{id}/time` | admin, or the assignee | `{work_date, minutes, note?}` | 201 `TimeEntry` |
| `DELETE /time/{id}` | admin, or its owner | | 204 |
| `GET /tasks/{id}/history` | admin, or the assignee | | 200 `{events: [{id, kind, from, to, actor_name, created_at}]}`, newest first, at most 200 |
| `GET /calendar?from=&to=&team_id=&board_id=&assignee_email=` | admin: all. staff: own | at most 366 days | 200 `{tasks: [Task], days: [{date, completed, minutes}], truncated}` |
| `GET /reports/performance?from=&to=&team_id=` | admin: all. staff: own numbers | at most 366 days | 200, see below |
| `GET /reports/accomplishments?from=&to=&team_id=&assignee_email=&limit=&offset=` | admin: all. staff: own | limit 1 to 100 | 200 `{items: [{task: TaskRef, team_name, board_name, completed_at, on_time, minutes}], total}`, newest first |

- `TimeEntry`: `{ id, task_id, task_title, user_name, source, work_date, started_at, minutes, note, created_at }`. `source` is `timer` or `manual`. `minutes` is null while running.
- `/calendar` returns tasks whose start-to-due range touches the period, or that were finished in it, at most 1,000. A task with one date counts on that day. `days` has only days with something in them. The roadmap uses this route too.

`GET /reports/performance`:

```json
{
  "teams": [{ "id": "...", "name": "General", "members": 2, "assigned": 5, "completed": 3, "on_time": 2, "late": 1, "overdue": 1, "minutes": 480 }],
  "people": [{ "email": "...", "full_name": "...", "assigned": 5, "completed": 3, "on_time": 2, "late": 1, "overdue": 1, "minutes": 480 }]
}
```

- `completed`, `on_time`, `late` and `minutes` count the period. `assigned` and `overdue` are as of now.
- `late` means finished after the due date. `on_time` means on or before it. A finished task without a due date is in neither, and `on_time` is null in accomplishments.
- With `team_id`, people are that team's members, and their numbers cover that team's boards only.
- Staff get only themselves in `people`, and their own numbers in `teams`, with `members` as null.
- A timer runs for at most 12 hours. After that it is saved as 12 hours. Timer time is rounded up to a full minute.
- `work_date` cannot be in the future (one day of slack for time zones). All other dates are in UTC.
- Each change to a task writes its history in the same transaction. A PATCH that changes nothing writes nothing. Moving within a column writes nothing.
- `from` and `to` in history are the plain old and new values: status, priority, person's name, or `start / due`. For `details` both are null.
- Losing a task (reassigned) stops and saves the old assignee's running timer on it.

# Statuses and burndown

Four statuses are always there. Admins can add more, such as "In test" or "Retry". They are shared by all boards, so charts can compare teams.

| Route | Access | Request | Success |
|---|---|---|---|
| `GET /statuses` | signed in | | 200 `{statuses: [Status]}`, in board order |
| `POST /statuses` | admin | `{name, category}` | 201 `Status`. Placed after the last status of its category |
| `PATCH /statuses/{key}` | admin | `{name?, before_key?}` | 200 `Status`. `before_key` null moves it to the end |
| `DELETE /statuses/{key}` | admin | | 204. 409 for the four built-in ones, or while tasks use it |
| `GET /reports/burndown?from=&to=&team_id=&board_id=&assignee_email=` | admin: all. staff: own tasks only | at most 366 days | 200 `{days: [{date, remaining, added, completed}]}`, no gaps |

- `Status`: `{ key, name, category, position, built_in }`.
- `category`: `todo`, `active` or `done`. It cannot be changed later. Built in: `todo` is `todo`, `in_progress` and `in_review` are `active`, `done` is `done`.
- `key` is made from the name once (`in_test`) and never changes. Names are 1 to 40 characters and unique, ignoring case. At most 12 statuses. A duplicate name or a 13th status gives 409.
- Everywhere this contract says a task is done, it means its status has the category `done`.
- `by_status` in reports has every status key, with 0 where empty. Boards are ordered by status position, then task position.
- An unknown status in a request gives 400.
- `remaining` is the number of open tasks at the end of that day, in UTC. A task counts from the day it was created until the day it was finished. Reopened tasks count as open the whole time, and deleted tasks are left out.
