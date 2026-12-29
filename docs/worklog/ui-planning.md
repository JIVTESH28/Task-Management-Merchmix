# UI worklog: Progress, Teams and Accept invite

## In one minute

- The three pages are built and use only data from the API. They hold no sample data.
- ✅ Error handling was tested in Chrome with forced failures.
- ⏳ **Nothing here has been tested against the real API yet.** The list is below.

## What was built

| Page | What it does |
|---|---|
| Progress | Team and board filters, four key numbers, status and priority bars, 30-day lines, progress per person. Every chart has a tooltip and a table |
| Teams | List and create teams, add and remove people, invite a person, cancel an invite |
| Accept invite | Shows who the link is for, takes a password, then opens sign in |

## Problems found and fixed

| Problem | Fix |
|---|---|
| Escape closed the invite window while the one-time link was on its way, so the link was lost | The window stays until the link arrives |
| Two fast clicks could save twice | All saves use the shared `useSubmit` guard |
| A lost answer, then "link is used", looked like a dead link | The page says the account may exist and offers Sign in |
| An answer with missing parts could crash a page | It becomes a clear error with "Try again" |
| The tooltip drew the dashed "Created" line as solid | The key now matches the line |
| On phones, email addresses broke in the middle of a word | The role moved under the name |

## Nothing is left running

- The chart size observers and filter requests are tested: all stop when the page closes, in StrictMode.
- The Copy button uses no timer.
- Dialogs and dropdowns use the shared components, so their clean-up tests belong to the core UI.

## Not run yet

- All success cases on the real API, including chart numbers against the database.
- The full invite path: create, copy, accept, sign in with 2FA, see only your own tasks.
- eslint, as its settings file does not exist yet.
- The pages inside the real menu and page frame. A temporary test page was used, as the router was not ready.

## Good to know

- Unit tests need Node 22.22 or 24.15 and later, because of jsdom 31. They fail to start on Node 23.5 but run on 23.11.

## Calendar, roadmap, time, history and performance

- New pages: Calendar, Roadmap and Performance. The task panel has a time tracker and a history. A running timer shows on every page.
- Progress has donuts beside its bar charts. Performance has a burndown for a team or a person.
- Status names and order always come from the API. The donut joins the smallest beyond six as "Other". The bars and the table show all.
- All these queries sit under the `tasks` key, so any saved task change refreshes them.
- The calendar route leaves out open tasks without dates. The roadmap loads them per board when "Tasks without dates" is opened.
- `e2e/planning.spec.ts` forces failures. Success against the real API is checked separately.
