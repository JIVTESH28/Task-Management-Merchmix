//! Refresh token cookie of a request from an allowed page.

use axum::{
    extract::FromRequestParts,
    http::{
        HeaderMap,
        header::{COOKIE, ORIGIN},
        request::Parts,
    },
};

use crate::{error::AppError, state::AppState};

/// Name of the cookie that holds the refresh token.
pub const REFRESH_COOKIE: &str = "taskapp_refresh";

/// The refresh token from the cookie, if the browser sent one.
pub struct RefreshCookie(pub Option<String>);

impl FromRequestParts<AppState> for RefreshCookie {
    type Rejection = AppError;

    /// Refuses pages from origins that are not allowed with 403, then reads the cookie.
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let allowed = |origin: &[u8]| {
            let origins = &state.config.cors_origins;
            origins.iter().any(|known| known.as_bytes() == origin)
        };
        match parts.headers.get(ORIGIN) {
            Some(origin) if !allowed(origin.as_bytes()) => {
                Err(AppError::Forbidden("This page may not use this session."))
            }
            _ => Ok(Self(find_cookie(&parts.headers))),
        }
    }
}

/// Returns the refresh cookie's value, if it is there and not empty.
fn find_cookie(headers: &HeaderMap) -> Option<String> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| pair.trim().split_once('='))
        .find(|(name, value)| *name == REFRESH_COOKIE && !value.is_empty())
        .map(|(_, value)| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_is_found_among_others() {
        let mut headers = HeaderMap::new();
        assert_eq!(find_cookie(&headers), None);
        headers.append(COOKIE, "a=1; taskapp_refresh_x=2".parse().unwrap());
        assert_eq!(find_cookie(&headers), None);
        headers.append(COOKIE, "b=1; taskapp_refresh=abc".parse().unwrap());
        assert_eq!(find_cookie(&headers).as_deref(), Some("abc"));
    }
}
