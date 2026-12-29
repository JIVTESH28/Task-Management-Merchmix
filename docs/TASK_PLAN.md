# Task plan: every requirement and its test

## In one minute

- This lists each requirement, how we test it, and where it stands.
- ✅ means it was run and seen to work. Finished code alone does not count.
- The mockup is ready for review. The backend is being built.
- **2FA is approved and always on.** The code screen and refresh tokens are being built.

Status: ✅ checked, 🔨 being built, ⏳ not started

## 1. Setup and design

| Task | How we check it | Status |
|---|---|---|
| Folders, `.env.example`, API contract | Reviewed against the brief | ✅ |
| Postgres and Redis in Docker | Both containers report healthy | ✅ |
| Clickable mockup at desktop, tablet and phone widths | Automated click-through and screenshots | ✅ |
| Design approved | You said to go ahead | ✅ |

## 2. Accounts and login

| Requirement | Test | Status |
|---|---|---|
| Create Admin and James Bond | Seed twice, still exactly 2 users | ✅ |
| Passwords hashed with Argon2 | No plain password in the database | ✅ |
| Wrong email or password | Both give the same 401 message | 🔨 |
| Protected routes need a JWT | Missing, broken and expired tokens give 401 | 🔨 |
| Login page | Both users can sign in, errors are clear | ✅ |

## 3. Two-factor login and tokens

| Requirement in the brief | Test | API | Screen |
|---|---|---|---|
| Login returns a challenge, not a JWT | No token in the login response | ✅ | 🔨 |
| Correct code returns a JWT | Full login flow | ✅ | ✅ |
| Wrong code rejected | 401 | ✅ | 🔨 |
| Expired code rejected | 401 after 5 minutes | 🔨 | 🔨 |
| Used code rejected | Second use gives 401, even in parallel | ✅ | 🔨 |
| Code not stored in plain text | Inspect the database rows | 🔨 | Not needed |
| New login cancels old challenges | Old challenge gives 401 | 🔨 | Not needed |
| Access token lasts 15 minutes and renews quietly | Work continues after expiry | 🔨 | 🔨 |
| Refresh token changes on every use | Old one reused ends the session | 🔨 | Not needed |
| Sign out | Access and refresh tokens both stop working | 🔨 | 🔨 |

## 4. Tasks and roles

| Requirement | Test | Status |
|---|---|---|
| Admin creates 5 tasks | 5 rows in the database | ✅ |
| Admin assigns 3 to James Bond | Exactly 3 rows assigned | ✅ |
| James Bond cannot create a task | 403 from the API | ✅ |
| James Bond sees only his tasks | Exactly 3 returned | ✅ |
| Staff change only their own task status | Someone else's task gives 404 | 🔨 |

## 5. Cache and notifications

| Requirement | Test | Status |
|---|---|---|
| First read is from the database | `cache.hit` is false | ✅ |
| Second read is from cache | `cache.hit` is true | ✅ |
| Assign or update clears the cache | Next read is false, with new data | ✅ |
| Reassigning clears both users | Both lists are correct | 🔨 |
| Redis is down | Tasks still load from Postgres | 🔨 |
| Notification on assignment | Unread count goes up | ✅ |

## 6. React app

| Requirement | Test | Status |
|---|---|---|
| Admin: create and assign | Browser test against the real API | ✅ |
| Staff: my tasks | Shows the 3 tasks from the API | ✅ |
| Loading, empty, error and success states | Browser test for each | ⏳ |
| Clear message on 403 | Pop-up at the bottom right | ✅ |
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
| Real `view-my-tasks` response in the README | ✅ |
| AI_USAGE.md | ⏳ |
| 2 to 3 screenshots of the real app | ✅ |
| Code on GitHub | 🔨 |

## 9. Planning features (added on request, modelled on Plane)

| Feature | Test | API | Screen |
|---|---|---|---|
| Kanban board with drag and drop | Drag by mouse and keyboard, order survives a reload | ✅ | ✅ |
| Table view | Same tasks as the board | 🔨 | 🔨 |
| Start date, due date, overdue flag | Due before start gives 400 | 🔨 | 🔨 |
| Subtasks | Progress count is right, one level only | ✅ | ✅ |
| Linked tasks | Blocks and blocked-by show on both tasks | ✅ | ✅ |
| Teams and boards | Staff see only their own teams | 🔨 | 🔨 |
| Onboarding by invite link | Works once, expires after 7 days | 🔨 | 🔨 |
| Progress charts | Numbers match the database | 🔨 | 🔨 |
| Role rules everywhere | James Bond never sees another person's task | 🔨 | 🔨 |

## 10. Structure and reliability

| Task | Test | Status |
|---|---|---|
| Handlers, workflows, helpers and SQL in separate folders | A test fails if a layer is skipped | 🔨 |
| No listeners, timers or requests left open in the UI | Open and close each part, count before and after | 🔨 |
| React hooks follow the rules | Lint with zero warnings | 🔨 |
| Clear errors, and safe retries for reads only | Network down, timeout, 401, 403, 404, 429, 503 | 🔨 |
| Redis or Postgres goes away and comes back | The app recovers without a restart | 🔨 |

## 11. Calendar, time and performance (added on request)

| Feature | Test | API | Screen |
|---|---|---|---|
| Calendar, with past months and finished work | Tasks land on the right days | 🔨 | 🔨 |
| Roadmap timeline | Bars match start and due dates | 🔨 | 🔨 |
| Time tracker: start, stop, add by hand | One running timer per person | 🔨 | 🔨 |
| Task history | Every change is listed with who and when | 🔨 | 🔨 |
| Performance by team and by person | Numbers match the database, staff see only their own | 🔨 | 🔨 |
| Accomplishments list | Finished tasks, on time or late | 🔨 | 🔨 |
| Admin adds statuses such as "In test" or "Retry" | New column on every board, charts include it | 🔨 | 🔨 |
| Pie and bar charts for status and priority | Shares add up to the total | 🔨 | 🔨 |
| Burndown chart by team and by person | Matches the database day by day | 🔨 | 🔨 |
| Skeleton loaders | Shown while loading, no jump when data arrives | Not needed | 🔨 |
| Demo data for screenshots | Separate database, never the live one | 🔨 | Not needed |

## Next steps

1. Build the 2FA screen and refresh tokens.
2. Backend and React agents work in parallel.
3. Join them up and test in a real browser.
4. Run the stress test and write the final documents.
