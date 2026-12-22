//! Route tests against isolated `PostgreSQL` databases.

use std::sync::Arc;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    AppState,
    auth::{AuthConfig, AuthSecurity},
    login_csrf, routes,
};

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

/// The app as one server would run it. Apps with the same pool act as replicas.
pub async fn app(pool: &PgPool) -> crate::Result<Router> {
    Ok(routes(AppState {
        db_pool: pool.clone(),
        auth_security: Arc::new(AuthSecurity::new(AuthConfig::for_tests())),
        login_csrf_key: login_csrf::load_key(pool).await?,
        allowed_origins: vec!["http://localhost".to_owned()],
    }))
}

async fn get(
    pool: &PgPool,
    path: &str,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let response = app(pool)
        .await?
        .oneshot(Request::get(path).body(Body::empty())?)
        .await?;
    assert!(
        !response.headers().contains_key(header::SET_COOKIE),
        "public pages set no cookies: {path}"
    );
    assert!(
        response
            .headers()
            .contains_key(header::CONTENT_SECURITY_POLICY),
        "{path}"
    );
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, String::from_utf8_lossy(&body).into_owned()))
}

/// Two authors, a tag, ten published posts, a draft and a scheduled post.
async fn seed(pool: &PgPool) -> sqlx::Result<()> {
    sqlx::raw_sql(
        "INSERT INTO authors (name, slug, about, picture) VALUES
             ('Zoe & Co', 'zoe', '**Hi** <script>alert(1)</script>', 'ryan-porterfield.webp'),
             ('Adam', 'adam', 'Hello', 'missing.webp');
         INSERT INTO author_links (author_id, position, icon, url, label)
         SELECT id, link.* FROM authors, (VALUES
             (2, 'signal', NULL, 'zoe.01'),
             (1, 'mastodon', 'https://example.com/?a=1&b=2', NULL),
             (0, 'retired-icon', 'https://example.com/zero', NULL)
         ) AS link WHERE slug = 'zoe';
         INSERT INTO posts (title, slug, body, preview, published_at)
         SELECT 'Post ' || n, 'post-' || n, 'Body ' || n, 'Preview ' || n,
                TIMESTAMPTZ '2026-01-01 00:00:00Z' + n * INTERVAL '1 day'
         FROM generate_series(1, 10) AS n;
         INSERT INTO posts (title, slug, body, preview, published_at) VALUES
             ('Secret draft', 'draft', 'Body', 'Preview', NULL),
             ('Secret schedule', 'scheduled', 'Body', 'Preview', '2099-01-01');
         INSERT INTO tags (name, slug) VALUES ('Rust', 'rust'), ('Drafts only', 'drafts');
         INSERT INTO post_tags SELECT p.id, t.id FROM posts p, tags t
             WHERE t.slug = 'rust' AND p.slug <> 'post-1';
         INSERT INTO post_tags SELECT p.id, t.id FROM posts p, tags t
             WHERE t.slug = 'drafts' AND p.slug = 'draft';
         INSERT INTO post_authors SELECT p.id, a.id, 0 FROM posts p, authors a WHERE a.slug = 'zoe';
         INSERT INTO post_authors SELECT p.id, a.id, 1 FROM posts p, authors a
             WHERE a.slug = 'adam' AND p.slug = 'post-10';",
    )
    .execute(pool)
    .await?;
    Ok(())
}

fn position(html: &str, needle: &str) -> usize {
    html.find(needle)
        .unwrap_or_else(|| panic!("{needle:?} is missing from {html}"))
}

#[sqlx::test]
async fn every_page_renders_without_content(pool: PgPool) -> TestResult {
    for path in ["/", "/project", "/licenses", "/health"] {
        assert_eq!(get(&pool, path).await?.0, StatusCode::OK, "{path}");
    }
    for path in ["/blog", "/tag"] {
        let (status, html) = get(&pool, path).await?;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert!(html.contains("Nothing here..."), "{path}");
    }
    for path in [
        "/missing",
        "/author/missing",
        "/blog/missing",
        "/project/9craft",
        "/project/ixibot",
        "/tag/missing",
        "/blog?page=2",
        "/author/%00",
        "/blog/%00",
        "/tag/%00",
        "/blog/%FF",
    ] {
        let (status, html) = get(&pool, path).await?;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert!(html.contains("This page could not be found."), "{path}");
    }
    Ok(())
}

