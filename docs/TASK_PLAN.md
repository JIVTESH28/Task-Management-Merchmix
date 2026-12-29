# Task plan: every requirement and its test

## In one minute

- This lists each requirement, how we test it, and where it stands.
- ✅ means it was run and seen to work. Finished code alone does not count.
- The mockup is ready for review. The backend is being built.
- ⚠️ **2FA screens are on hold. The assessment requires 2FA, so this needs a final decision.**

Status: ✅ checked, 🔨 being built, ⏳ not started, ⏸️ on hold

## 1. Setup and design

| Task | How we check it | Status |
|---|---|---|
| Folders, `.env.example`, API contract | Reviewed against the brief | ✅ |
| Postgres and Redis in Docker | Both containers report healthy | ✅ |
| Clickable mockup at desktop, tablet and phone widths | Automated click-through and screenshots | ✅ |
| Design approved | Your review | ⏳ |

## 2. Accounts and login

| Requirement | Test | Status |
|---|---|---|
| Create Admin and James Bond | Seed twice, still exactly 2 users | 🔨 |
| Passwords hashed with Argon2 | No plain password in the database | 🔨 |
| Wrong email or password | Both give the same 401 message | 🔨 |
| Protected routes need a JWT | Missing, broken and expired tokens give 401 | 🔨 |
| Login page | Both users can sign in, errors are clear | ⏳ |

## 3. Two-factor login (screens on hold)

| Requirement in the brief | Test | API | Screen |
|---|---|---|---|
| Login returns a challenge, not a JWT | No token in the login response | 🔨 | ⏸️ |
| Correct code returns a JWT | Full login flow | 🔨 | ⏸️ |
| Wrong code rejected | 401 | 🔨 | ⏸️ |
| Expired code rejected | 401 after 5 minutes | 🔨 | ⏸️ |
| Used code rejected | Second use gives 401, even in parallel | 🔨 | ⏸️ |
| Code not stored in plain text | Inspect the database rows | 🔨 | Not needed |

## 4. Tasks and roles

| Requirement | Test | Status |
|---|---|---|
| Admin creates 5 tasks | 5 rows in the database | 🔨 |
| Admin assigns 3 to James Bond | Exactly 3 rows assigned | 🔨 |
| James Bond cannot create a task | 403 from the API | 🔨 |
| James Bond sees only his tasks | Exactly 3 returned | 🔨 |
| Staff change only their own task status | Someone else's task gives 404 | 🔨 |

## 5. Cache and notifications

| Requirement | Test | Status |
|---|---|---|
| First read is from the database | `cache.hit` is false | 🔨 |
| Second read is from cache | `cache.hit` is true | 🔨 |
| Assign or update clears the cache | Next read is false, with new data | 🔨 |
| Reassigning clears both users | Both lists are correct | 🔨 |
| Redis is down | Tasks still load from Postgres | 🔨 |
| Notification on assignment | Unread count goes up | 🔨 |

## 6. React app

| Requirement | Test | Status |
|---|---|---|
| Admin: create and assign | Browser test against the real API | ⏳ |
| Staff: my tasks | Shows the 3 tasks from the API | ⏳ |
| Loading, empty, error and success states | Browser test for each | ⏳ |
| Clear message on 403 | Pop-up at the bottom right | ⏳ |
| Dropdowns | Mouse and keyboard, never cut off | ⏳ |
| API code kept apart from components | Code review | ⏳ |

## 7. Load and release checks

| Check | Pass mark | Status |
|---|---|---|
| 1,000 users at once for 2 minutes | Under 1% errors, 95% of task-list reads under 500 ms | ⏳ |
| Login burst | Other requests keep working | ⏳ |
| Rust formatting, clippy and tests | All pass | 🔨 |
| Everything runs in Docker | One command from a clean copy | ⏳ |

## 8. Submission

| Item | Status |
|---|---|
| README with setup, migrate, run, seed, validate and test steps | ⏳ |
| Real `view-my-tasks` response in the README | ⏳ |
| AI_USAGE.md | ⏳ |
| 2 to 3 screenshots of the real app | ⏳ |
| Code on GitHub | 🔨 |

## Next steps

1. Decide on 2FA and approve the design.
2. Finish and check the backend.
3. Build the React screens.
4. Run the stress test and write the final documents.
