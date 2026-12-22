//! Author queries.

use sqlx::{PgPool, query_as};

use crate::Result;

/// An author's profile.
pub struct Author {
    pub id: i64,
    pub name: String,
    pub about: String,
    pub picture: Option<String>,
}

/// A contact or social link on an author's profile.
pub struct AuthorLink {
    pub icon: String,
    pub url: Option<String>,
    pub label: Option<String>,
}

/// Get an author by slug.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_author(pool: &PgPool, slug: &str) -> Result<Option<Author>> {
    Ok(query_as!(
        Author,
        "SELECT id, name, about, picture FROM authors WHERE slug = $1",
        slug,
    )
    .fetch_optional(pool)
    .await?)
}

/// List an author's links in display order.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn list_author_links(pool: &PgPool, author_id: i64) -> Result<Vec<AuthorLink>> {
    Ok(query_as!(
        AuthorLink,
        "SELECT icon, url, label FROM author_links WHERE author_id = $1 ORDER BY position",
        author_id,
    )
    .fetch_all(pool)
    .await?)
}
