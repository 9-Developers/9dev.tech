//! Post queries for admins, including drafts and scheduled posts.

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Postgres, Transaction, query, query_as, query_scalar};

use crate::Result;

/// Which posts to list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostStatus {
    Draft,
    Published,
    Scheduled,
}

impl PostStatus {
    pub const ALL: [Self; 3] = [Self::Published, Self::Scheduled, Self::Draft];

    /// The status of a post with this publication date.
    pub fn of(published_at: Option<DateTime<Utc>>) -> Self {
        match published_at {
            None => Self::Draft,
            Some(date) if date > Utc::now() => Self::Scheduled,
            Some(_) => Self::Published,
        }
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
            Self::Scheduled => "scheduled",
        }
    }
}

/// A post in the admin's list.
pub struct PostSummary {
    pub id: i64,
    pub title: String,
    /// Author names in byline order.
    pub authors: String,
    pub published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub updated_by: Option<String>,
}

/// A stored post with everything the editor shows.
pub struct StoredPost {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub preview: Option<String>,
    /// Author names in byline order.
    pub authors: String,
    pub published_at: Option<DateTime<Utc>>,
    pub previously_published_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    pub updated_by: Option<String>,
    pub tag_ids: Vec<i64>,
}

/// Validated values to store in a post.
pub struct PostFields<'a> {
    pub title: &'a str,
    pub slug: &'a str,
    pub body: &'a str,
    pub preview: Option<&'a str>,
    pub published_at: Option<DateTime<Utc>>,
    /// Unknown tags are ignored.
    pub tag_ids: &'a [i64],
    /// When the change was made. Not stored for new posts.
    pub saved_at: DateTime<Utc>,
}

/// Count posts, optionally with one status.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn count_all_posts(pool: &PgPool, status: Option<PostStatus>) -> Result<i64> {
    Ok(query_scalar!(
        r#"SELECT COUNT(*) AS "count!" FROM posts
           WHERE $1::TEXT IS NULL OR $1 = CASE
               WHEN published_at IS NULL THEN 'draft'
               WHEN published_at > NOW() THEN 'scheduled'
               ELSE 'published'
           END"#,
        status.map(PostStatus::key),
    )
    .fetch_one(pool)
    .await?)
}

/// List posts, newest first, optionally with one status.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn list_all_posts(
    pool: &PgPool,
    status: Option<PostStatus>,
    limit: i64,
    offset: i64,
) -> Result<Vec<PostSummary>> {
    Ok(query_as!(
        PostSummary,
        r#"SELECT p.id, p.title, p.published_at, p.updated_at, u.username AS "updated_by?",
                  COALESCE((
                      SELECT STRING_AGG(a.name, ', ' ORDER BY pa.position)
                      FROM post_authors pa JOIN authors a ON a.id = pa.author_id
                      WHERE pa.post_id = p.id
                  ), '') AS "authors!"
           FROM posts p
           LEFT JOIN admin_users u ON u.id = p.updated_by
           WHERE $1::TEXT IS NULL OR $1 = CASE
               WHEN p.published_at IS NULL THEN 'draft'
               WHEN p.published_at > NOW() THEN 'scheduled'
               ELSE 'published'
           END
           ORDER BY COALESCE(p.published_at, p.created_at) DESC, p.id
           LIMIT $2 OFFSET $3"#,
        status.map(PostStatus::key),
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?)
}

/// Get a post by ID, whatever its status.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_stored_post(pool: &PgPool, id: i64) -> Result<Option<StoredPost>> {
    Ok(query_as!(
        StoredPost,
        r#"SELECT p.id, p.title, p.slug, p.body, p.preview, p.published_at,
                  p.previously_published_at, p.updated_at, u.username AS "updated_by?",
                  COALESCE((
                      SELECT STRING_AGG(a.name, ', ' ORDER BY pa.position)
                      FROM post_authors pa JOIN authors a ON a.id = pa.author_id
                      WHERE pa.post_id = p.id
                  ), '') AS "authors!",
                  ARRAY(SELECT tag_id FROM post_tags WHERE post_id = p.id) AS "tag_ids!"
           FROM posts p
           LEFT JOIN admin_users u ON u.id = p.updated_by
           WHERE p.id = $1"#,
        id,
    )
    .fetch_optional(pool)
    .await?)
}

