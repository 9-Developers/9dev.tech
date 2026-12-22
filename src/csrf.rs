//! CSRF protection for admin forms: a per-session token and an `Origin` check.

use std::fmt::Write;

use argon2::password_hash::rand_core::{OsRng, RngCore};
use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode, Uri, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use subtle::ConstantTimeEq;
use tower_sessions::{Session, session};

use crate::AppState;

const TOKEN_KEY: &str = "csrf.token";

/// A form that carries only the CSRF token.
#[derive(Deserialize)]
pub struct CsrfForm {
    pub csrf_token: String,
}

/// Get the session's token, creating it if needed.
///
/// # Errors
/// Returns an error if the session cannot be loaded or updated.
pub async fn token(session: &Session) -> Result<String, session::Error> {
    if let Some(token) = session.get(TOKEN_KEY).await? {
        return Ok(token);
    }
    rotate(session).await
}

/// Replace the session's token. Called at login, so that a token never outlives a privilege change.
///
/// # Errors
/// Returns an error if the session cannot be updated.
pub async fn rotate(session: &Session) -> Result<String, session::Error> {
    let token = generate_token();
    session.insert(TOKEN_KEY, token.clone()).await?;
    Ok(token)
}

/// Check a submitted token against the session's.
///
/// # Errors
/// Returns an error if the session cannot be loaded.
pub async fn verify(session: &Session, submitted: &str) -> Result<bool, session::Error> {
    let expected = session.get::<String>(TOKEN_KEY).await?;
    Ok(expected.is_some_and(|expected| expected.as_bytes().ct_eq(submitted.as_bytes()).into()))
}

/// Reject unsafe requests whose `Origin`, or `Referer` without one, is not allowed.
///
/// The check is skipped when no origins are configured.
pub async fn check_origin(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if request.method().is_safe()
        || state.allowed_origins.is_empty()
        || request_origin(request.headers())
            .is_some_and(|origin| state.allowed_origins.contains(&origin))
    {
        next.run(request).await
    } else {
        (StatusCode::FORBIDDEN, "Origin check failed").into_response()
    }
}

fn request_origin(headers: &HeaderMap) -> Option<String> {
    if let Some(origin) = headers.get(header::ORIGIN) {
        return origin.to_str().ok().map(ToOwned::to_owned);
    }
    let referer: Uri = headers.get(header::REFERER)?.to_str().ok()?.parse().ok()?;
    Some(format!(
        "{}://{}",
        referer.scheme_str()?,
        referer.authority()?
    ))
}

/// Generate 32 random bytes as hexadecimal.
pub fn generate_token() -> String {
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().fold(String::new(), |mut token, byte| {
        let _ = write!(token, "{byte:02x}");
        token
    })
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn origin_takes_precedence_over_referer() {
        let mut headers = HeaderMap::new();
        assert_eq!(request_origin(&headers), None);
        headers.insert(
            header::REFERER,
            HeaderValue::from_static("https://9dev.tech/admin/posts?page=2"),
        );
        assert_eq!(
            request_origin(&headers).as_deref(),
            Some("https://9dev.tech")
        );
        headers.insert(header::ORIGIN, HeaderValue::from_static("null"));
        assert_eq!(request_origin(&headers).as_deref(), Some("null"));
    }
}
