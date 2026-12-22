//! Tag pages.

use askama::Template;
use axum::extract::{Path, Query, State};

use super::{PAGE_SIZE, PageError, PageQuery, PageResult, Pagination, blog::PostListPage, render};
use crate::{
    AppState,
    database::{TagCount, get_tag, list_posts, list_tags},
};

const COLORS: [&str; 12] = [
    "text-ctp-pink",
    "text-ctp-mauve",
    "text-ctp-red",
    "text-ctp-maroon",
    "text-ctp-peach",
    "text-ctp-yellow",
    "text-ctp-green",
    "text-ctp-teal",
    "text-ctp-sky",
    "text-ctp-sapphire",
    "text-ctp-blue",
    "text-ctp-lavender",
];

#[derive(Template)]
#[template(path = "tag_index.html")]
struct TagIndexPage {
    section: &'static str,
    title: &'static str,
    tags: Vec<TagView>,
}

struct TagView {
    tag: TagCount,
    color: &'static str,
    size: &'static str,
}

/// Tag cloud.
///
/// # Errors
/// Returns a 500 page if loading or rendering fails.
pub async fn tag_index(State(state): State<AppState>) -> PageResult {
    let tags = list_tags(&state.db_pool).await?;
    let max = tags.iter().map(|tag| tag.count).max().unwrap_or(0);
    render(&TagIndexPage {
        section: "blog",
        title: "Tags",
        tags: tags
            .into_iter()
            .zip(COLORS.into_iter().cycle())
            .map(|(tag, color)| TagView {
                size: size_class(tag.count, max),
                tag,
                color,
            })
            .collect(),
    })
}

/// Published posts with a tag, newest first.
///
/// # Errors
/// Returns a 404 page for unknown tags and unavailable pages, or a 500 page if loading or
/// rendering fails.
pub async fn tag_posts(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<PageQuery>,
) -> PageResult {
    let tag = get_tag(&state.db_pool, &slug)
        .await?
        .ok_or(PageError::NotFound)?;
    let pagination = Pagination::new(format!("/tag/{}", tag.slug), &query, tag.count)?;
    let posts = list_posts(
        &state.db_pool,
        Some(&tag.slug),
        PAGE_SIZE,
        pagination.offset(),
    )
    .await?;
    render(&PostListPage {
        section: "blog",
        title: format!("Tag: {}", tag.name),
        posts: posts.into_iter().map(Into::into).collect(),
        pagination,
    })
}

/// Scale a tag by its share of the most-used tag's count.
const fn size_class(count: i64, max: i64) -> &'static str {
    let percent = if max == 0 { 0 } else { count * 100 / max };
    match percent {
        95.. => "text-5xl",
        75.. => "text-4xl",
        50.. => "text-3xl",
        25.. => "text-xl",
        _ => "text-base",
    }
}

#[cfg(test)]
mod tests {
    use super::size_class;

    #[test]
    fn tags_scale_with_their_share_of_the_largest_count() {
        let sizes = [100, 95, 94, 75, 50, 25, 24, 1].map(|count| size_class(count, 100));
        assert_eq!(
            sizes,
            [
                "text-5xl",
                "text-5xl",
                "text-4xl",
                "text-4xl",
                "text-3xl",
                "text-xl",
                "text-base",
                "text-base",
            ]
        );
        assert_eq!(size_class(0, 0), "text-base");
    }
}
