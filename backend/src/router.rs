//! Every route and middleware.

use std::time::Duration;

use anyhow::{Context, Result, anyhow, ensure};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{
        HeaderValue, Method, StatusCode,
        header::{AUTHORIZATION, CONTENT_TYPE, RETRY_AFTER},
    },
    middleware::map_response,
    response::{IntoResponse, Response},
};
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::CorsLayer,
    timeout::TimeoutLayer,
    trace::{DefaultMakeSpan, TraceLayer},
};
use tracing::Level;
use utoipa::OpenApi;
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    error::AppError,
    handlers::{
        auth, boards, calendar, dev, health, history, invites, links, notifications, performance,
        reports, statuses, tasks, teams, time_entries, users,
    },
    openapi::ApiDoc,
    state::AppState,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_BODY_BYTES: usize = 64 * 1024;

/// Builds the whole application. Development routes exist only in development.
pub fn build(state: AppState) -> Result<Router> {
    let cors = cors_layer(&state.config.cors_origins)?;
    let mut api = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health::health))
        .routes(routes!(auth::login))
        .routes(routes!(auth::verify_2fa))
        .routes(routes!(auth::refresh))
        .routes(routes!(auth::logout))
        .routes(routes!(auth::me))
        .routes(routes!(users::list))
        .routes(routes!(tasks::create, tasks::list))
        .routes(routes!(tasks::assign))
        .routes(routes!(tasks::detail, tasks::update, tasks::delete))
        .routes(routes!(tasks::move_to))
        .routes(routes!(tasks::view_my_tasks))
        .routes(routes!(statuses::list, statuses::create))
        .routes(routes!(statuses::update, statuses::delete))
        .routes(routes!(links::create))
        .routes(routes!(links::delete))
        .routes(routes!(boards::list, boards::create))
        .routes(routes!(boards::tasks))
        .routes(routes!(notifications::list))
        .routes(routes!(notifications::mark_read))
        .routes(routes!(teams::list, teams::create))
        .routes(routes!(teams::members, teams::add_members))
        .routes(routes!(teams::remove_member))
        .routes(routes!(invites::create, invites::list))
        .routes(routes!(invites::delete))
        .routes(routes!(invites::preview))
        .routes(routes!(invites::accept))
        .routes(routes!(reports::progress))
        .routes(routes!(time_entries::current))
        .routes(routes!(time_entries::start))
        .routes(routes!(time_entries::stop))
        .routes(routes!(time_entries::list, time_entries::log))
        .routes(routes!(time_entries::delete))
        .routes(routes!(history::list))
        .routes(routes!(calendar::view))
        .routes(routes!(calendar::burndown))
        .routes(routes!(performance::view))
        .routes(routes!(performance::accomplishments));
    if state.config.is_development() {
        api = api
            .routes(routes!(dev::seed_users))
            .routes(routes!(dev::latest_email_log));
    }
    let (router, openapi) = api.split_for_parts();

    Ok(router
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", openapi))
        .fallback(async || AppError::NotFound("This route does not exist."))
        .method_not_allowed_fallback(async || AppError::MethodNotAllowed)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            REQUEST_TIMEOUT,
        ))
        .layer(map_response(shape_timeout))
        .layer(CatchPanicLayer::custom(|_| {
            AppError::Internal(anyhow!("a request handler panicked")).into_response()
        }))
        .layer(cors)
        .layer(TraceLayer::new_for_http().make_span_with(DefaultMakeSpan::new().level(Level::INFO)))
        .with_state(state))
}

/// Gives the timeout layer's empty 503 the API's error body.
async fn shape_timeout(response: Response) -> Response {
    let is_bare_timeout = response.status() == StatusCode::SERVICE_UNAVAILABLE
        && !response.headers().contains_key(CONTENT_TYPE);
    if is_bare_timeout {
        AppError::Unavailable.into_response()
    } else {
        response
    }
}

/// Allows browser calls from the configured origins only.
fn cors_layer(origins: &[String]) -> Result<CorsLayer> {
    let origins = origins
        .iter()
        .map(|origin| {
            // Credentialed requests must name their origins.
            ensure!(origin != "*", "CORS_ORIGINS must list exact origins");
            origin
                .parse::<HeaderValue>()
                .with_context(|| format!("CORS_ORIGINS has an invalid origin: {origin}"))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE])
        .allow_credentials(true)
        .expose_headers([RETRY_AFTER])
        .max_age(Duration::from_secs(3600)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn bare_timeouts_get_the_error_body() {
        let shaped = shape_timeout(StatusCode::SERVICE_UNAVAILABLE.into_response()).await;
        assert_eq!(shaped.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(shaped.headers()[CONTENT_TYPE], "application/json");
        let untouched = shape_timeout(StatusCode::NO_CONTENT.into_response()).await;
        assert!(!untouched.headers().contains_key(CONTENT_TYPE));
    }

    #[test]
    fn invalid_origins_are_refused() {
        assert!(cors_layer(&["http://localhost:3000".into()]).is_ok());
        assert!(cors_layer(&["*".into()]).is_err());
        assert!(cors_layer(&["http://bad\norigin".into()]).is_err());
    }
}