#[sqlx::test]
async fn trailing_slashes_redirect(pool: PgPool) -> TestResult {
    let response = app(&pool)
        .await?
        .oneshot(Request::get("/blog/?page=2").body(Body::empty())?)
        .await?;
    assert_eq!(response.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(response.headers()[header::LOCATION], "/blog?page=2");
    Ok(())
}

#[sqlx::test]
async fn project_pages_and_images_load(pool: PgPool) -> TestResult {
    for slug in ["yggdrasil", "hermod", "valorant-randomizer"] {
        let (status, html) = get(&pool, &format!("/project/{slug}")).await?;
        assert_eq!(status, StatusCode::OK, "{slug}");
        let image = html
            .split('"')
            .find(|value| value.starts_with("/static/images/project/"))
            .ok_or("no project image")?;
        assert_eq!(get(&pool, image).await?.0, StatusCode::OK, "{image}");
    }
    Ok(())
}

#[sqlx::test]
async fn blog_lists_published_posts_newest_first(pool: PgPool) -> TestResult {
    seed(&pool).await?;
    let (_, first) = get(&pool, "/blog").await?;
    assert!(position(&first, "/blog/post-10\"") < position(&first, "/blog/post-9\""));
    assert!(first.contains("Preview 3") && !first.contains("Preview 2<"));
    assert!(first.contains("href=\"/blog?page=2\"") && !first.contains("Newer posts"));
    assert!(!first.contains("Secret"));

    let (_, last) = get(&pool, "/blog?page=2").await?;
    assert!(last.contains("/blog/post-2\"") && last.contains("/blog/post-1\""));
    assert!(!last.contains("Load more") && last.contains("Newer posts"));
    assert!(!last.contains("Secret"));
    assert_eq!(get(&pool, "/blog?page=3").await?.0, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test]
async fn posts_show_authors_in_byline_order_and_drafts_are_hidden(pool: PgPool) -> TestResult {
    seed(&pool).await?;
    let (status, html) = get(&pool, "/blog/post-10").await?;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Body 10"));
    assert!(position(&html, "/author/zoe") < position(&html, "/author/adam"));
    assert!(html.contains("January 11, 2026 at 00:00 UTC"));
    for slug in ["draft", "scheduled"] {
        let (status, _) = get(&pool, &format!("/blog/{slug}")).await?;
        assert_eq!(status, StatusCode::NOT_FOUND, "{slug}");
    }
    Ok(())
}

#[sqlx::test]
async fn tags_count_and_list_only_published_posts(pool: PgPool) -> TestResult {
    seed(&pool).await?;
    let (_, cloud) = get(&pool, "/tag").await?;
    assert!(cloud.contains("Rust (9)") && !cloud.contains("Drafts only"));

    let (_, first) = get(&pool, "/tag/rust").await?;
    assert!(first.contains("href=\"/tag/rust?page=2\"") && !first.contains("Secret"));
    let (_, last) = get(&pool, "/tag/rust?page=2").await?;
    assert!(last.contains("/blog/post-2\"") && !last.contains("/blog/post-1\""));

    let (status, html) = get(&pool, "/tag/drafts").await?;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Nothing here...") && !html.contains("Secret"));
    Ok(())
}

#[sqlx::test]
async fn author_page_orders_links_and_escapes_content(pool: PgPool) -> TestResult {
    seed(&pool).await?;
    let (_, html) = get(&pool, "/author/zoe").await?;
    assert!(html.contains("<strong>Hi</strong>") && !html.contains("alert(1)"));
    assert!(html.contains("/static/images/profile/ryan-porterfield."));
    let unknown = position(&html, "https://example.com/zero");
    let mastodon = position(&html, "<span>Mastodon</span>");
    let signal = position(&html, "<span>Signal: zoe.01</span>");
    assert!(unknown < mastodon && mastodon < signal);
    assert!(!html.contains("?a=1&b=2"));

    // A picture that is not embedded is left out rather than linked.
    let (status, html) = get(&pool, "/author/adam").await?;
    assert_eq!(status, StatusCode::OK);
    assert!(!html.contains("/static/missing"));
    Ok(())
}

#[sqlx::test]
async fn authors_with_posts_cannot_be_deleted(pool: PgPool) -> TestResult {
    seed(&pool).await?;
    let result = sqlx::query("DELETE FROM authors WHERE slug = 'adam'")
        .execute(&pool)
        .await;
    assert!(result.is_err());
    Ok(())
}
