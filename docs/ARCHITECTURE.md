# Project structure and rules

## In one minute

- Each folder has one job. A request passes through them in one direction.
- **Handlers** speak HTTP. **Workflows** hold the business steps. **Helpers** do one small job. **Repositories** run SQL.
- An automated test fails if a layer is skipped.

## How a request flows

```mermaid
flowchart LR
  A[Request] --> B[Middleware: limits, CORS, logs]
  B --> C[Extractors: who is calling, valid JSON]
  C --> D[Handler]
  D --> E[Workflow]
  E --> F[Repository] --> G[(Postgres)]
  E --> H[Helper]
  E --> I[Infra] --> J[(Redis)]
```

## Backend folders

```
backend/
  migrations/        Database changes, in order. Never edited once applied
  src/
    main.rs          Starts and stops the server
    lib.rs           Lists the modules
    config.rs        Reads and checks the environment
    state.rs         Shared pools and settings
    error.rs         One error type, one JSON error shape
    router.rs        Every route and middleware in one place
    openapi.rs       Swagger description
    handlers/        One file per feature. HTTP in, HTTP out
    extractors/      Signed-in user, client address, JSON body
    workflows/       One file per business process: login, assign, move, invite
    repositories/    One file per table group. The only place with SQL
    infra/           Redis client, task cache, login limiter, mailbox
    helpers/         Small reusable tools: password, token, one-time code, validation
    models/          Request, response and database types
  tests/             Tests through the real API, plus the structure test
```

## Who may call whom

| Layer | May use | Must not |
|---|---|---|
| handlers | workflows, extractors, models | Run SQL, call repositories, infra or Redis |
| extractors | workflows (to check the session), helpers, models | Run SQL, call repositories or Redis |
| workflows | repositories, helpers, infra, models | Know about HTTP or Axum |
| repositories | models | Call workflows, helpers or Redis |
| infra | helpers, models | Run SQL or call workflows |
| helpers | models | Touch the database, Redis or HTTP |

`error.rs`, `config.rs` and `state.rs` may be used where needed.

## Frontend folders

```
frontend/
  src/
    api/             The only place that calls the server
    app/             Router, session, menu and page frame
    components/ui/   Shared buttons, dropdowns, dialogs, pop-ups
    features/        One folder per feature: screens, hooks and logic
    styles/          Colours and spacing
  e2e/               Browser tests
```

- A feature does not import from inside another feature. Shared code moves to `components/` or `api/`.

## What happens when something fails

| Case | What we do |
|---|---|
| Reading data fails (network, 502, 503, 504) | Retry up to 2 times, waiting longer each time with some randomness |
| Too many requests (429) | Show the wait time from `Retry-After`. Never retry by itself |
| Other 4xx errors | Never retry. Show the message |
| Saving fails | Never retry by itself, as it could save twice. Undo the change on screen and offer "Try again" |
| No answer in 15 seconds | Cancel the request and show an error |
| Redis is down | Read from Postgres and reconnect in the background |
| Postgres is not ready at startup | Retry for a limited time, then stop with a clear message |
| Database deadlock | Retry the whole transaction up to 2 times |
| A screen crashes | Show an error page with a reload button, and keep the menu working |

## Nothing is left running

- Every listener, timer, observer and pending request is cleaned up when its screen closes.
- Signing out stops polling and clears cached data.
- The server finishes current requests before it stops.
