# Task Management App

Admins create and assign tasks. Staff see only their own. Built with **Rust (Axum), React, Postgres and Redis**.

- Sign-in always needs a password and a 6-digit email code.
- Task lists are cached per user in Redis, and cleared when a task changes.
- Extras: kanban board, dates, subtasks, linked tasks, teams, invites and progress charts.

## Run it

You need Docker. For option B you also need Rust 1.92+, pnpm, and Node 22.13+ or 24+ (not 23).

Ports 5433, 6380 and 8080 must be free, plus 3000 (option A) or 5174 (option B).

```sh
cp .env.example .env
```

**Option A: everything in Docker**

```sh
docker compose up --build
```

Open http://localhost:3000.

**Option B: local development**

```sh
docker compose up -d --wait db redis
set -a; . ./.env; set +a
(cd backend && cargo run --bin taskapp)
```

In a second terminal:

```sh
cd frontend && pnpm install && pnpm dev
```

Open http://localhost:5174.

Database migrations run by themselves when the API starts.

## Add the two users

```sh
curl -X POST http://localhost:8080/seed/users
```

| User | Email | Password |
|---|---|---|
| Admin | `admin@example.com` | `Admin@12345` |
| James Bond | `jamesbond@example.com` | `Bond@12345` |

These are for local use only. The API refuses to start outside development with the sample secrets.

## Optional: demo data for testing

This fills a **separate** database with 5 people, 3 teams and 44 tasks, with history and logged time. It needs Rust. The normal database stays as it is.

```sh
docker compose up -d --wait db redis
docker compose exec db createdb -U taskapp taskapp_demo
set -a; . ./.env; set +a
export DEMO_DATABASE_URL="${DATABASE_URL%/*}/taskapp_demo"
(cd backend && cargo run --bin seed_demo)
```

Start the API on the demo data, with its own cache, instead of the normal one:

```sh
(cd backend && DATABASE_URL="$DEMO_DATABASE_URL" REDIS_URL="$REDIS_URL/1" cargo run --bin taskapp)
```

Sign in with the same two users as above.

## Check the main flow

1. Sign in as Admin. Login returns a `login_challenge_id`, never a token.
2. Get the code: `curl "http://localhost:8080/dev/email-logs/latest?email=admin@example.com"`
3. Enter the code. Create 5 tasks and assign 3 to James Bond.
4. Sign out, then sign in as James Bond the same way.
5. He sees exactly 3 tasks. "New task" shows a clear 403 message.
6. Press Refresh. The list now comes from the cache.

Swagger UI: http://localhost:8080/docs

### Final response

`GET /tasks/view-my-tasks` as James Bond, second call, from a real run:

```json
{
  "user": {
    "email": "jamesbond@example.com",
    "role": "staff"
  },
  "tasks": [
    {
      "id": "4f3845cc-d79a-4082-8abd-beb7a9105104",
      "title": "Return field equipment",
      "status": "todo",
      "priority": "low",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "96211c20-5a5b-4723-a16b-cd44925207f3",
      "title": "Book travel to Geneva",
      "status": "todo",
      "priority": "medium",
      "assigned_to": "jamesbond@example.com"
    },
    {
      "id": "95a6c2e3-0ce7-4c7c-9011-a420f65b781f",
      "title": "Review mission briefing",
      "status": "todo",
      "priority": "high",
      "assigned_to": "jamesbond@example.com"
    }
  ],
  "summary": {
    "total_assigned_tasks": 3
  },
  "cache": {
    "hit": true
  }
}
```

The first call returned the same tasks with `"hit": false`.

### Screenshots

| Admin assigns 3 of 5 tasks | James Bond sees 3 and is blocked from creating |
|---|---|
| ![Admin](docs/screenshots/2-admin-tasks.png) | ![James Bond](docs/screenshots/3-staff-blocked.png) |

### With demo data

| Board | Calendar |
|---|---|
| ![Board](docs/screenshots/6-demo-board.png) | ![Calendar](docs/screenshots/7-demo-calendar.png) |
| **Progress** | **Performance** |
| ![Progress](docs/screenshots/8-demo-progress.png) | ![Performance](docs/screenshots/9-demo-performance.png) |

## Tests

```sh
(cd backend && cargo test)
(cd frontend && pnpm test && pnpm e2e)
```

## More

- [Plan](docs/PLAN.md) and [task plan](docs/TASK_PLAN.md)
- [Structure and rules](docs/ARCHITECTURE.md)
- [Sign-in and work flows](docs/FLOWS.md)
- [Tests: counts and coverage](docs/TESTING.md)
- [API contract](docs/API_CONTRACT.md)
- [How AI was used](AI_USAGE.md)
