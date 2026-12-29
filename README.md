# Task Management App

A task app with a Rust API, React UI, Postgres and Redis. **Work in progress.**

- [Plan](docs/PLAN.md)
- [Task plan and tests](docs/TASK_PLAN.md)
- [API contract](docs/API_CONTRACT.md)
- [UI mockup](docs/design/ui-mockup.html)

## Start the database and Redis

```sh
cp .env.example .env
docker compose up -d --wait db redis
```

The API and UI steps will be added once they are ready.
