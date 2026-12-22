//! Tag management.

use askama::Template;
use axum::{
    extract::{Form, Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;

use super::{AdminView, check_token, render_with_status};
use crate::{
    AdminSession, AppState, Error,
    csrf::CsrfForm,
    database::{self, StoredTag, list_all_tags},
    page::{
        PageError,
        validation::{NAME_MAX, required_error, slug_error, slug_or_generated},
    },
};

const TAGS_ROUTE: &str = "/admin/tags";

#[derive(Template)]
#[template(path = "admin/tags.html")]
struct TagsPage {
    section: &'static str,
    title: &'static str,
    admin: AdminView,
    tags: Vec<StoredTag>,
    error: Option<String>,
    /// Values of a rejected new tag.
    new_name: String,
    new_slug: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct TagForm {
    name: String,
    slug: String,
    csrf_token: String,
}

/// Every tag, with forms to add, rename and delete them.
///
/// # Errors
/// Returns a 500 page if loading or rendering fails.
pub async fn admin_tags(
    State(state): State<AppState>,
    session: AdminSession,
) -> Result<Response, PageError> {
    render_tags(
        &state,
        &session,
        StatusCode::OK,
        None,
        None,
        TagForm::default(),
    )
    .await
}

/// Create a tag.
///
/// # Errors
/// Returns a 403 page for an invalid token, or a 500 page if saving or rendering fails.
pub async fn create_tag(
    State(state): State<AppState>,
    session: AdminSession,
    Form(form): Form<TagForm>,
) -> Result<Response, PageError> {
    check_token(&session, &form.csrf_token).await?;
    let (name, slug) = match validate(&form) {
        Ok(values) => values,
        Err(error) => {
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            return render_tags(&state, &session, status, Some(error), None, form).await;
        }
    };
    match database::create_tag(&state.db_pool, &name, &slug).await {
        Ok(()) => Ok(Redirect::to(TAGS_ROUTE).into_response()),
        Err(error) => {
            let message = conflict(error)?;
            render_tags(
                &state,
                &session,
                StatusCode::CONFLICT,
                Some(message),
                None,
                form,
            )
            .await
        }
    }
}

/// Rename a tag.
///
/// # Errors
/// Returns a 403 page for an invalid token, a 404 page for unknown tags, or a 500 page if saving or
/// rendering fails.
pub async fn update_tag(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    Form(form): Form<TagForm>,
) -> Result<Response, PageError> {
    check_token(&session, &form.csrf_token).await?;
    let (status, message) = match validate(&form) {
        Err(error) => (StatusCode::UNPROCESSABLE_ENTITY, error),
        Ok((name, slug)) => match database::update_tag(&state.db_pool, id, &name, &slug).await {
            Ok(true) => return Ok(Redirect::to(TAGS_ROUTE).into_response()),
            Ok(false) => return Err(PageError::NotFound),
            Err(error) => (StatusCode::CONFLICT, conflict(error)?),
        },
    };
    render_tags(&state, &session, status, Some(message), Some(id), form).await
}

/// Delete a tag.
///
/// # Errors
/// Returns a 403 page for an invalid token, or a 500 page if deleting fails.
pub async fn delete_tag(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> Result<Redirect, PageError> {
    check_token(&session, &form.csrf_token).await?;
    database::delete_tag(&state.db_pool, id).await?;
    Ok(Redirect::to(TAGS_ROUTE))
}

fn validate(form: &TagForm) -> Result<(String, String), String> {
    let name = form.name.trim();
    let slug = slug_or_generated(&form.slug, name);
    if let Some(error) =
        required_error(name, "Name", NAME_MAX).or_else(|| slug_error(&slug, NAME_MAX))
    {
        return Err(error);
    }
    Ok((name.to_owned(), slug))
}

fn conflict(error: Error) -> Result<String, PageError> {
    match error.unique_constraint() {
        Some("tags_name_key") => Ok("Another tag already has this name.".to_owned()),
        Some("tags_slug_key") => Ok("Another tag already uses this slug.".to_owned()),
        _ => Err(error.into()),
    }
}

/// Show the tags with a rejected form's values, in the tag with `rejected_id` or the new tag.
async fn render_tags(
    state: &AppState,
    session: &AdminSession,
    status: StatusCode,
    error: Option<String>,
    rejected_id: Option<i64>,
    mut form: TagForm,
) -> Result<Response, PageError> {
    let mut tags = list_all_tags(&state.db_pool).await?;
    if let Some(id) = rejected_id {
        let form = std::mem::take(&mut form);
        if let Some(tag) = tags.iter_mut().find(|tag| tag.id == id) {
            tag.name = form.name;
            tag.slug = form.slug;
        }
    }
    let page = TagsPage {
        section: "",
        title: "Tags",
        admin: AdminView::new(session).await?,
        tags,
        error,
        new_name: form.name,
        new_slug: form.slug,
    };
    render_with_status(status, &page)
}
