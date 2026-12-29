# Stress test results

## In one minute

- ⚠️ **The 1,000-user test has not been run yet.** Nothing here shows how the app behaves at that load.
- The short smoke test passed, so the scripts work.
- The full test needs a quiet computer and the finished backend.

## Smoke test: 20 users for 10 seconds

Run on 29 December 2026 against an unfinished backend, on a busy computer.

| Check | Pass mark | Result |
|---|---|---|
| Errors | Under 1% | 0 of 231 |
| Task-list reads, 95% within | 500 ms | About 52 ms |
| Wrong or old data | None | None |
| Postgres connections | At most 25 | 20 |
| Tasks per user afterwards | 8 each | Correct for all 1,000 users |

Refreshing tokens was left out, because that route did not exist yet.

## What the full test does

| Scenario | Load |
|---|---|
| `stress` | Up to 1,000 users in 40 seconds, then held for 2 minutes |
| `login-burst` | 500 password checks at once, while 50 users keep working |
| `session-cost` | Times the user and session lookup on each request |

- Each user has their own account and 8 tasks, and pauses 1 to 2 seconds between rounds.
- Every round reads the task list. Some rounds also read a board, messages or a report, move a task, or refresh the token.
- Every move is followed by a read that must show the new status.
- `login-burst` counts clean 429 and 503 answers separately from errors.
- `session-cost` has no useful result yet, because the tested build had no session lookup.

## Next steps

Close other heavy programs, build the final backend, then run these one at a time:

```bash
python3 load-tests/run.py smoke
python3 load-tests/run.py stress
python3 load-tests/run.py login-burst
python3 load-tests/run.py session-cost
```

Results from one laptop are a guide. They do not prove production capacity.
