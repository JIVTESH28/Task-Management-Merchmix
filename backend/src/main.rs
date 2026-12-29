//! Server entry point.

use std::{io::IsTerminal, time::Duration};

use anyhow::{Context, Result, bail};
use sqlx::{PgPool, postgres::PgPoolOptions};
use taskapp::{
    config::Config,
    router,
    server::{self, Limits},
    state::AppState,
    workflows::cleanup,
};
use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
    time::{Instant, sleep, timeout},
};
use tokio_util::sync::CancellationToken;
use tracing_subscriber::EnvFilter;

const STARTUP_LIMIT: Duration = Duration::from_secs(30);
const FIRST_RETRY_WAIT: Duration = Duration::from_millis(500);
/// The three limits below add up to the longest shutdown, which stays under 8 seconds.
const REQUEST_FINISH_LIMIT: Duration = Duration::from_secs(4);
const WORK_FINISH_LIMIT: Duration = Duration::from_secs(2);
const CLOSE_LIMIT: Duration = Duration::from_secs(1);

/// Loads settings, applies migrations and serves until asked to stop.
#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    let config = Config::from_env()?;
    let address = (config.host, config.port);
    let limits = Limits {
        header_read: config.request_read_timeout,
        finish: REQUEST_FINISH_LIMIT,
    };
    let db = connect(&config).await?;
    let state = AppState::new(config, db.clone())?;
    let running = state.running.clone();
    let stop = CancellationToken::new();
    running.spawn(cleanup::run(state.clone(), stop.clone()));
    let app = router::build(state)?;

    let listener = TcpListener::bind(address)
        .await
        .with_context(|| format!("cannot listen on {}:{}", address.0, address.1))?;
    tracing::info!("listening on http://{}", listener.local_addr()?);
    server::serve(listener, app, limits, shutdown_signal()?).await;
    stop.cancel();
    running.close();
    if timeout(WORK_FINISH_LIMIT, running.wait()).await.is_err() {
        tracing::warn!("stopped with unfinished work");
    }
    if timeout(CLOSE_LIMIT, db.close()).await.is_err() {
        tracing::warn!("stopped with open database connections");
    }
    tracing::info!("stopped");
    Ok(())
}

/// Opens the shared connection pool and applies pending migrations.
async fn connect(config: &Config) -> Result<PgPool> {
    let options = PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .min_connections(config.db_min_connections)
        .acquire_timeout(config.db_acquire_timeout);
    let started = Instant::now();
    let mut wait = FIRST_RETRY_WAIT;
    let db = loop {
        match options.clone().connect(&config.database_url).await {
            Ok(db) => break db,
            Err(error) if !may_become_ready(&error) => {
                return Err(error).context("cannot connect to Postgres");
            }
            Err(error) if started.elapsed() + wait > STARTUP_LIMIT => {
                bail!("Postgres was not ready within {STARTUP_LIMIT:?}: {error}");
            }
            Err(error) => tracing::warn!(%error, "Postgres is not ready, trying again"),
        }
        sleep(wait).await;
        wait *= 2;
    };
    sqlx::migrate!()
        .run(&db)
        .await
        .context("cannot apply migrations")?;
    Ok(db)
}

/// Reports whether a connection error can pass by itself, such as a server still starting.
fn may_become_ready(error: &sqlx::Error) -> bool {
    match error {
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut => true,
        // cannot_connect_now and too_many_connections.
        sqlx::Error::Database(source) => {
            matches!(source.code().as_deref(), Some("57P03" | "53300"))
        }
        _ => false,
    }
}

/// Returns a future that resolves on Ctrl+C or SIGTERM.
fn shutdown_signal() -> Result<impl Future<Output = ()>> {
    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    Ok(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
        tracing::info!("shutting down");
    })
}
