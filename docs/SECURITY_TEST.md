# Security test results

## In one minute

- Tested on 29 December 2026 against a local copy of an **unfinished** backend. It must be run again on the final one.
- SQL injection, script injection, forged tokens and access to other people's tasks were all **blocked**.
- **7 problems are open.** The two worst: admin rights survive removal or demotion, and old settings can still skip the login code.
- Refresh tokens and sessions did not exist yet, so 28 security checks were **not run**.

## Results

| Check | Passed | Failed | Not run |
|---|---|---|---|
| API contract (63) | 60 | 0 | 3 |
| Attacks (178) | 144 | 6 | 28 |
| Outages and shutdown (12) | 9 | 3 | 0 |

One attack check first failed because the test was wrong. It was corrected and rerun alone, and it passed. The other counts come from one full run.

## Open problems

The 9 failed checks come from 7 problems.

| Level | Problem | What we saw |
|---|---|---|
| High | A removed or demoted admin keeps admin rights | The old token still lists users and creates tasks |
| High | `TWO_FACTOR_ENABLED=false` skips the login code in development | Login returned an access token. The new contract forbids this |
| Medium | Login tries are not limited while Redis is down | 15 of 15 wrong passwords were checked |
| Medium | One address can try many accounts | 60 failed logins on 60 emails, no 429 |
| Medium | Half-sent requests are held open | All 200 connections were still open after 95 seconds. They also blocked shutdown for over 40 seconds |
| Medium | Old task data after a Redis outage | An edit made during the outage was missing from the list afterwards |
| Low | Invites accept control characters in emails | An address with a terminal escape code was saved |

The first row covers two failed checks. The half-sent requests also cover two.

## What held up

| Attack | Result |
|---|---|
| 9 SQL strings in 28 inputs | No effect, no 500 errors |
| Script tags in stored text | Returned unchanged, as JSON |
| Passwords over 128 characters | Refused in under 1 ms. Normal hashing takes about 25 ms |
| 200 logins at once | 95% of task-list reads stayed under 25 ms |
| Failed login limit | The 11th try gives 429. Fake address headers do not help |
| Staff on 14 admin routes | 403 every time |
| Other people's tasks, boards, teams and reports | Look the same as an unknown ID |
| Forged, expired or unsigned tokens | 401 every time |
| Login code guessed, reused, expired or swapped | Refused, also in parallel |
| Invite reused or accepted in parallel | One account only |
| Postgres cut or silent | Clean 503 in time, and recovery without a restart |
| 500 clients that vanish | No connection or file left open |

## Not run

- All refresh token, cookie, sign-out and cross-site refresh checks.
- Issuer, audience, token type and session checks on the access token.
- Cancelled challenges, and the limit of 10 wrong codes in 15 minutes.

## Next steps

1. Fix the open problems.
2. Build the final backend and rerun all three checks:

```bash
cd backend && cargo build --release && cd ..
python3 security-tests/api_check.py
python3 security-tests/security_check.py
python3 security-tests/failure_check.py
```

The checks start their own servers and use only the database `taskapp_test` and Redis database 5. Set `TASKAPP_BIN` to test another build.
