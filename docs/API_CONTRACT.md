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
| 404 | `not_found` | Unknown record, or a dev route outside development |
| 503 | `unavailable` | No database connection within the timeout |
| 500 | `internal` | Anything else. Details go to the log only |

## Types

- `role`: `admin` or `staff`
- `status`: `todo`, `in_progress`, `done`
- `priority`: `low`, `medium`, `high`
- `Task`: `{ id, title, description, status, priority, assigned_to, created_at, updated_at }`. `assigned_to` is an email or null.
- `User`: `{ id, full_name, email, role }`

## Routes

| Route | Access | Request | Success |
|---|---|---|---|
| `GET /health` | public | | 200 `{status, database, redis}` |
| `POST /seed/users` | dev only | | 200 `{users: [User, User]}`. Safe to repeat |
| `POST /auth/login` | public | `{email, password}` | 200 `{login_challenge_id, expires_in_seconds, message}`. Never a JWT |
| `GET /dev/email-logs/latest?email=` | dev only | `email` is optional | 200 `{to, subject, code, login_challenge_id, created_at}` |
| `POST /auth/verify-2fa` | public | `{login_challenge_id, code}` | 200 `{access_token, token_type, expires_in_seconds, user}` |
| `GET /auth/me` | signed in | | 200 `User` |
| `GET /users` | admin | | 200 `{users: [User]}` |
| `POST /tasks` | admin | `{title, description?, priority?, status?}` | 201 `Task` |
| `GET /tasks?limit=&offset=` | admin | limit 1 to 100, default 50 | 200 `{tasks: [Task], total}` |
| `POST /tasks/assign` | admin | `{task_ids: [uuid], assignee_email}` | 200 `{tasks: [Task], assigned_count}` |
| `PATCH /tasks/{id}` | admin: any field. staff: `status` on own tasks | `{title?, description?, status?, priority?}` | 200 `Task` |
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
