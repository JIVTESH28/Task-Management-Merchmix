# Lead work log

## 2026-12-29
- Read the assessment and wrote the plan, checklist and API contract.
- Set up folders, `.env.example` and Docker Compose for Postgres, Redis and the API.
- Port 5173 is used by another app on this machine, so the UI uses 5174. Postgres uses 5433 and Redis uses 6380.
- Made the clickable UI mockup in `docs/design/ui-mockup.html`. Waiting for design approval.
- Reworked the mockup after review: fuller login page, more padding, custom dropdowns, pop-ups at the bottom right.
- Took the 2FA screen out of the mockup. The API work for 2FA is unchanged until a final decision.
- Replaced the checklist with `docs/TASK_PLAN.md`.
- Scope grew: kanban, dates, subtasks, links, teams, boards, invites and progress charts, modelled on Plane. No Plane code is used (AGPL-3.0).
- Wrote the shared database migration and tested it in a throwaway database. Wrote `docs/FLOWS.md`.
- Set up the React base. It builds.
- `pnpm` could not write to its global folder (owned by root), so this project uses `frontend/.pnpm-store`.
- Five agents now work in parallel: backend core, backend teams and reports, testing, UI core, UI planning screens.
- Wrote `docs/ARCHITECTURE.md`: folder layout, layer rules, and error and retry rules. Sent it to all five agents.
- 2FA approved: always on, no off switch. Added the access, refresh and challenge token rules to the contract.
- Wrote `docs/UI_TEST.md`: happy path, every control, DevTools checks and a failure log.
- Teams, invites and reports are merged. 23 API tests passed before the sign-in change. They must run again after it.
- Open bug: reopening a done task can leave it with someone who is no longer in the team. Sent to the core backend agent.
- 11:23: UI is up on 5174 and calls the real API. Seed data checked: 2 users, safe to repeat, passwords hashed.
- Happy path passes in Chrome against the real API, with nothing mocked. Attack tests on the finished build: 174 of 178. The four failures are being fixed.
- UI agent checked subtasks, links, description editing and keyboard drag on the live app. All pass. Skeleton loaders are in.
- Security fixes confirmed: 178 of 178 attack tests and 12 of 12 outage tests pass. The test runner now resets the shared address counter between cases, and tests that limit separately.
- Core backend agent finished: 136 Rust tests pass, custom statuses are live. Testing a fresh clone from GitHub, in Docker and locally.
- Fresh clone of ef9f608 from GitHub: Docker builds and starts, and the assessment flow passes.
- Core UI agent finished: 151 unit tests and 43 browser tests pass, lint is clean.
- 1,000-user stress test passes. A fresh clone in Docker passes the assessment flow and 5 browser tests.
- Failed connections in the login burst were traced to Docker's bridge on the Mac.