/// Create a post by one author.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails, including when the slug is taken.
pub async fn create_post(pool: &PgPool, author_id: i64, post: &PostFields<'_>) -> Result<i64> {
    let mut transaction = pool.begin().await?;
    let id = query_scalar!(
        "INSERT INTO posts (title, slug, body, preview, published_at)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id",
        post.title,
        post.slug,
        post.body,
        post.preview,
        post.published_at,
    )
    .fetch_one(&mut *transaction)
    .await?;
    query!(
        "INSERT INTO post_authors (post_id, author_id, position) VALUES ($1, $2, 0)",
        id,
        author_id,
    )
    .execute(&mut *transaction)
    .await?;
    add_tags(&mut transaction, id, post.tag_ids).await?;
    transaction.commit().await?;
    Ok(id)
}

/// Update a post, leaving its authors unchanged.
///
/// Returns false without changing anything if the post was deleted or changed since `version`, its
/// `updated_at` when the editor loaded it.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails, including when the slug is taken.
pub async fn update_post(
    pool: &PgPool,
    id: i64,
    admin_id: i64,
    version: Option<DateTime<Utc>>,
    post: &PostFields<'_>,
) -> Result<bool> {
    let mut transaction = pool.begin().await?;
    let updated = query!(
        "UPDATE posts
         SET title = $4, slug = $5, body = $6, preview = $7, published_at = $8,
             previously_published_at = CASE
                 WHEN $8::TIMESTAMPTZ IS NULL THEN COALESCE(published_at, previously_published_at)
             END,
             updated_at = $9, updated_by = $2
         WHERE id = $1 AND updated_at IS NOT DISTINCT FROM $3",
        id,
        admin_id,
        version,
        post.title,
        post.slug,
        post.body,
        post.preview,
        post.published_at,
        post.saved_at,
    )
    .execute(&mut *transaction)
    .await?
    .rows_affected();
    if updated == 0 {
        return Ok(false);
    }
    query!("DELETE FROM post_tags WHERE post_id = $1", id)
        .execute(&mut *transaction)
        .await?;
    add_tags(&mut transaction, id, post.tag_ids).await?;
    transaction.commit().await?;
    Ok(true)
}

async fn add_tags(
    transaction: &mut Transaction<'_, Postgres>,
    post_id: i64,
    tag_ids: &[i64],
) -> Result<()> {
    query!(
        "INSERT INTO post_tags (post_id, tag_id) SELECT $1, id FROM tags WHERE id = ANY($2)",
        post_id,
        tag_ids,
    )
    .execute(&mut **transaction)
    .await?;
    Ok(())
}

/// Hide a published or scheduled post, keeping its date for [`republish_post`]. Returns its title,
/// or `None` if there is no such post.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn unpublish_post(pool: &PgPool, id: i64, admin_id: i64) -> Result<Option<String>> {
    Ok(query_scalar!(
        "UPDATE posts
         SET previously_published_at = published_at, published_at = NULL,
             updated_at = CLOCK_TIMESTAMP(), updated_by = $2
         WHERE id = $1 AND published_at IS NOT NULL
         RETURNING title",
        id,
        admin_id,
    )
    .fetch_optional(pool)
    .await?)
}

/// Restore the date an unpublished post had. Returns its title, or `None` if there is no such post
/// or it changed since `version`, its `updated_at` when the admin loaded it.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn republish_post(
    pool: &PgPool,
    id: i64,
    admin_id: i64,
    version: Option<DateTime<Utc>>,
) -> Result<Option<String>> {
    Ok(query_scalar!(
        "UPDATE posts
         SET published_at = previously_published_at, previously_published_at = NULL,
             updated_at = CLOCK_TIMESTAMP(), updated_by = $2
         WHERE id = $1 AND published_at IS NULL AND previously_published_at IS NOT NULL
             AND updated_at IS NOT DISTINCT FROM $3
         RETURNING title",
        id,
        admin_id,
        version,
    )
    .fetch_optional(pool)
    .await?)
}

/// Delete a post. Returns its title, or `None` if there is no such post.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn delete_post(pool: &PgPool, id: i64) -> Result<Option<String>> {
    Ok(
        query_scalar!("DELETE FROM posts WHERE id = $1 RETURNING title", id)
            .fetch_optional(pool)
            .await?,
    )
}
