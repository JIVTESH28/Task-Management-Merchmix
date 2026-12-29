# UI work log

Live slice ready

## In one minute

- Sign-in, tasks, board, task details, notifications and custom statuses work against the real API.
- The final run passed: **151 unit tests and 43 browser tests**. Type and lint checks are clean.
- One real leak was found and fixed. It was in drag and drop.
- The Docker image and a few checks are still to do. They are listed below.

## Unit tests: 151 passed in 21 files

| Area | Tests | What they cover |
|---|---|---|
| API client | 11 | Errors, timeouts, one shared token renewal |
| Session and retries | 9 | Reload, expiry, sign-out in all tabs, which requests repeat |
| Clean-up after closing | 6 | Listeners and timers left by dropdown, dialog, pop-up, bell, code countdown and drag |
| Shared controls and pop-ups | 6 | Keyboard use, pop-ups that replace each other |
| Dates and due marks | 8 | Local day, overdue, finished tasks are never overdue |
| Card positions | 5 | Order after a move |
| Progress charts and burndown | 24 | Numbers, periods, chart clean-up |
| Teams and invites | 16 | Input checks and error texts |
| Calendar, history, roadmap | 66 | Dates, durations, layout, history sentences |

## Browser tests: 43 passed in 7 files

They use the production build in a real browser. The API's answers are staged, so that failures can be forced.

| File | Tests | What they cover |
|---|---|---|
| `board` | 8 | Mouse and keyboard drag, cancel, quick moves with one failure, filters, custom statuses, staff limits |
| `layout` | 6 | No sideways page scroll and no cut-off dropdowns at 1200, 700 and 375 pixels |
| `login` | 5 | Wrong password, wrong and expired code, ended session, no token in storage |
| `tasks` | 6 | Assign, refusal for staff, retry, failed save, blocker warning, unknown pages |
| `invites`, `reports`, `teams` | 18 | Outages, refusals, double clicks |

## Checked by script on the live app, nothing staged

- Sign-in with a code, new task, assign, mouse and keyboard drag, subtasks, links, description, delete, sign-out.
- Statuses: add, rename, move left and right, use, delete.
- The API's messages for a duplicate name and for a status in use are shown.
- Everything created for these checks was deleted.

## Leaks and hook problems

| Found | Fix |
|---|---|
| Leaving the board during a drag left listeners on the page | The drag is cancelled when the board closes. A test covers it |
| Pop-ups piled up and followed people to other pages | At most one message and one error. They go away on another page |
| A function was used before it was defined in the assign bar | Split into two functions |

## Good to know

- **Lint uses the Babel parser.** typescript-eslint 8.79 stops with an error on TypeScript 7, so its type-aware rules are not used.
- **Node 22.13+ or 24 is expected.** Node 23 gives a warning on install, and unit tests do not start on 23.5.
- Overdue marks use the person's local day. Reports use UTC, so they can differ around midnight.
- With a board filter on, a moved card is placed relative to the visible cards only.
- The link picker offers tasks from the same board only, because the API has no task search.
- A person can be changed on a task but not removed, because the API has no route for it.

## Not run

- Building the Docker image of the UI.
- Memory, speed and accessibility checks in DevTools, and the 30-screen heap check.
- The full click-through in `docs/UI_TEST.md`.
- Dragging by touch.
- A 13th status on the live app. It uses the same error display as a duplicate name.
- An automatic check that test accounts are missing from the production build. A manual search found none.

## Next steps

1. Build and start the Docker image.
2. Do the click-through and the DevTools checks.
3. Run the tests again once the calendar, history and roadmap screens are connected.
