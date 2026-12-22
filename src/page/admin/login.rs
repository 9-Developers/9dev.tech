//! Login and logout.

use std::net::SocketAddr;

use askama::Template;
use axum::{
    extract::{ConnectInfo, Form, Query, State},
    http::{HeaderMap, StatusCode, Uri},
    response::{Html, IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::SignedCookieJar;
use serde::Deserialize;

use super::{check_token, csrf};
use crate::{
    ADMIN_ROUTE, AdminSession, AppState, Credentials, csrf::CsrfForm, login_csrf, page::PageError,
    session::mark_admin_login,
};

#[derive(Template)]
#[template(path = "admin/login.html")]
struct LoginPage<'a> {
    section: &'static str,
    title: &'static str,
    next: &'a str,
    username: &'a str,
    error: Option<&'static str>,
    csrf_token: String,
}

#[derive(Deserialize)]
pub struct LoginQuery {
    next: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginForm {
    username: String,
    password: String,
    #[serde(default)]
    next: String,
    csrf_token: String,
}

/// Login form.
///
/// # Errors
/// Returns a 500 page if rendering fails.
pub async fn login_page(
    session: AdminSession,
    jar: SignedCookieJar,
    Query(query): Query<LoginQuery>,
) -> Result<Response, PageError> {
    let next = redirect_target(query.next.as_deref().unwrap_or_default());
    if session.user.is_some() {
        return Ok(Redirect::to(next).into_response());
    }
    render_login(StatusCode::OK, jar, next, "", None)
}

/// Check credentials and start an admin session.
///
/// # Errors
/// Returns a 500 page if the account, rate limits or session cannot be read or written.
pub async fn login(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    State(state): State<AppState>,
    mut session: AdminSession,
    jar: SignedCookieJar,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Result<Response, PageError> {
    let next = redirect_target(&form.next);
    if !login_csrf::verify(&jar, &form.csrf_token) {
        return render_login(
            StatusCode::FORBIDDEN,
            jar,
            next,
            &form.username,
            Some("This page expired. Try again."),
        );
    }

    let credentials = Credentials {
        client: state.auth_security.resolve_client(peer.ip(), &headers),
        username: form.username.clone(),
        password: form.password,
    };
    let Some(admin) = session.authenticate(credentials).await? else {
        // Rate limits use the same message, so it does not reveal whether an account exists.
        return render_login(
            StatusCode::UNAUTHORIZED,
            jar,
            next,
            &form.username,
            Some("Could not sign in. Check your username and password, or wait a few minutes."),
        );
    };
    session.login(&admin).await?;
    mark_admin_login(&session.session).await?;
    csrf::rotate(&session.session).await?;
    Ok((login_csrf::clear(jar), Redirect::to(next)).into_response())
}

/// End the admin session.
///
/// # Errors
/// Returns a 403 page for an invalid token, or a 500 page if the session cannot be deleted.
pub async fn logout(
    mut session: AdminSession,
    Form(form): Form<CsrfForm>,
) -> Result<Redirect, PageError> {
    check_token(&session, &form.csrf_token).await?;
    session.logout().await?;
    Ok(Redirect::to("/"))
}

fn render_login(
    status: StatusCode,
    jar: SignedCookieJar,
    next: &str,
    username: &str,
    error: Option<&'static str>,
) -> Result<Response, PageError> {
    let (jar, csrf_token) = login_csrf::challenge(jar);
    let page = LoginPage {
        section: "",
        title: "Sign in",
        next,
        username,
        error,
        csrf_token,
    };
    Ok((status, jar, Html(page.render()?)).into_response())
}

/// Allow only admin pages as login destinations, so a link cannot send an admin to another site.
fn redirect_target(next: &str) -> &str {
    let is_admin_page = next.parse::<Uri>().is_ok_and(|uri| {
        uri.authority().is_none()
            && (uri.path() == ADMIN_ROUTE || uri.path().starts_with("/admin/"))
    });
    if is_admin_page && !next.contains('\\') {
        next
    } else {
        ADMIN_ROUTE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_only_redirects_to_admin_pages() {
        for next in ["/admin", "/admin/posts", "/admin/posts?status=draft&page=2"] {
            assert_eq!(redirect_target(next), next);
        }
        for next in [
            "",
            "admin",
            "/blog",
            "/administrator",
            "//evil.example/admin/",
            "https://evil.example/admin/",
            r"/\evil.example",
            r"/admin/\evil.example",
            "/%2Fevil.example",
            "/admin/\r\nx",
        ] {
            assert_eq!(redirect_target(next), ADMIN_ROUTE, "{next}");
        }
    }
}
