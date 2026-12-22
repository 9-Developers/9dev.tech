//! Error pages.

use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use tracing::error;

use crate::Error;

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
    NotFound,
    Internal,
}

impl From<Error> for PageError {
    fn from(error: Error) -> Self {
        error!(%error, "request failed");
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

/// Fallback for unmatched routes.
pub async fn not_found() -> PageError {
    PageError::NotFound
}
