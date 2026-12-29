//! Sign-in routes.

use axum::{
    Json,
    extract::State,
    http::{
        StatusCode,
        header::{CACHE_CONTROL, SET_COOKIE},
    },
    response::{AppendHeaders, IntoResponse, Response},
};

use crate::{
    error::{AppError, AppResult, ErrorBody},
    extractors::{ApiJson, ClientIp, REFRESH_COOKIE, RefreshCookie},
    models::{
        auth::{LoginRequest, LoginResponse, SignedIn, TokenResponse, VerifyRequest},
        user::{CurrentUser, User},
    },
    state::AppState,
    workflows::{login, sessions, verify_code},
};

/// Checks email and password, then emails a code. Returns a challenge ID, never a token.
#[utoipa::path(post, path = "/auth/login", tag = "auth", request_body = LoginRequest, responses(
    (status = 200, body = LoginResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 429, body = ErrorBody)
))]
pub async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(request): ApiJson<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    login::login(&state, ip, request).await.map(Json)
}

/// Exchanges a challenge ID and its code for an access token and the refresh cookie.
#[utoipa::path(post, path = "/auth/verify-2fa", tag = "auth", request_body = VerifyRequest, responses(
    (status = 200, body = TokenResponse),
    (status = 400, body = ErrorBody),
    (status = 401, body = ErrorBody),
    (status = 429, body = ErrorBody)
))]
pub async fn verify_2fa(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    ApiJson(request): ApiJson<VerifyRequest>,
) -> AppResult<Response> {
    let signed_in = verify_code::verify(&state, ip, request).await?;
    Ok(token_response(&state, signed_in))
}

/// Exchanges the refresh cookie for a new access token and a new refresh cookie.
#[utoipa::path(post, path = "/auth/refresh", tag = "auth", responses(
    (status = 200, body = TokenResponse),
    (status = 401, body = ErrorBody),
    (status = 403, body = ErrorBody)
))]
pub async fn refresh(
    State(state): State<AppState>,
    RefreshCookie(token): RefreshCookie,
) -> Response {
    let result = match token {
        Some(token) => sessions::refresh(&state, &token).await,
        None => Err(AppError::Unauthorized),
    };
    match result {
        Ok(signed_in) => token_response(&state, signed_in),
        Err(AppError::Unauthorized) => {
            (clear_cookie(&state), AppError::Unauthorized).into_response()
        }
        Err(error) => error.into_response(),
    }
}

/// Ends the session of the refresh cookie and clears it. Works without an access token.
#[utoipa::path(post, path = "/auth/logout", tag = "auth", responses(
    (status = 204, description = "Signed out"),
    (status = 403, body = ErrorBody)
))]
pub async fn logout(
    State(state): State<AppState>,
    RefreshCookie(token): RefreshCookie,
) -> AppResult<Response> {
    if let Some(token) = token {
        sessions::end(&state, &token).await?;
    }
    Ok((StatusCode::NO_CONTENT, clear_cookie(&state)).into_response())
}

/// Returns the signed-in user.
#[utoipa::path(get, path = "/auth/me", tag = "auth", security(("bearer" = [])), responses(
    (status = 200, body = User),
    (status = 401, body = ErrorBody)
))]
pub async fn me(caller: CurrentUser) -> Json<User> {
    Json(caller.into())
}

type Cookie = AppendHeaders<[(axum::http::HeaderName, String); 1]>;

/// Returns the tokens: the access token in the body and the refresh token in the cookie.
fn token_response(state: &AppState, signed_in: SignedIn) -> Response {
    let cookie = refresh_cookie(
        state,
        &signed_in.refresh_token,
        signed_in.refresh_expires_in_seconds,
    );
    let no_store = AppendHeaders([(CACHE_CONTROL, "no-store")]);
    (cookie, no_store, Json(signed_in.body)).into_response()
}

/// Returns the header that removes the refresh cookie.
fn clear_cookie(state: &AppState) -> Cookie {
    refresh_cookie(state, "", 0)
}

/// Returns the header that sets the refresh cookie for the given time.
fn refresh_cookie(state: &AppState, value: &str, max_age_seconds: u64) -> Cookie {
    let secure = if state.config.is_development() {
        ""
    } else {
        "; Secure"
    };
    let cookie = format!(
        "{REFRESH_COOKIE}={value}; Max-Age={max_age_seconds}; Path=/auth; HttpOnly; \
         SameSite=Strict{secure}"
    );
    AppendHeaders([(SET_COOKIE, cookie)])
}
