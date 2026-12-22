//! Published post queries.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::{PgPool, query, query_as, query_scalar};

use crate::Result;

/// A name and slug for linking to an author or tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub name: String,
    pub slug: String,
}

/// A published post with its authors in byline order and its tags by name.
pub struct Post {
    pub title: String,
    pub slug: String,
    /// The full Markdown body, or only the preview when listing posts.
    pub content: String,
    pub published_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
    pub authors: Vec<Reference>,
    pub tags: Vec<Reference>,
}

struct PostRow {
    id: i64,
    title: String,
    slug: String,
    content: String,
    published_at: DateTime<Utc>,
    updated_at: Option<DateTime<Utc>>,
}

/// Count published posts.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn count_posts(pool: &PgPool) -> Result<i64> {
    Ok(
        query_scalar!(r#"SELECT COUNT(*) AS "count!" FROM posts WHERE published_at <= NOW()"#)
            .fetch_one(pool)
            .await?,
    )
}

/// Get a published post by slug.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails.
pub async fn get_post(pool: &PgPool, slug: &str) -> Result<Option<Post>> {
    let rows = query_as!(
        PostRow,
        r#"SELECT id, title, slug, body AS content, published_at AS "published_at!", updated_at
           FROM posts
           WHERE slug = $1 AND published_at <= NOW()"#,
        slug,
    )
    .fetch_all(pool)
    .await?;
    Ok(with_references(pool, rows).await?.pop())
}

/// List published posts, newest first, optionally limited to one tag.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails.
pub async fn list_posts(
    pool: &PgPool,
    tag_slug: Option<&str>,
    limit: i64,
    offset: i64,
) -> Result<Vec<Post>> {
    let rows = query_as!(
        PostRow,
        r#"SELECT p.id, p.title, p.slug, COALESCE(p.preview, '') AS "content!",
                  p.published_at AS "published_at!", p.updated_at
           FROM posts p
           WHERE p.published_at <= NOW()
             AND ($1::TEXT IS NULL OR EXISTS (
                 SELECT 1 FROM post_tags pt
                 JOIN tags t ON t.id = pt.tag_id
                 WHERE pt.post_id = p.id AND t.slug = $1
             ))
           ORDER BY p.published_at DESC, p.id
           LIMIT $2 OFFSET $3"#,
        tag_slug,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;
    with_references(pool, rows).await
}

async fn with_references(pool: &PgPool, rows: Vec<PostRow>) -> Result<Vec<Post>> {
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();

    let mut authors: HashMap<i64, Vec<Reference>> = HashMap::new();
    for row in query!(
        "SELECT pa.post_id, a.name, a.slug
         FROM post_authors pa
         JOIN authors a ON a.id = pa.author_id
         WHERE pa.post_id = ANY($1)
         ORDER BY pa.position",
        &ids,
    )
    .fetch_all(pool)
    .await?
    {
        authors.entry(row.post_id).or_default().push(Reference {
            name: row.name,
            slug: row.slug,
        });
    }

    let mut tags: HashMap<i64, Vec<Reference>> = HashMap::new();
    for row in query!(
        "SELECT pt.post_id, t.name, t.slug
         FROM post_tags pt
         JOIN tags t ON t.id = pt.tag_id
         WHERE pt.post_id = ANY($1)
         ORDER BY t.name",
        &ids,
    )
    .fetch_all(pool)
    .await?
    {
        tags.entry(row.post_id).or_default().push(Reference {
            name: row.name,
            slug: row.slug,
        });
    }

    Ok(rows
        .into_iter()
        .map(|row| Post {
            authors: authors.remove(&row.id).unwrap_or_default(),
            tags: tags.remove(&row.id).unwrap_or_default(),
            title: row.title,
            slug: row.slug,
            content: row.content,
            published_at: row.published_at,
            updated_at: row.updated_at,
        })
        .collect())
}
