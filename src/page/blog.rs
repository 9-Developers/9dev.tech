//! Blog pages.

use askama::Template;
use axum::extract::{Path, Query, State};

use super::{PAGE_SIZE, PageError, PageQuery, PageResult, Pagination, PostView, render};
use crate::{
    AppState,
    database::{count_posts, get_post, list_posts},
};

/// A paginated list of posts, shared by the blog and tag pages.
#[derive(Template)]
#[template(path = "post_list.html")]
pub(super) struct PostListPage {
    pub section: &'static str,
    pub title: String,
    pub posts: Vec<PostView>,
    pub pagination: Pagination,
}

#[derive(Template)]
#[template(path = "blog_post.html")]
struct BlogPostPage {
    section: &'static str,
    title: String,
    post: PostView,
}

/// Published posts, newest first.
///
/// # Errors
/// Returns a 404 page for unavailable pages, or a 500 page if loading or rendering fails.
pub async fn blog_index(
    State(state): State<AppState>,
    Query(query): Query<PageQuery>,
) -> PageResult {
    let count = count_posts(&state.db_pool).await?;
    let pagination = Pagination::new("/blog".to_owned(), &query, count)?;
    let posts = list_posts(&state.db_pool, None, PAGE_SIZE, pagination.offset()).await?;
    render(&PostListPage {
        section: "blog",
        title: "Blog posts".to_owned(),
        posts: posts.into_iter().map(Into::into).collect(),
        pagination,
    })
}

/// A single published post.
///
/// # Errors
/// Returns a 404 page for unknown or unpublished posts, or a 500 page if loading or
/// rendering fails.
pub async fn blog_post(State(state): State<AppState>, Path(slug): Path<String>) -> PageResult {
    let post = get_post(&state.db_pool, &slug)
        .await?
        .ok_or(PageError::NotFound)?;
    render(&BlogPostPage {
        section: "blog",
        title: post.title.clone(),
        post: post.into(),
    })
}
