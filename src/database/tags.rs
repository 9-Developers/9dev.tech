//! Tag queries.

use sqlx::{PgPool, query, query_as};

use crate::Result;

/// A tag and the number of published posts that use it.
pub struct TagCount {
    pub name: String,
    pub slug: String,
    pub count: i64,
}

/// Get a tag by slug, including tags without published posts.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_tag(pool: &PgPool, slug: &str) -> Result<Option<TagCount>> {
    Ok(query_as!(
        TagCount,
        r#"SELECT t.name, t.slug, COUNT(p.id) AS "count!"
           FROM tags t
           LEFT JOIN post_tags pt ON pt.tag_id = t.id
           LEFT JOIN posts p ON p.id = pt.post_id AND p.published_at <= NOW()
           WHERE t.slug = $1
           GROUP BY t.id"#,
        slug,
    )
    .fetch_optional(pool)
    .await?)
}

/// List tags that have published posts, by name.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn list_tags(pool: &PgPool) -> Result<Vec<TagCount>> {
    Ok(query_as!(
        TagCount,
        r#"SELECT t.name, t.slug, COUNT(*) AS "count!"
           FROM tags t
           JOIN post_tags pt ON pt.tag_id = t.id
           JOIN posts p ON p.id = pt.post_id AND p.published_at <= NOW()
           GROUP BY t.id
           ORDER BY t.name"#,
    )
    .fetch_all(pool)
    .await?)
}

/// A tag and the number of posts that use it, including unpublished ones.
pub struct StoredTag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub count: i64,
}

/// List every tag by name.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn list_all_tags(pool: &PgPool) -> Result<Vec<StoredTag>> {
    Ok(query_as!(
        StoredTag,
        r#"SELECT t.id, t.name, t.slug, COUNT(pt.post_id) AS "count!"
           FROM tags t
           LEFT JOIN post_tags pt ON pt.tag_id = t.id
           GROUP BY t.id
           ORDER BY t.name"#,
    )
    .fetch_all(pool)
    .await?)
}

/// Create a tag.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails, including when the name or slug is taken.
pub async fn create_tag(pool: &PgPool, name: &str, slug: &str) -> Result<()> {
    query!("INSERT INTO tags (name, slug) VALUES ($1, $2)", name, slug)
        .execute(pool)
        .await?;
    Ok(())
}

/// Rename a tag. Returns false if there is no such tag.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails, including when the name or slug is taken.
pub async fn update_tag(pool: &PgPool, id: i64, name: &str, slug: &str) -> Result<bool> {
    let result = query!(
        "UPDATE tags SET name = $2, slug = $3 WHERE id = $1",
        id,
        name,
        slug,
    )
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// Delete a tag and remove it from its posts.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn delete_tag(pool: &PgPool, id: i64) -> Result<()> {
    query!("DELETE FROM tags WHERE id = $1", id)
        .execute(pool)
        .await?;
    Ok(())
}
