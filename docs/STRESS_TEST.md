# Stress test results

## In one minute

- ✅ **1,000 users at once for 2 minutes: no failed requests.** 95% of task-list reads took 13 ms or less.
- ✅ 500 people signing in at the same moment did not slow the app for others.
- ⚠️ In 2 of 4 login runs on the Mac, some sign-ins could not connect: 24 and 36 of 500. **The cause is the test setup, not the app.**
- Everything ran on one laptop on 29 December 2026. It is a guide, not proof of production capacity.

## 1,000 users

The load climbs to 1,000 users in 40 seconds, then holds for 2 minutes.

| Check | Pass mark | Result |
|---|---|---|
| Failed requests | Under 1% | 0 of 154,577 |
| Task-list reads, 95% within | 500 ms | 13 ms |
| Wrong or old data | None | None |
| Database connections | At most 25 | 25 |
| Tasks per user afterwards | 8 each | Correct for all 1,000 |
| Errors in the server log | None | None |

About 88% of task-list reads came from the cache.

## 500 sign-ins at once

Another 50 users keep working during the burst.

| Run | Sign-ins that worked | Task-list reads, 95% within |
|---|---|---|
| Linux in Docker | 500 of 500 | 7 ms |
| Mac, run 1 | 476 of 500 | 80 ms |
| Mac, run 2 | 500 of 500 | 80 ms |
| Mac, run 3 | 500 of 500 | 57 ms |
| Mac, run 4 | 464 of 500 | 43 ms |

Each sign-in took about 1 second, because password hashing is slow on purpose.

**Why some could not connect:** on the Mac, the test runs inside Docker and reaches the app through Docker's network bridge. We tested both paths with bursts of 500 connections:

| Path | Connections that worked |
|---|---|
| Straight to the app | 5,000 of 5,000 |
| Through Docker's bridge to the Mac | 4,508 of 4,991 |

The Linux run does not use that bridge, and all of its sign-ins worked. It was run once.

## Cost of checking the session

Every request looks up the user and session. This adds about 0.6 ms, or 2 ms with 50 requests at once.

## What each user does

- Each has their own account and 8 tasks, and pauses 1 to 2 seconds between rounds.
- Every round reads the task list. Some also read a board, messages or a report, move a task, or refresh the token.
- Every move is followed by a read that must show the new status.

The calendar, time tracking and performance pages are not part of the load.

## Next steps

Close other heavy programs, then run these one at a time:

```bash
(cd backend && cargo build --release)
python3 load-tests/run.py stress
python3 load-tests/run.py login-burst
python3 load-tests/run.py session-cost
```
