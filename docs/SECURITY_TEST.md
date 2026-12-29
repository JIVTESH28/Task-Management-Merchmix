# Security test results

## In one minute

- Tested on 29 December 2026 on the build with every feature.
- **No known problem is open.** All 178 attacks and all 12 outage checks pass.
- An early run found 7 problems. All 7 are fixed, and each has a check that now passes.

## Results

| Check | Passed | Failed |
|---|---|---|
| API contract | 63 of 63 | 0 |
| Attacks | 178 of 178 | 0 |
| Outages and shutdown | 12 of 12 | 0 |

Three checks failed on the first try, when all the scripts ran at once and got in each other's way. They passed when run apart: one attack check alone, and the outage script as a whole.

## Problems found and fixed

| Level | Problem | Now |
|---|---|---|
| High | A removed or demoted admin kept admin rights | Rights end at once |
| High | An old setting could skip the login code | The setting is gone. A code is always needed |
| Medium | Login tries were not limited while Redis was down | Still limited |
| Medium | One address could try many accounts | Stopped after 50 failures in 5 minutes |
| Medium | Half-sent requests were held open | Closed within 35 seconds |
| Medium | Old task data could show after a Redis outage | No old data |
| Low | Invites accepted control characters in emails | Refused |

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

## Known limits

- People behind one shared address share the limit of 50 failed logins.
- If clearing the cache fails, only the server that tried remembers to retry. This matters with several servers.
- There is no email provider. Outside development, one must be added to send the codes.

## Next steps

Rerun the checks one at a time after any change to sign-in or roles:

```bash
cd backend && cargo build --release && cd ..
python3 security-tests/api_check.py
python3 security-tests/security_check.py
python3 security-tests/failure_check.py
```

The checks start their own servers and use only the database `taskapp_test` and Redis database 5. Set `TASKAPP_BIN` to test another build.
