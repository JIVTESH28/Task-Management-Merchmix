# How AI was used

## In one minute

- **Tool:** Claude Code (Claude Opus 5.6), with several agents working in parallel.
- **AI wrote** the code, tests, database migrations, design mockup and documents.
- **The candidate** set the requirements, chose the stack, reviewed the design and made the decisions below.

## Decisions made by the candidate

- React, Rust, Postgres and Redis, run through Docker.
- A plain black and white design, with the menu on the left and pop-ups at the bottom right.
- A fuller login page after reviewing the first mockup.
- Two-factor sign-in always on, with access and refresh tokens.
- Separate folders for handlers, workflows and helpers.
- Planning features modelled on Plane. No Plane code was copied.

## What the candidate did by hand

- Managed the UI workflows.
- Reviewed the architecture.

## How the work was split

| Agent | Work |
|---|---|
| Lead | Plan, contract, database design, checks |
| Backend (2) | API, sign-in, tasks, boards, teams, invites, reports |
| UI (2) | Screens, board, charts |
| Tester | Attack, failure and stress tests |

The logs are in `docs/worklog/`.
