# Lead work log

## 2026-12-29
- Read the assessment and wrote the plan, checklist and API contract.
- Set up folders, `.env.example` and Docker Compose for Postgres, Redis and the API.
- Port 5173 is used by another app on this machine, so the UI uses 5174. Postgres uses 5433 and Redis uses 6380.
- Made the clickable UI mockup in `docs/design/ui-mockup.html`. Waiting for design approval.
- Reworked the mockup after review: fuller login page, more padding, custom dropdowns, pop-ups at the bottom right.
- Took the 2FA screen out of the mockup. The API work for 2FA is unchanged until a final decision.
- Replaced the checklist with `docs/TASK_PLAN.md`.
