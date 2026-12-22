//! Author queries.

use sqlx::{PgPool, query, query_as};

use crate::Result;

/// An author's profile.
pub struct Author {
    pub id: i64,
    pub name: String,
    pub slug: String,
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
        "SELECT id, name, slug, about, picture FROM authors WHERE slug = $1",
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

/// Get an author by ID.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_author_by_id(pool: &PgPool, id: i64) -> Result<Option<Author>> {
    Ok(query_as!(
        Author,
        "SELECT id, name, slug, about, picture FROM authors WHERE id = $1",
        id,
    )
    .fetch_optional(pool)
    .await?)
}

/// Replace an author's profile and links. The links are stored in the given order.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails.
pub async fn update_author(
    pool: &PgPool,
    id: i64,
    name: &str,
    about: &str,
    picture: Option<&str>,
    links: &[AuthorLink],
) -> Result<()> {
    let mut transaction = pool.begin().await?;
    // This also locks the author, so that concurrent saves cannot mix their links.
    query!(
        "UPDATE authors SET name = $2, about = $3, picture = $4 WHERE id = $1",
        id,
        name,
        about,
        picture,
    )
    .execute(&mut *transaction)
    .await?;
    query!("DELETE FROM author_links WHERE author_id = $1", id)
        .execute(&mut *transaction)
        .await?;
    for (position, link) in (0_i32..).zip(links) {
        query!(
            "INSERT INTO author_links (author_id, position, icon, url, label)
             VALUES ($1, $2, $3, $4, $5)",
            id,
            position,
            link.icon,
            link.url,
            link.label,
        )
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}
