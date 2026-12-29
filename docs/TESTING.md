# Tests: how many, what they cover, and how

## In one minute

- There are **622 checks** in 9 groups, from single functions to a full run in a real browser.
- The assessment's whole flow passes in Chrome against the real API and database. **Nothing in it is mocked.**
- All 178 attack tests and all 12 outage tests pass, after 7 problems were found and fixed.
- 1,000 users at once for 2 minutes gave no failed requests.
- ⚠️ Not done: a click through every single button, and memory, speed and accessibility checks.

Counts taken on 2026-12-29.

## The numbers

| Group | Checks | Latest result | How it works |
|---|---|---|---|
| Rust unit tests | 32 | ✅ 32 passed | Small functions alone |
| Rust API tests | 115 | ✅ 115 passed | Real requests, each test with its own Postgres database |
| Folder structure tests | 3 | ✅ 3 passed | Fail if a layer is skipped |
| API contract | 63 | ✅ 63 passed | A script calls every route on a running server |
| Attack tests | 178 | ✅ 178 passed | A script attacks a running server |
| Outage tests | 12 | ✅ 12 passed | Cuts Redis, Postgres and clients mid-request |
| React unit tests | 152 | ✅ 152 passed | Logic and small screens |
| Browser tests | 60 | ✅ 55 with staged answers, 5 on the real API | Real Chrome |
| Load, 1,000 users | 7 | ✅ 7 passed | See [STRESS_TEST.md](STRESS_TEST.md) |


## What the assessment asks for

| It must be shown that | Covered by | Result |
|---|---|---|
| Admin and James Bond can be created | API test, script, browser | ✅ |
| Login gives a challenge, not a JWT | API test, attack test, browser | ✅ |
| The correct code gives a JWT | API test, browser | ✅ |
| Wrong and reused codes are refused | API test, attack test | ✅ |
| Expired codes are refused | API test, attack test | ✅ |
| Admin creates 5 tasks | API test, browser, database count | ✅ |
| Admin assigns exactly 3 | API test, browser, database count | ✅ |
| James Bond cannot create a task | API test, attack test, browser | ✅ |
| James Bond sees exactly 3 tasks | API test, browser | ✅ |
| Cache is false, then true | API test, script, browser | ✅ |
| Assign and update clear the cache | API test, script | ✅ |
| The UI does login, 2FA and the task list | Browser | ✅ |
| The UI shows loading, empty and error states | Browser, with forced failures | ✅ |

## Rust API tests, by subject

| Subject | Tests | Examples |
|---|---|---|
| Sign-in and codes | 16 | Expired, reused and guessed codes, two correct codes at once |
| Sessions and refresh tokens | 18 | Token changes each time, reuse ends the session, sign out |
| Tasks, roles and cache | 11 | The full assessment flow, all-or-nothing assignment |
| Boards, dates, subtasks, links | 18 | Parallel moves keep one order, no hidden tasks shown |
| Teams | 7 | Staff see only their own teams |
| Invites | 10 | One use, expiry, four people accepting at once |
| Reports | 6 | Numbers match known data |
| Platform | 8 | Redis down, database busy, slow clients, error format |
| Custom statuses | 8 | In use cannot be deleted, limit of 12 |
| Time and history | 8 | One running timer, history of each change |
| Calendar, burndown, performance | 5 | Numbers match known data |

## Attack tests, by subject

| Subject | Tests | Result |
|---|---|---|
| SQL, script and log injection | 34 | ✅ |
| Huge passwords and login floods | 15 | ✅ |
| Role bypass and other people's data | 55 | ✅ |
| Forged and old access tokens | 32 | ✅ |
| Two-factor bypass and guessing | 14 | ✅ |
| Refresh token theft and reuse | 14 | ✅ |
| Invites | 8 | ✅ |
| Production settings, browser access and logs | 6 | ✅ |

**Problems these tests found, now fixed:**

1. Invite emails could contain control characters.
2. One address could try passwords on many accounts without a limit.
3. Half-sent requests stayed open and slowed shutdown.
4. Ten refreshes at the same moment left more than one working token.
5. There was no login limit while Redis was down.
6. Old task data could show after a Redis outage.
7. A removed or demoted admin kept their rights until the token expired.

## The browser flow, step by step

Sign in with 2FA as Admin → create 5 tasks → assign 3 → sign out → sign in with 2FA as James Bond → see 3 tasks → refresh from cache → blocked from creating → read 3 notifications → open Board and Progress → refused the Teams page → reload and stay signed in → sign out.

It also checks that the console has no errors and that no token is kept in browser storage.

Four more tests then cover dragging a card, tracking time, adding a status with a subtask and link, and joining by invite.

All five passed on a fresh clone from GitHub, running in Docker.

## Not covered yet

- Every button on every screen: see [UI_TEST.md](UI_TEST.md).
- Memory, speed and accessibility.
- Load on the calendar, time tracking and performance pages.

## Run them yourself

```sh
(cd backend && cargo test)
(cd frontend && pnpm test)
(cd backend && cargo build --release)
python3 security-tests/api_check.py
python3 security-tests/security_check.py
python3 security-tests/failure_check.py
python3 load-tests/run.py smoke
python3 load-tests/run.py stress
```

The browser flow needs a running UI and API with an empty database:

```sh
cd frontend
LIVE_UI_URL=http://localhost:5174 LIVE_API_URL=http://localhost:8080 \
  pnpm exec playwright test --config playwright.live.config.ts
```
