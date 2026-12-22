//! Page route handlers.

use askama::Template;
use axum::{
    extract::{FromRequestParts, Path},
    http::request::Parts,
    response::Html,
};
use chrono::{DateTime, SecondsFormat, TimeDelta, Utc};
use pulldown_cmark::{Parser, html};
use serde::Deserialize;

use crate::database::{Post, Reference};

pub use admin::*;
pub use author::*;
pub use blog::*;
pub use error::*;
pub use home::*;
pub use project::*;
pub use tag::*;

mod admin;
mod author;
mod blog;
mod error;
mod home;
mod project;
mod tag;
pub mod validation;

const PAGE_SIZE: i64 = 8;

type PageResult = Result<Html<String>, PageError>;

fn render(template: &impl Template) -> PageResult {
    Ok(Html(template.render()?))
}

/// Render Markdown, which may contain HTML, to sanitized HTML.
fn render_markdown(text: &str) -> String {
    let mut output = String::new();
    html::push_html(&mut output, Parser::new(text));
    ammonia::clean(&output)
}

/// A `{slug}` path parameter that is valid `PostgreSQL` text. Anything else is not found.
pub struct Slug(String);

impl<S: Send + Sync> FromRequestParts<S> for Slug {
    type Rejection = PageError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        match Path::<String>::from_request_parts(parts, state).await {
            Ok(Path(slug)) if !slug.contains('\0') => Ok(Self(slug)),
            _ => Err(PageError::NotFound),
        }
    }
}

#[derive(Deserialize)]
pub struct PageQuery {
    page: Option<String>,
}

/// Position in a paginated post list.
struct Pagination {
    path: String,
    current: i64,
    total: i64,
}

impl Pagination {
    /// Invalid and out-of-range pages are not found. Empty lists have one page.
    fn new(path: String, query: &PageQuery, posts: i64) -> Result<Self, PageError> {
        let current = match query.page.as_deref() {
            None => 1,
            Some(page) => page
                .parse::<u32>()
                .map(i64::from)
                .map_err(|_| PageError::NotFound)?,
        };
        let total = ((posts + PAGE_SIZE - 1) / PAGE_SIZE).max(1);
        if (1..=total).contains(&current) {
            Ok(Self {
                path,
                current,
                total,
            })
        } else {
            Err(PageError::NotFound)
        }
    }

    const fn offset(&self) -> i64 {
        (self.current - 1) * PAGE_SIZE
    }
}

struct DateView {
    machine: String,
    human: String,
}

impl From<DateTime<Utc>> for DateView {
    fn from(date: DateTime<Utc>) -> Self {
        Self {
            machine: date.to_rfc3339_opts(SecondsFormat::Secs, true),
            human: date.format("%B %-d, %Y at %H:%M UTC").to_string(),
        }
    }
}

struct PostView {
    title: String,
    slug: String,
    html: String,
    published: DateView,
    updated: Option<DateView>,
    authors: Vec<Reference>,
    tags: Vec<Reference>,
}

impl From<Post> for PostView {
    fn from(post: Post) -> Self {
        Self {
            title: post.title,
            slug: post.slug,
            html: render_markdown(&post.content),
            published: post.published_at.into(),
            updated: post
                .updated_at
                // Ignore edits to a draft, including the one that published it.
                .filter(|updated| *updated - post.published_at >= TimeDelta::minutes(1))
                .map(Into::into),
            authors: post.authors,
            tags: post.tags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_rejects_invalid_and_missing_pages() {
        let page = |page: Option<&str>, posts| {
            let query = PageQuery {
                page: page.map(ToOwned::to_owned),
            };
            Pagination::new("/blog".to_owned(), &query, posts)
                .ok()
                .map(|p| (p.current, p.total, p.offset()))
        };
        assert_eq!(page(None, 0), Some((1, 1, 0)));
        assert_eq!(page(Some("1"), 8), Some((1, 1, 0)));
        assert_eq!(page(Some("2"), 9), Some((2, 2, 8)));
        for value in ["", "0", "-1", "abc", "3", "4294967296"] {
            assert_eq!(page(Some(value), 9), None, "{value}");
        }
    }

    #[test]
    fn markdown_keeps_safe_html_and_removes_scripts() {
        let html = render_markdown(
            "**bold** <em>raw</em>\n\n<script>alert(1)</script>\n\n[x](javascript:alert(1))",
        );
        assert!(html.contains("<strong>bold</strong> <em>raw</em>"));
        assert!(!html.contains("script"), "{html}");
    }
}
