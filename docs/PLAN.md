# Task app: plan for review

## In one minute

- We are building a task app with **React, Rust (Axum), Postgres and Redis**.
- Admin creates 5 tasks and assigns 3 to James Bond. He sees only those 3 and gets a 403 if he tries to create one.
- The brief requires a 6-digit email code at login. It is always on, and only a correct code gives a token.
- The backend starts now. **React screens wait for your OK on the design.**
- We stress test with 1,000 users at once before calling it done.

## Two ways to run it

| | Solution A: all in Docker | Solution B: local development |
|---|---|---|
| Database and Redis | Docker | Docker |
| Rust API and UI | Docker | `cargo run` and `pnpm dev` |
| Best for | Reviewers, one command | Daily coding, fast reloads |

## Five screens cover the whole workflow

1. **Sign in:** what the app does, email and password, and test accounts in development.
2. **Verify code:** 6 digits, with a 5-minute timer.
3. **All tasks (Admin):** task list, "New task" button, select rows and assign.
4. **My tasks (staff):** assigned tasks and a cache hit or miss label.
5. **Blocked message:** a clear notice when James Bond tries to create a task.

The menu is on the left. The notification bell is at the top right. Pop-ups appear at the bottom right. Colours are black, white and grey, with soft shadows.

## Pooling lets 1,000 users share about 25 connections

- Opening 1,000 Postgres connections would slow it down. Requests borrow one briefly and give it back.
- If none is free within 5 seconds, the API returns a clean 503 instead of hanging.
- Password hashing is heavy on purpose. It runs on separate threads with a limit, so it cannot freeze other requests.
- Redis holds each user's task list for 60 seconds. Assigning or editing a task clears it at once.
- If Redis is down, task lists come straight from Postgres.

## Security choices

- Passwords use Argon2.
- Login codes are stored only as a keyed hash. They expire in 5 minutes, work once, and allow 5 tries.
- The readable code goes to the console and, for 5 minutes, to Redis. This happens in development only.
- Roles are checked in the API, not just hidden in the UI.

## Who does what

| Agent | Job | Status |
|---|---|---|
| Lead | Setup, plan, API contract, UI design, final checks | Setup done |
| Backend | Rust API, database, tests, Dockerfile | Starts now |
| UI | React app | Waits for design approval |
| Lead | Stress test and final documents | After the UI |

Each agent logs its work in `docs/worklog/`. These logs feed the final document.

## The stress test has a pass mark

- 1,000 users at once, each with their own account, ramped up and then held for 2 minutes.
- Pass: under 1% errors, and 95% of task-list requests finish within 500 ms.
- A separate test sends a burst of logins, because hashing is the slowest part.
- Results from one laptop are a guide. They do not prove production capacity.

## Added beyond the brief

- Notifications, because you asked for the bell.
- Editing tasks. Staff can change only the status of their own tasks.

## Next steps

1. You review the design and send changes.
2. The backend agent finishes the API and tests.
3. The UI agent builds the approved screens.
4. We run the stress test, then finish the README and screenshots.
