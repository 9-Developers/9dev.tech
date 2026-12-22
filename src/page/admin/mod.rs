//! Admin pages. [`require_admin`] protects every route except login.

use askama::Template;
use axum::{
    extract::{Form, OriginalUri, Path, Request},
    http::{Method, StatusCode, Uri},
    middleware::Next,
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_login::url_with_redirect_query;
use serde::Deserialize;

use super::{PageError, PageResult, render_markdown, validation::markdown_error};
use crate::{ADMIN_ROUTE, AdminSession, LOGIN_ROUTE, csrf, database::Admin};

pub use login::*;
pub use posts::*;
pub use profile::*;
pub use tags::*;

mod login;
mod posts;
mod profile;
mod tags;

const STALE_FORM: &str =
    "Your session changed after you opened this page. Copy your changes, reload, and try again.";

/// Values that every admin page shows.
struct AdminView {
    username: String,
    csrf_token: String,
}

impl AdminView {
    async fn new(session: &AdminSession) -> Result<Self, PageError> {
        Ok(Self {
            username: signed_in(session)?.username.clone(),
            csrf_token: csrf::token(&session.session).await?,
        })
    }
}

/// The admin that [`require_admin`] let through.
fn signed_in(session: &AdminSession) -> Result<&Admin, PageError> {
    session.user.as_ref().ok_or(PageError::Forbidden)
}

/// Reject a form whose token does not match the session.
async fn check_token(session: &AdminSession, token: &str) -> Result<(), PageError> {
    if csrf::verify(&session.session, token).await? {
        Ok(())
    } else {
        Err(PageError::Forbidden)
    }
}

fn render_with_status(status: StatusCode, template: &impl Template) -> Result<Response, PageError> {
    Ok((status, Html(template.render()?)).into_response())
}

/// Send visitors who are not signed in to the login page.
pub async fn require_admin(
    session: AdminSession,
    OriginalUri(uri): OriginalUri,
    request: Request,
    next: Next,
) -> Response {
    if session.user.is_some() {
        return next.run(request).await;
    }
    // HTMX would put the login page inside the page being edited.
    if request.headers().contains_key("hx-request") {
        let message = "<p>Your session ended. Copy your changes, then sign in again.</p>";
        return (StatusCode::UNAUTHORIZED, Html(message)).into_response();
    }
    // Only pages can be returned to after login; a form's address may not have one.
    let target = if request.method() == Method::GET {
        uri
    } else {
        Uri::from_static(ADMIN_ROUTE)
    };
    url_with_redirect_query(LOGIN_ROUTE, "next", target).map_or_else(
        |_| Redirect::to(LOGIN_ROUTE).into_response(),
        |login| Redirect::to(&login.to_string()).into_response(),
    )
}

/// The admin's start page.
pub async fn admin_index() -> Redirect {
    Redirect::to("/admin/posts")
}

/// The Markdown fields of the post and profile forms.
#[derive(Deserialize)]
pub struct PreviewForm {
    #[serde(default)]
    about: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    preview: String,
}

/// Render one Markdown field while it is being edited.
///
/// # Errors
/// Returns a 404 page for unknown fields.
pub async fn preview_markdown(
    Path(field): Path<String>,
    Form(form): Form<PreviewForm>,
) -> PageResult {
    let text = match field.as_str() {
        "about" => form.about,
        "body" => form.body,
        "preview" => form.preview,
        _ => return Err(PageError::NotFound),
    };
    Ok(Html(markdown_error(&text, "Text").map_or_else(
        || render_markdown(&text),
        |error| format!("<p>{error}</p>"),
    )))
}
