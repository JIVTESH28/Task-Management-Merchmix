# UI test: every screen and button

## In one minute

- Every button is clicked in real Chrome, against the real API and database.
- **No mock tasks, notifications or numbers exist in the app.** A test checks the finished build for this.
- Each failure is logged below, fixed, and given a test. Then the whole list runs again.
- Status: ⏳ not run, ✅ passed, ❌ failed. Nothing is ticked until it has been seen to work.

## Happy path, start to finish

| Step | Expected | Result |
|---|---|---|
| 1. Admin enters email and password | Code screen opens, no token returned | ✅ |
| 2. Admin enters the code from the email log | All tasks opens | ✅ |
| 3. Admin creates 5 tasks | 5 rows, same as the database | ✅ |
| 4. Admin assigns 3 to James Bond | 3 rows show his name | ✅ |
| 5. Admin signs out | Back to sign in, old token refused | ✅ |
| 6. James Bond signs in with his own code | My tasks opens with exactly 3 tasks | ✅ |
| 7. He opens the bell | 3 real notifications, count clears once read | ✅ |
| 8. He tries to create a task | API gives 403, clear pop-up | ✅ |
| 9. He presses Refresh | Label changes from database to cache | ✅ |
| 10. He drags a card to In progress | Place is kept after a reload | ⏳ |
| 11. Admin opens Progress | Numbers match the database | ⏳ |
| 12. Admin invites a new person | They join, sign in with 2FA, and see no one else's tasks | ⏳ |

## Every control

| Screen | Controls to test | Result |
|---|---|---|
| Sign in | Email, password, Show or Hide, Sign in, test accounts | ⏳ |
| Code | Typing, paste, countdown, Verify, Back, Show development code | ⏳ |
| Page frame | Every menu link, bell, mark read, Sign out | ⏳ |
| All tasks | New task, select one, select all, person dropdown, Assign, pages, open a task | ⏳ |
| New task | Every field, Cancel, Escape, Create, double click | ⏳ |
| My tasks | Refresh, status dropdown, New task, open a task | ⏳ |
| Board | Board picker, New board, Kanban or Table, both filters, drag by mouse, keyboard and touch, status dropdown | ⏳ |
| Task details | Every field, add subtask, add and remove a link, delete, cancel delete, close, direct link | ⏳ |
| Progress | Team and board filters, tooltips, table view | ⏳ |
| Teams | Create, open, add people, remove person, invite, copy link, cancel invite | ⏳ |
| Accept invite | Good, used and wrong links, password rules, submit | ⏳ |
| Pop-ups | Close, closes by itself, Try again | ⏳ |

## Chrome DevTools checks

| Tool | Pass mark | Result |
|---|---|---|
| Console | No errors or warnings during the happy path | ✅ |
| Network | No unexpected failures, no repeated requests, no request after sign out | ⏳ |
| Application | No token in local or session storage. Refresh cookie is HttpOnly | ✅ |
| Memory | Listeners and page elements level off after 30 screen changes | ⏳ |
| Performance | Main screen usable within 2.5 seconds, no layout jumps | ⏳ |
| Accessibility | No serious problems, all controls work by keyboard | ⏳ |
| Device sizes | 1200, 700 and 375 pixels, no sideways scroll | ⏳ |

## Failures found

| # | Screen | What failed | Fix | Test added | Retested |
|---|---|---|---|---|---|
