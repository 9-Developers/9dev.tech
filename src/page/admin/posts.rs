//! Post list and editor.
//!
//! Any admin can change any post. The author of a new post is the signed-in admin, and editing
//! never changes a post's authors.

use askama::Template;
use axum::{
    extract::{Form as SimpleForm, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::Form;
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Deserialize;
use tracing::info;

use super::{AdminView, STALE_FORM, check_token, render_with_status, signed_in};
use crate::{
    AdminSession, AppState,
    csrf::{self, CsrfForm},
    database::{
        self, Admin, PostFields, PostStatus, PostSummary, StoredPost, StoredTag, count_all_posts,
        get_stored_post, list_all_posts, list_all_tags, republish_post, unpublish_post,
    },
    observability::AUDIT_TARGET,
    page::{
        DateView, PAGE_SIZE, PageError, PageQuery, PageResult, Pagination, render, render_markdown,
        validation::{
            PREVIEW_MAX, TITLE_MAX, markdown_error, required_error, slug_error, slug_or_generated,
            text_error,
        },
    },
};

const DATE_INPUT_FORMAT: &str = "%Y-%m-%dT%H:%M";

#[derive(Template)]
#[template(path = "admin/posts.html")]
struct PostsPage {
    section: &'static str,
    title: &'static str,
    admin: AdminView,
    status: &'static str,
    posts: Vec<SummaryView>,
    pagination: Pagination,
}

struct SummaryView {
    id: i64,
    title: String,
    authors: String,
    status: &'static str,
    published: Option<DateView>,
    edited: Option<EditView>,
}

/// Who last changed a post, and when.
struct EditView {
    by: String,
    at: DateView,
}

impl EditView {
    fn new(by: Option<String>, at: DateTime<Utc>) -> Self {
        Self {
            by: by.unwrap_or_else(|| "an unknown admin".to_owned()),
            at: at.into(),
        }
    }
}

impl From<PostSummary> for SummaryView {
    fn from(post: PostSummary) -> Self {
        Self {
            id: post.id,
            title: post.title,
            authors: post.authors,
            status: PostStatus::of(post.published_at).key(),
            published: post.published_at.map(Into::into),
            edited: post.updated_at.map(|at| EditView::new(post.updated_by, at)),
        }
    }
}

#[derive(Deserialize)]
pub struct StatusQuery {
    #[serde(default)]
    status: String,
}

/// Every post, optionally with one status.
///
/// # Errors
/// Returns a 404 page for unavailable pages, or a 500 page if loading or rendering fails.
pub async fn admin_posts(
    State(state): State<AppState>,
    session: AdminSession,
    Query(filter): Query<StatusQuery>,
    Query(query): Query<PageQuery>,
) -> PageResult {
    let status = PostStatus::ALL
        .into_iter()
        .find(|status| status.key() == filter.status);
    let count = count_all_posts(&state.db_pool, status).await?;
    let pagination = Pagination::new("/admin/posts".to_owned(), &query, count)?;
    let posts = list_all_posts(&state.db_pool, status, PAGE_SIZE, pagination.offset()).await?;
    render(&PostsPage {
        section: "",
        title: "Posts",
        admin: AdminView::new(&session).await?,
        status: status.map_or("", PostStatus::key),
        posts: posts.into_iter().map(Into::into).collect(),
        pagination,
    })
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
pub struct PostForm {
    title: String,
    slug: String,
    preview: String,
    body: String,
    published_at: String,
    tag_ids: Vec<i64>,
    /// Set by the "Save and publish now" button.
    publish_now: Option<String>,
    /// The stored version the form was filled from.
    version: String,
    csrf_token: String,
}

impl From<&StoredPost> for PostForm {
    fn from(post: &StoredPost) -> Self {
        Self {
            title: post.title.clone(),
            slug: post.slug.clone(),
            preview: post.preview.clone().unwrap_or_default(),
            body: post.body.clone(),
            published_at: date_input(post.published_at),
            tag_ids: post.tag_ids.clone(),
            publish_now: None,
            version: version(post),
            csrf_token: String::new(),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct PostErrors {
    form: Option<String>,
    title: Option<String>,
    slug: Option<String>,
    preview: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
}

#[derive(Template)]
#[template(path = "admin/post_form.html")]
struct PostFormPage {
    section: &'static str,
    title: &'static str,
    admin: AdminView,
    post: Option<StoredView>,
    form: PostForm,
    errors: PostErrors,
    tags: Vec<StoredTag>,
    preview_html: String,
    body_html: String,
    saved: bool,
}

/// What the editor shows about the stored post.
struct StoredView {
    id: i64,
    slug: String,
    authors: String,
    status: &'static str,
    unpublished_from: Option<DateView>,
    edited: Option<EditView>,
}

impl From<StoredPost> for StoredView {
    fn from(post: StoredPost) -> Self {
        Self {
            id: post.id,
            slug: post.slug,
            authors: post.authors,
            status: PostStatus::of(post.published_at).key(),
            unpublished_from: post.previously_published_at.map(Into::into),
            edited: post.updated_at.map(|at| EditView::new(post.updated_by, at)),
        }
    }
}

#[derive(Deserialize)]
pub struct SavedQuery {
    pub saved: Option<String>,
}

/// Editor for a new post.
///
/// # Errors
/// Returns a 500 page if loading or rendering fails.
pub async fn new_post(
    State(state): State<AppState>,
    session: AdminSession,
) -> Result<Response, PageError> {
    let form = PostForm::default();
    render_form(
        &state,
        &session,
        StatusCode::OK,
        None,
        form,
        PostErrors::default(),
        false,
    )
    .await
}

/// Editor for an existing post.
///
/// # Errors
/// Returns a 404 page for unknown posts, or a 500 page if loading or rendering fails.
pub async fn edit_post(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    Query(query): Query<SavedQuery>,
) -> Result<Response, PageError> {
    let post = get_stored_post(&state.db_pool, id)
        .await?
        .ok_or(PageError::NotFound)?;
    let form = PostForm::from(&post);
    let saved = query.saved.is_some();
    render_form(
        &state,
        &session,
        StatusCode::OK,
        Some(post),
        form,
        PostErrors::default(),
        saved,
    )
    .await
}

/// Create a post by the signed-in admin.
///
/// # Errors
/// Returns a 500 page if loading, saving or rendering fails. Invalid forms are shown again.
pub async fn create_post(
    State(state): State<AppState>,
    session: AdminSession,
    Form(form): Form<PostForm>,
) -> Result<Response, PageError> {
    save(&state, &session, None, form).await
}

/// Save an existing post.
///
/// # Errors
/// Returns a 404 page for unknown posts, or a 500 page if loading, saving or rendering fails.
/// Invalid forms are shown again.
pub async fn update_post(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    Form(form): Form<PostForm>,
) -> Result<Response, PageError> {
    let post = get_stored_post(&state.db_pool, id)
        .await?
        .ok_or(PageError::NotFound)?;
    save(&state, &session, Some(post), form).await
}

async fn save(
    state: &AppState,
    session: &AdminSession,
    stored: Option<StoredPost>,
    form: PostForm,
) -> Result<Response, PageError> {
    let mut errors = PostErrors::default();
    if !csrf::verify(&session.session, &form.csrf_token).await? {
        errors.form = Some(STALE_FORM.to_owned());
        return render_form(
            state,
            session,
            StatusCode::FORBIDDEN,
            stored,
            form,
            errors,
            false,
        )
        .await;
    }
    if let Some(post) = &stored
        && form.version != version(post)
    {
        errors.form = Some(conflict_message(post.updated_by.as_deref()));
        return render_form(
            state,
            session,
            StatusCode::CONFLICT,
            stored,
            form,
            errors,
            false,
        )
        .await;
    }

    let published_at = stored.as_ref().and_then(|post| post.published_at);
    let slug = slug_or_generated(&form.slug, &form.title);
    let now = Utc::now();
    let published_at = match validate(&form, &slug, published_at, now) {
        Ok(published_at) => published_at,
        Err(errors) => {
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            return render_form(state, session, status, stored, form, *errors, false).await;
        }
    };
    let fields = PostFields {
        title: form.title.trim(),
        slug: &slug,
        body: form.body.trim(),
        preview: Some(form.preview.trim()).filter(|preview| !preview.is_empty()),
        published_at,
        tag_ids: &form.tag_ids,
        saved_at: now,
    };

    let admin = signed_in(session)?;
    let result = match &stored {
        None => database::create_post(&state.db_pool, admin.author_id, &fields)
            .await
            .map(Some),
        Some(post) => {
            database::update_post(&state.db_pool, post.id, admin.id, post.updated_at, &fields)
                .await
                .map(|updated| updated.then_some(post.id))
        }
    };
    match result {
        Ok(Some(id)) => {
            // Saving can hide or restore a post too. The first publication is not logged.
            if let Some(post) = &stored {
                let was_visible = post.published_at.is_some();
                let restored = !was_visible && post.previously_published_at.is_some();
                if was_visible != published_at.is_some() && (was_visible || restored) {
                    log_visibility(admin, id, fields.title, restored);
                }
            }
            Ok(Redirect::to(&format!("/admin/posts/{id}/edit?saved")).into_response())
        }
        Ok(None) => {
            errors.form = Some(conflict_message(None));
            render_form(
                state,
                session,
                StatusCode::CONFLICT,
                stored,
                form,
                errors,
                false,
            )
            .await
        }
        Err(error) if error.unique_constraint() == Some("posts_slug_key") => {
            errors.slug = Some(format!("Another post already uses the slug '{slug}'."));
            render_form(
                state,
                session,
                StatusCode::CONFLICT,
                stored,
                form,
                errors,
                false,
            )
            .await
        }
        Err(error) => Err(error.into()),
    }
}

fn conflict_message(by: Option<&str>) -> String {
    format!(
        "{} changed this post after you opened it. Copy your changes, then reload the editor.",
        by.unwrap_or("Another admin")
    )
}

/// Check a form and get its publication date.
fn validate(
    form: &PostForm,
    slug: &str,
    stored_date: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, Box<PostErrors>> {
    let mut errors = PostErrors {
        form: None,
        title: required_error(&form.title, "Title", TITLE_MAX),
        slug: slug_error(slug, TITLE_MAX),
        preview: text_error(form.preview.trim(), "Preview", PREVIEW_MAX),
        body: if form.body.trim().is_empty() {
            Some("Body is required.".to_owned())
        } else {
            markdown_error(&form.body, "Body")
        },
        published_at: None,
    };
    // The generated slug is empty with an empty title, which already has an error.
    if form.title.trim().is_empty() && form.slug.trim().is_empty() {
        errors.slug = None;
    }

    let input = form.published_at.trim();
    let published_at = if form.publish_now.is_some() {
        Some(now)
    } else if input == date_input(stored_date) {
        // The input drops seconds, so an unchanged value keeps the exact stored date.
        stored_date
    } else if input.is_empty() {
        None
    } else {
        let date = NaiveDateTime::parse_from_str(input, DATE_INPUT_FORMAT)
            .ok()
            .filter(|date| (1970..=9999).contains(&chrono::Datelike::year(date)));
        if date.is_none() {
            errors.published_at = Some("Enter a valid date and time.".to_owned());
        }
        date.map(|date| date.and_utc())
    };

    if errors == PostErrors::default() {
        Ok(published_at)
    } else {
        Err(Box::new(errors))
    }
}

fn date_input(date: Option<DateTime<Utc>>) -> String {
    date.map_or_default(|date| date.format(DATE_INPUT_FORMAT).to_string())
}

fn version(post: &StoredPost) -> String {
    post.updated_at
        .map_or_default(|date| date.timestamp_micros().to_string())
}

async fn render_form(
    state: &AppState,
    session: &AdminSession,
    status: StatusCode,
    post: Option<StoredPost>,
    form: PostForm,
    errors: PostErrors,
    saved: bool,
) -> Result<Response, PageError> {
    let markdown = |text: &str, error: &Option<String>| {
        if error.is_none() {
            render_markdown(text)
        } else {
            String::new()
        }
    };
    let page = PostFormPage {
        section: "",
        title: if post.is_some() {
            "Edit post"
        } else {
            "New post"
        },
        admin: AdminView::new(session).await?,
        tags: list_all_tags(&state.db_pool).await?,
        preview_html: markdown(&form.preview, &errors.preview),
        body_html: markdown(&form.body, &errors.body),
        post: post.map(Into::into),
        form,
        errors,
        saved,
    };
    render_with_status(status, &page)
}

/// Hide a post, keeping its date so that it can be restored.
///
/// # Errors
/// Returns a 403 page for an invalid token, a 404 page if there is no such published or scheduled
/// post, or a 500 page if saving fails.
pub async fn unpublish(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    SimpleForm(form): SimpleForm<CsrfForm>,
) -> Result<Redirect, PageError> {
    check_token(&session, &form.csrf_token).await?;
    let admin = signed_in(&session)?;
    let title = unpublish_post(&state.db_pool, id, admin.id)
        .await?
        .ok_or(PageError::NotFound)?;
    log_visibility(admin, id, &title, false);
    Ok(Redirect::to(&format!("/admin/posts/{id}/edit?saved")))
}

/// The restore button's form.
#[derive(Deserialize)]
pub struct RepublishForm {
    csrf_token: String,
    version: String,
}

/// Undo [`unpublish`].
///
/// # Errors
/// Returns a 403 page for an invalid token, a 404 page if there is no such unpublished post, or a
/// 500 page if loading, saving or rendering fails. Shows the editor again if the post changed.
pub async fn republish(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    SimpleForm(form): SimpleForm<RepublishForm>,
) -> Result<Response, PageError> {
    check_token(&session, &form.csrf_token).await?;
    let admin = signed_in(&session)?;
    let post = get_stored_post(&state.db_pool, id)
        .await?
        .ok_or(PageError::NotFound)?;
    if form.version != version(&post) {
        let errors = PostErrors {
            form: Some(format!(
                "{} changed this post after you opened it. Review it, then try again.",
                post.updated_by.as_deref().unwrap_or("Another admin")
            )),
            ..PostErrors::default()
        };
        let form = PostForm::from(&post);
        let status = StatusCode::CONFLICT;
        return render_form(&state, &session, status, Some(post), form, errors, false).await;
    }
    let title = republish_post(&state.db_pool, id, admin.id, post.updated_at)
        .await?
        .ok_or(PageError::NotFound)?;
    log_visibility(admin, id, &title, true);
    Ok(Redirect::to(&format!("/admin/posts/{id}/edit?saved")).into_response())
}

/// Log that a post was hidden or restored.
fn log_visibility(admin: &Admin, post_id: i64, title: &str, restored: bool) {
    let admin = &admin.username;
    if restored {
        info!(target: AUDIT_TARGET, event = "post_republished", admin, post_id, title, "post republished");
    } else {
        info!(target: AUDIT_TARGET, event = "post_unpublished", admin, post_id, title, "post unpublished");
    }
}

/// Delete a post permanently.
///
/// # Errors
/// Returns a 403 page for an invalid token, a 404 page for unknown posts, or a 500 page if deleting
/// fails.
pub async fn delete_post(
    State(state): State<AppState>,
    session: AdminSession,
    Path(id): Path<i64>,
    SimpleForm(form): SimpleForm<CsrfForm>,
) -> Result<Redirect, PageError> {
    check_token(&session, &form.csrf_token).await?;
    let admin = signed_in(&session)?;
    let title = database::delete_post(&state.db_pool, id)
        .await?
        .ok_or(PageError::NotFound)?;
    info!(target: AUDIT_TARGET, event = "post_deleted", admin = admin.username, post_id = id, title, "post deleted");
    Ok(Redirect::to("/admin/posts"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> PostForm {
        PostForm {
            title: "Title".to_owned(),
            body: "Body".to_owned(),
            ..PostForm::default()
        }
    }

    #[test]
    fn publication_dates_are_utc_and_unchanged_dates_keep_their_seconds() {
        let stored = DateTime::from_timestamp(1_790_000_123, 456_000);
        let with_date = |input: &str| {
            let form = PostForm {
                published_at: input.to_owned(),
                ..form()
            };
            validate(&form, "title", stored, Utc::now())
        };
        assert_eq!(with_date(&date_input(stored)), Ok(stored));
        assert_eq!(with_date(" "), Ok(None));
        assert_eq!(
            with_date("2026-09-23T14:30")
                .ok()
                .flatten()
                .map(|date| date.to_rfc3339())
                .as_deref(),
            Some("2026-09-23T14:30:00+00:00")
        );
        for input in ["2026-02-30T14:30", "tomorrow", "0001-01-01T00:00"] {
            assert!(
                with_date(input).is_err_and(|errors| errors.published_at.is_some()),
                "{input}"
            );
        }
    }

    #[test]
    fn validation_reports_every_invalid_field() {
        assert_eq!(validate(&form(), "title", None, Utc::now()), Ok(None));
        let invalid = PostForm {
            title: "a".repeat(256),
            preview: "é".repeat(513),
            body: "a".repeat(65_536),
            ..PostForm::default()
        };
        let errors = validate(&invalid, "bad/slug", None, Utc::now())
            .err()
            .unwrap_or_default();
        assert!(errors.title.is_some() && errors.slug.is_some());
        assert!(errors.preview.is_some() && errors.body.is_some());

        let errors = validate(&PostForm::default(), "", None, Utc::now())
            .err()
            .unwrap_or_default();
        assert!(errors.title.is_some() && errors.body.is_some() && errors.slug.is_none());
    }
}
