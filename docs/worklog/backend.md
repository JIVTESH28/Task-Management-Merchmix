# Backend worklog

## In one minute

- The backend is live on port 8080. Login codes are always on, with access and refresh tokens.
- Admins can add their own task statuses.
- All **136 automated tests** pass.
- The security script passes all 178 checks, but not in one run. See "Tests".

## What went live, in order

1. Phase 1 runs
2. New layout ready
3. 2FA and refresh live
4. Boards, board tasks, move, task fields, task details, delete and links live
5. Security fixes live
6. Statuses ready

## Decisions

| Topic | Choice |
|---|---|
| Login | The password gives a challenge ID, never a token. A new login cancels older challenges |
| Sessions | One current refresh token each. Reuse after 10 seconds ends the session |
| Every request | One database query checks the user, role and session |
| Login limits | 10 tries per email and address, and 50 failures per address, in 5 minutes |
| Redis down | Login limits move to memory. Task lists come from Postgres |
| Slow clients | Headers and bodies must each arrive within 10 seconds |
| Shutdown | The limits add up to 7 seconds |
| Reopened tasks | The assignee must still be in the board's team |
| Statuses | A task in a status of the category `done` is finished |

## Tests

| Set | Count | How |
|---|---|---|
| Unit | 31 | Single functions, such as tokens, codes, limits and status keys |
| API | 102 | Real requests. Each test has its own Postgres database |
| Structure | 3 | Each folder uses only the layers it may use |

Three more scripts in `security-tests/` attack a running copy:

| Script | Result | Build |
|---|---|---|
| API contract | 62 of 63. The last one waits for routes that are not merged yet | Statuses |
| Outages and shutdown | 12 of 12 | Statuses |
| Attacks | 178 of 178, over two rounds | Security fixes, before statuses |

The attack script sends everything from one address, so the limit of 50 failures blocks it partway.
In the full run 143 checks passed and 35 were blocked. Those 35 passed when run separately.

The statuses migration was first tried on a copy with 200 tasks. No row changed.

```bash
cd backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Next steps

- Merge time tracking, history, calendar and burndown.
- Rerun the attack script on the merged build.
- Rebuild the Docker image and run it.

Time and calendar live
Performance live
