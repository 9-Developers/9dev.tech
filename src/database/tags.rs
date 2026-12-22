//! Tag queries.

use sqlx::{PgPool, query_as};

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
