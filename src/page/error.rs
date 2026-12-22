//! Error pages.

use askama::Template;
use axum::{
    http::{Method, StatusCode, Uri},
    response::{Html, IntoResponse, Redirect, Response},
};
use tracing::error;

use crate::{AppState, Error};

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorPage {
    section: &'static str,
    title: &'static str,
    status: u16,
    message: &'static str,
}

/// HTTP error that renders as a site-styled page.
#[derive(Debug)]
pub enum PageError {
    Forbidden,
    NotFound,
    Internal,
}

impl From<Error> for PageError {
    fn from(error: Error) -> Self {
        error!(%error, "request failed");
        Self::Internal
    }
}

impl From<tower_sessions::session::Error> for PageError {
    fn from(error: tower_sessions::session::Error) -> Self {
        error!(%error, "session failed");
        Self::Internal
    }
}

impl From<axum_login::Error<AppState>> for PageError {
    fn from(error: axum_login::Error<AppState>) -> Self {
        error!(%error, "authentication failed");
        Self::Internal
    }
}

impl From<askama::Error> for PageError {
    fn from(error: askama::Error) -> Self {
        error!(%error, "template rendering failed");
        Self::Internal
    }
}

impl IntoResponse for PageError {
    fn into_response(self) -> Response {
        let (status, title, message) = match self {
            Self::Forbidden => (
                StatusCode::FORBIDDEN,
                "Request rejected",
                "Your session changed after you opened this page. Reload it and try again.",
            ),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Page not found",
                "This page could not be found.",
            ),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Something went wrong",
                "The server could not load this page. Try again in a few minutes.",
            ),
        };
        let page = ErrorPage {
            section: "",
            title,
            status: status.as_u16(),
            message,
        };
        page.render().map_or_else(
            |_| status.into_response(),
            |html| (status, Html(html)).into_response(),
        )
    }
}

/// Fallback for unmatched routes. Redirects to the path without its trailing slash, if any.
pub async fn not_found(method: Method, uri: Uri) -> Response {
    if matches!(method, Method::GET | Method::HEAD)
        && let Some(target) = without_trailing_slash(&uri)
    {
        return Redirect::permanent(&target).into_response();
    }
    PageError::NotFound.into_response()
}

fn without_trailing_slash(uri: &Uri) -> Option<String> {
    let path = uri.path();
    let trimmed = path.trim_end_matches('/');
    // Browsers read a leading `//` or `/\` as another host.
    if trimmed.len() == path.len() || trimmed.is_empty() || trimmed[1..].starts_with(['/', '\\']) {
        return None;
    }
    Some(
        uri.query()
            .map_or_else(|| trimmed.to_owned(), |query| format!("{trimmed}?{query}")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailing_slashes_are_removed_without_leaving_the_site() {
        for (path, expected) in [
            ("/blog/", Some("/blog")),
            ("/blog//?page=2", Some("/blog?page=2")),
            ("/project/hermod/", Some("/project/hermod")),
            ("/blog", None),
            ("/", None),
            ("//", None),
            ("//example.com/", None),
            ("/\\example.com/", None),
        ] {
            let uri = Uri::builder().path_and_query(path).build();
            let target = uri.ok().as_ref().and_then(without_trailing_slash);
            assert_eq!(target.as_deref(), expected, "{path}");
        }
    }
}
