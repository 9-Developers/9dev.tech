//! Admin account queries.

use std::fmt::{Debug, Formatter};

use axum_login::AuthUser;
use sqlx::{PgPool, query, query_as, query_scalar};

use crate::Result;

/// An admin account. Every admin is also an author.
#[derive(Clone)]
pub struct Admin {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub author_id: i64,
}

impl Debug for Admin {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Admin")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl AuthUser for Admin {
    type Id = i64;

    fn id(&self) -> i64 {
        self.id
    }

    /// Changing the password ends existing sessions.
    fn session_auth_hash(&self) -> &[u8] {
        self.password_hash.as_bytes()
    }
}

/// Get an admin by ID.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_admin(pool: &PgPool, id: i64) -> Result<Option<Admin>> {
    Ok(query_as!(
        Admin,
        "SELECT id, username, password_hash, author_id FROM admin_users WHERE id = $1",
        id,
    )
    .fetch_optional(pool)
    .await?)
}

/// Get an admin by exact username.
///
/// # Errors
/// Returns [`crate::Error::Database`] if the query fails.
pub async fn get_admin_by_username(pool: &PgPool, username: &str) -> Result<Option<Admin>> {
    // PostgreSQL text cannot contain NUL, so no account can match.
    if username.contains('\0') {
        return Ok(None);
    }
    Ok(query_as!(
        Admin,
        "SELECT id, username, password_hash, author_id FROM admin_users WHERE username = $1",
        username,
    )
    .fetch_optional(pool)
    .await?)
}

/// Create an admin for the author with this slug, creating the author too if there is none.
///
/// # Errors
/// Returns [`crate::Error::Database`] if a query fails. The username and the author can each belong
/// to only one admin.
pub async fn create_admin(
    pool: &PgPool,
    username: &str,
    password_hash: &str,
    author_slug: &str,
    author_name: &str,
) -> Result<i64> {
    let mut transaction = pool.begin().await?;
    query!(
        "INSERT INTO authors (name, slug, about) VALUES ($1, $2, '') ON CONFLICT (slug) DO NOTHING",
        author_name,
        author_slug,
    )
    .execute(&mut *transaction)
    .await?;
    let id = query_scalar!(
        "INSERT INTO admin_users (username, password_hash, author_id)
         SELECT $1, $2, id FROM authors WHERE slug = $3
         RETURNING id",
        username,
        password_hash,
        author_slug,
    )
    .fetch_one(&mut *transaction)
    .await?;
    transaction.commit().await?;
    Ok(id)
}
