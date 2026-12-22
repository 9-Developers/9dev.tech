//! Admin route tests against isolated `PostgreSQL` databases.

use std::{fmt::Write, net::SocketAddr};

use axum::{
    Router,
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{HeaderMap, Request, StatusCode, header},
};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    admin_cli::hash_password,
    database::create_admin,
    integration_tests::{TestResult, app},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const PASSWORD: &str = "test-password";

struct Reply {
    status: StatusCode,
    headers: HeaderMap,
    html: String,
}

impl Reply {
    fn location(&self) -> &str {
        self.headers
            .get(header::LOCATION)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }

    /// Cookies set by this response, as a browser would send them back.
    fn cookies(&self) -> String {
        self.headers
            .get_all(header::SET_COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok()?.split(';').next())
            .filter(|cookie| !cookie.ends_with('='))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn token(&self) -> &str {
        self.html
            .split("name=\"csrf_token\" value=\"")
            .nth(1)
            .and_then(|part| part.split('"').next())
            .unwrap_or_default()
    }
}

/// A browser at one address, signed in or not.
struct Browser {
    app: Router,
    address: &'static str,
    cookies: String,
    token: String,
}

impl Browser {
    /// Open the login page.
    async fn open(app: Router) -> Result<Self> {
        let mut browser = Self {
            app,
            address: "127.0.0.1:4321",
            cookies: String::new(),
            token: String::new(),
        };
        let page = browser.get("/login").await?;
        assert_eq!(page.status, StatusCode::OK);
        browser.cookies = page.cookies();
        page.token().clone_into(&mut browser.token);
        Ok(browser)
    }

    /// Sign in and load the session's token.
    async fn sign_in(app: Router, username: &str) -> Result<Self> {
        let mut browser = Self::open(app).await?;
        let reply = browser.log_in(username, PASSWORD).await?;
        assert_eq!(reply.status, StatusCode::SEE_OTHER);
        browser.cookies = reply.cookies();
        let page = browser.get("/admin/tags").await?;
        assert_eq!(page.status, StatusCode::OK);
        assert_ne!(page.token(), browser.token, "login replaces the token");
        page.token().clone_into(&mut browser.token);
        Ok(browser)
    }

    async fn log_in(&self, username: &str, password: &str) -> Result<Reply> {
        self.post("/login", &[("username", username), ("password", password)])
            .await
    }

    async fn get(&self, path: &str) -> Result<Reply> {
        self.send(Request::get(path).body(Body::empty())?).await
    }

    /// Submit a form with this browser's token.
    async fn post(&self, path: &str, fields: &[(&str, &str)]) -> Result<Reply> {
        let body = fields
            .iter()
            .chain(&[("csrf_token", self.token.as_str())])
            .map(|(name, value)| format!("{name}={}", encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        let request = Request::post(path)
            .header(header::ORIGIN, "http://localhost")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(body))?;
        self.send(request).await
    }

    async fn send(&self, mut request: Request<Body>) -> Result<Reply> {
        request
            .headers_mut()
            .insert(header::COOKIE, self.cookies.parse()?);
        request
            .extensions_mut()
            .insert(ConnectInfo(self.address.parse::<SocketAddr>()?));
        let response = self.app.clone().oneshot(request).await?;
        assert!(
            response
                .headers()
                .contains_key(header::CONTENT_SECURITY_POLICY)
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL),
            Some(&header::HeaderValue::from_static("no-store, private"))
        );
        let (parts, body) = response.into_parts();
        Ok(Reply {
            status: parts.status,
            headers: parts.headers,
            html: String::from_utf8(to_bytes(body, usize::MAX).await?.to_vec())?,
        })
    }
}

fn encode(value: &str) -> String {
    value.bytes().fold(String::new(), |mut encoded, byte| {
        let _ = write!(encoded, "%{byte:02X}");
        encoded
    })
}

/// Admins `ann` and `bob`, each with an author.
async fn add_admins(pool: &PgPool) -> Result<()> {
    let hash = hash_password(PASSWORD)?;
    create_admin(pool, "ann", &hash, "ann", "Ann Author").await?;
    create_admin(pool, "bob", &hash, "bob", "Bob Author").await?;
    Ok(())
}

async fn session_count(pool: &PgPool) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COUNT(*) FROM tower_sessions")
        .fetch_one(pool)
        .await
}

/// The post's author slugs in byline order.
async fn byline(pool: &PgPool, slug: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT a.slug FROM posts p JOIN post_authors pa ON pa.post_id = p.id
         JOIN authors a ON a.id = pa.author_id WHERE p.slug = $1 ORDER BY pa.position",
    )
    .bind(slug)
    .fetch_all(pool)
    .await
}

async fn post_id(pool: &PgPool, slug: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT id FROM posts WHERE slug = $1")
        .bind(slug)
        .fetch_one(pool)
        .await
}

async fn public_status(app: &Router, path: &str) -> Result<StatusCode> {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty())?)
        .await?;
    Ok(response.status())
}

/// The hidden version field of a post's editor.
async fn version(browser: &Browser, id: i64) -> Result<String> {
    let page = browser.get(&format!("/admin/posts/{id}/edit")).await?;
    assert_eq!(page.status, StatusCode::OK);
    Ok(page
        .html
        .split("name=\"version\" value=\"")
        .nth(1)
        .and_then(|part| part.split('"').next())
        .ok_or("no version field")?
        .to_owned())
}

#[sqlx::test]
async fn admin_routes_require_login_a_token_and_an_allowed_origin(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let app = app(&pool).await?;
    let visitor = Browser::open(app.clone()).await?;
    let page = visitor.get("/admin/posts?status=draft").await?;
    assert_eq!(page.status, StatusCode::SEE_OTHER);
    assert_eq!(
        page.location(),
        "/login?next=%2Fadmin%2Fposts%3Fstatus%3Ddraft"
    );

    let preview = Request::post("/admin/preview/body")
        .header(header::ORIGIN, "http://localhost")
        .header("HX-Request", "true")
        .body(Body::empty())?;
    let reply = visitor.send(preview).await?;
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert!(reply.html.contains("Your session ended."));

    let mut admin = Browser::sign_in(app, "ann").await?;
    let posts = [
        "/admin/logout",
        "/admin/posts",
        "/admin/posts/1",
        "/admin/posts/1/delete",
        "/admin/posts/1/republish",
        "/admin/posts/1/unpublish",
        "/admin/profile",
        "/admin/tags",
        "/admin/tags/1",
        "/admin/tags/1/delete",
    ];
    for path in posts.into_iter().chain(["/admin/preview/body"]) {
        let reply = visitor.post(path, &[]).await?;
        assert_eq!(reply.status, StatusCode::SEE_OTHER, "{path}");
        assert!(reply.location().starts_with("/login"), "{path}");

        let foreign = Request::post(path)
            .header(header::ORIGIN, "https://evil.example")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(format!("csrf_token={}", admin.token)))?;
        assert_eq!(
            admin.send(foreign).await?.status,
            StatusCode::FORBIDDEN,
            "{path}"
        );
    }

    sqlx::raw_sql("INSERT INTO posts (id, title, slug, body, published_at) VALUES (1, 'Kept', 'kept', 'B', '2026-01-01')")
        .execute(&pool)
        .await?;
    let token = std::mem::replace(&mut admin.token, "wrong".to_owned());
    for path in posts {
        let fields = [
            ("name", "Changed"),
            ("title", "Changed"),
            ("body", "B"),
            ("version", ""),
        ];
        let reply = admin.post(path, &fields).await?;
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{path}");
    }
    admin.token = token;
    let kept: String = sqlx::query_scalar(
        "SELECT title FROM posts WHERE published_at IS NOT NULL AND updated_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(kept, "Kept");
    assert_eq!(admin.get("/admin/posts").await?.status, StatusCode::OK);
    Ok(())
}

#[sqlx::test]
async fn sessions_start_at_login_and_end_at_logout_on_every_replica(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let (first, second) = (app(&pool).await?, app(&pool).await?);
    let mut visitor = Browser::open(first.clone()).await?;
    assert_eq!(
        visitor.log_in("ann", "wrong").await?.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        visitor.log_in("nobody\0", PASSWORD).await?.status,
        StatusCode::UNAUTHORIZED
    );
    visitor.token = "tampered".to_owned();
    assert_eq!(
        visitor.log_in("ann", PASSWORD).await?.status,
        StatusCode::FORBIDDEN
    );
    assert_eq!(session_count(&pool).await?, 0);

    let mut admin = Browser::sign_in(first.clone(), "ann").await?;
    assert_eq!(session_count(&pool).await?, 1);
    admin.app = second;
    let reply = admin.post("/admin/logout", &[]).await?;
    assert_eq!(
        (reply.status, reply.location()),
        (StatusCode::SEE_OTHER, "/")
    );
    assert_eq!(session_count(&pool).await?, 0);
    admin.app = first;
    assert_eq!(
        admin.get("/admin/posts").await?.status,
        StatusCode::SEE_OTHER
    );
    Ok(())
}

#[sqlx::test]
async fn changing_a_password_ends_sessions(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let admin = Browser::sign_in(app(&pool).await?, "ann").await?;
    sqlx::query("UPDATE admin_users SET password_hash = $1 WHERE username = 'ann'")
        .bind(hash_password("new-password")?)
        .execute(&pool)
        .await?;
    assert_eq!(
        admin.get("/admin/posts").await?.status,
        StatusCode::SEE_OTHER
    );
    Ok(())
}

#[sqlx::test]
async fn account_limits_survive_restarts_without_blocking_other_clients(
    pool: PgPool,
) -> TestResult {
    add_admins(&pool).await?;
    let mut browser = Browser::open(app(&pool).await?).await?;
    for _ in 0..5 {
        assert_eq!(
            browser.log_in("ann", "wrong").await?.status,
            StatusCode::UNAUTHORIZED
        );
    }
    browser.app = app(&pool).await?;
    assert_eq!(
        browser.log_in("ann", PASSWORD).await?.status,
        StatusCode::UNAUTHORIZED
    );
    browser.address = "127.0.0.2:4321";
    assert_eq!(
        browser.log_in("ann", PASSWORD).await?.status,
        StatusCode::SEE_OTHER
    );
    Ok(())
}

#[sqlx::test]
async fn login_fails_closed_without_rate_limits(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let browser = Browser::open(app(&pool).await?).await?;
    sqlx::raw_sql("ALTER TABLE login_rate_limits RENAME TO unavailable")
        .execute(&pool)
        .await?;
    assert_eq!(
        browser.log_in("ann", PASSWORD).await?.status,
        StatusCode::INTERNAL_SERVER_ERROR
    );
    assert_eq!(session_count(&pool).await?, 0);
    Ok(())
}

#[sqlx::test]
async fn new_posts_always_belong_to_the_signed_in_admin(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    let bob_author: i64 = sqlx::query_scalar("SELECT id FROM authors WHERE slug = 'bob'")
        .fetch_one(&pool)
        .await?;
    let bob_author = bob_author.to_string();
    let reply = ann
        .post(
            "/admin/posts",
            &[
                ("title", "Hello, World"),
                ("body", "**Body**"),
                ("author", "bob"),
                ("author_id", &bob_author),
                ("author_ids", &bob_author),
                ("publish_now", "1"),
            ],
        )
        .await?;
    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    assert_eq!(byline(&pool, "hello-world").await?, ["ann"]);
    assert_eq!(
        public_status(&ann.app, "/blog/hello-world").await?,
        StatusCode::OK
    );
    Ok(())
}

#[sqlx::test]
async fn any_admin_can_edit_without_changing_the_byline(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    sqlx::raw_sql(
        "INSERT INTO tags (id, name, slug) OVERRIDING SYSTEM VALUE VALUES (7, 'Rust', 'rust'), (8, 'Web', 'web')",
    )
    .execute(&pool)
    .await?;
    let app = app(&pool).await?;
    let ann = Browser::sign_in(app.clone(), "ann").await?;
    let bob = Browser::sign_in(app.clone(), "bob").await?;
    let fields = [
        ("title", "Post"),
        ("body", "Body"),
        ("tag_ids", "7"),
        ("tag_ids", "8"),
        ("tag_ids", "999"),
    ];
    ann.post("/admin/posts", &fields).await?;
    let id = post_id(&pool, "post").await?;
    let tags: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM post_tags")
        .fetch_one(&pool)
        .await?;
    assert_eq!(tags, 2);

    let path = format!("/admin/posts/{id}");
    let old_version = version(&ann, id).await?;
    let edit = [
        ("title", "Edited"),
        ("slug", "post"),
        ("body", "Body"),
        ("tag_ids", "8"),
        ("version", old_version.as_str()),
    ];
    assert_eq!(bob.post(&path, &edit).await?.status, StatusCode::SEE_OTHER);
    assert_eq!(byline(&pool, "post").await?, ["ann"]);
    let list = ann.get("/admin/posts?status=draft").await?.html;
    assert!(list.contains("Edited") && list.contains("Ann Author") && list.contains("by bob"));

    // Ann still has the version from before Bob's edit.
    let stale = [
        ("title", "Lost update"),
        ("slug", "post"),
        ("body", "Body"),
        ("version", old_version.as_str()),
    ];
    let reply = ann.post(&path, &stale).await?;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert!(reply.html.contains("bob changed this post") && reply.html.contains("Lost update"));
    let title: String = sqlx::query_scalar("SELECT title FROM posts")
        .fetch_one(&pool)
        .await?;
    assert_eq!(title, "Edited");
    Ok(())
}

#[sqlx::test]
async fn publishing_a_draft_does_not_mark_it_as_updated(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    ann.post("/admin/posts", &[("title", "Post"), ("body", "Body")])
        .await?;
    let id = post_id(&pool, "post").await?;
    let version = version(&ann, id).await?;
    let publish = [
        ("title", "Post"),
        ("body", "Body"),
        ("publish_now", "1"),
        ("version", &version),
    ];
    ann.post(&format!("/admin/posts/{id}"), &publish).await?;
    let public_page = || Request::get("/blog/post").body(Body::empty());
    let response = ann.app.clone().oneshot(public_page()?).await?;
    let html = to_bytes(response.into_body(), usize::MAX).await?;
    assert!(!String::from_utf8_lossy(&html).contains("Updated on:"));

    let version = self::version(&ann, id).await?;
    let date: String = sqlx::query_scalar(
        "SELECT TO_CHAR(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI') FROM posts",
    )
    .fetch_one(&pool)
    .await?;
    let edit = [
        ("title", "Post"),
        ("body", "Fixed"),
        ("published_at", &date),
        ("version", &version),
    ];
    ann.post(&format!("/admin/posts/{id}"), &edit).await?;
    let response = ann.app.clone().oneshot(public_page()?).await?;
    let html = to_bytes(response.into_body(), usize::MAX).await?;
    assert!(String::from_utf8_lossy(&html).contains("Updated on:"));
    Ok(())
}

#[sqlx::test]
async fn unpublishing_hides_a_post_and_can_be_undone(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let app = app(&pool).await?;
    let ann = Browser::sign_in(app.clone(), "ann").await?;
    let bob = Browser::sign_in(app.clone(), "bob").await?;
    let fields = [
        ("title", "Post"),
        ("body", "Body"),
        ("published_at", "2026-02-03T04:05"),
    ];
    ann.post("/admin/posts", &fields).await?;
    let path = format!("/admin/posts/{}", post_id(&pool, "post").await?);
    assert_eq!(public_status(&app, "/blog/post").await?, StatusCode::OK);

    let unpublish = format!("{path}/unpublish");
    assert_eq!(
        bob.post(&unpublish, &[]).await?.status,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        public_status(&app, "/blog/post").await?,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        bob.post(&unpublish, &[]).await?.status,
        StatusCode::NOT_FOUND
    );

    // Editing the hidden post keeps the date that can be restored.
    let version = version(&bob, post_id(&pool, "post").await?).await?;
    let edit = [("title", "Post"), ("body", "Fixed"), ("version", &version)];
    assert_eq!(bob.post(&path, &edit).await?.status, StatusCode::SEE_OTHER);
    let republish = format!("{path}/republish");
    let stale = ann.post(&republish, &[("version", &version)]).await?;
    assert_eq!(stale.status, StatusCode::CONFLICT);
    assert!(stale.html.contains("bob changed this post"));
    let version = self::version(&ann, post_id(&pool, "post").await?).await?;
    assert_eq!(
        ann.post(&republish, &[("version", &version)]).await?.status,
        StatusCode::SEE_OTHER
    );
    let date: String = sqlx::query_scalar(
        "SELECT TO_CHAR(published_at AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI') FROM posts",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(date, "2026-02-03 04:05");

    assert_eq!(
        bob.post(&format!("{path}/delete"), &[]).await?.status,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        ann.get(&format!("{path}/edit")).await?.status,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[sqlx::test]
async fn invalid_posts_keep_their_values_and_store_nothing(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    let invalid = [
        ("title", ""),
        ("slug", "Bad slug"),
        ("body", "<b>Kept & safe"),
    ];
    let reply = ann.post("/admin/posts", &invalid).await?;
    assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(reply.html.contains("Title is required.") && reply.html.contains("Bad slug"));
    assert!(
        !reply.html.contains("<b>Kept & safe</textarea>") && reply.html.contains("Kept &#38; safe")
    );

    let post = [("title", "Post"), ("body", "Body")];
    ann.post("/admin/posts", &post).await?;
    let reply = ann.post("/admin/posts", &post).await?;
    assert_eq!(reply.status, StatusCode::CONFLICT);
    assert!(reply.html.contains("already uses the slug"));
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 1);
    Ok(())
}

#[sqlx::test]
async fn admins_change_only_their_own_profile(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    let profile = [
        ("name", "Ann Renamed"),
        ("about", "**Hi** <script>alert(1)</script>"),
        ("picture", "ryan-porterfield.webp"),
        ("author_id", "2"),
        ("slug", "bob"),
        ("link_order", "2"),
        ("link_icon", "github"),
        ("link_url", "https://github.com/ann"),
        ("link_label", ""),
        ("link_order", "1"),
        ("link_icon", "signal"),
        ("link_url", ""),
        ("link_label", "ann.01"),
        ("link_order", ""),
        ("link_icon", ""),
        ("link_url", ""),
        ("link_label", ""),
    ];
    let reply = ann.post("/admin/profile", &profile).await?;
    assert_eq!(reply.status, StatusCode::SEE_OTHER);
    let names: Vec<String> = sqlx::query_scalar("SELECT name FROM authors ORDER BY slug")
        .fetch_all(&pool)
        .await?;
    assert_eq!(names, ["Ann Renamed", "Bob Author"]);
    let icons: Vec<String> =
        sqlx::query_scalar("SELECT icon FROM author_links ORDER BY author_id, position")
            .fetch_all(&pool)
            .await?;
    assert_eq!(icons, ["signal", "github"]);

    for (picture, url) in [
        ("../secret.webp", "https://example.com"),
        ("", "javascript:alert(1)"),
    ] {
        let invalid = [
            ("name", "Changed"),
            ("picture", picture),
            ("link_order", "1"),
            ("link_icon", "website"),
            ("link_url", url),
            ("link_label", ""),
        ];
        let reply = ann.post("/admin/profile", &invalid).await?;
        assert_eq!(reply.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(reply.html.contains("role=\"alert\""));
    }
    sqlx::raw_sql("UPDATE author_links SET icon = 'retired' WHERE icon = 'github'")
        .execute(&pool)
        .await?;
    let page = ann.get("/admin/profile").await?.html;
    assert!(page.contains("value=\"website\" selected"));
    assert!(page.contains("Ann Renamed") && !page.contains("<script>alert(1)"));
    Ok(())
}

#[sqlx::test]
async fn tags_can_be_added_renamed_and_deleted(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    let created = ann.post("/admin/tags", &[("name", "Rust & C")]).await?;
    assert_eq!(created.status, StatusCode::SEE_OTHER);
    let duplicate = ann
        .post("/admin/tags", &[("name", "Other"), ("slug", "rust-c")])
        .await?;
    assert_eq!(duplicate.status, StatusCode::CONFLICT);
    assert!(duplicate.html.contains("already uses this slug") && duplicate.html.contains("Other"));
    let invalid = ann.post("/admin/tags", &[("name", " ")]).await?;
    assert_eq!(invalid.status, StatusCode::UNPROCESSABLE_ENTITY);

    let id: i64 = sqlx::query_scalar("SELECT id FROM tags WHERE slug = 'rust-c'")
        .fetch_one(&pool)
        .await?;
    let path = format!("/admin/tags/{id}");
    ann.post("/admin/tags", &[("name", "Taken")]).await?;
    let rejected = ann
        .post(&path, &[("name", "Kept name"), ("slug", "taken")])
        .await?;
    assert_eq!(rejected.status, StatusCode::CONFLICT);
    assert!(rejected.html.contains("value=\"Kept name\""));
    sqlx::raw_sql("DELETE FROM tags WHERE slug = 'taken'")
        .execute(&pool)
        .await?;
    let renamed = ann.post(&path, &[("name", "Rust"), ("slug", "")]).await?;
    assert_eq!(renamed.status, StatusCode::SEE_OTHER);
    let slug: String = sqlx::query_scalar("SELECT slug FROM tags")
        .fetch_one(&pool)
        .await?;
    assert_eq!(slug, "rust");
    ann.post(&format!("{path}/delete"), &[]).await?;
    assert_eq!(
        ann.post(&path, &[("name", "Rust")]).await?.status,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[sqlx::test]
async fn previews_are_sanitized(pool: PgPool) -> TestResult {
    add_admins(&pool).await?;
    let ann = Browser::sign_in(app(&pool).await?, "ann").await?;
    for field in ["about", "body", "preview"] {
        let text = "**bold** <script>alert(1)</script>";
        let reply = ann
            .post(&format!("/admin/preview/{field}"), &[(field, text)])
            .await?;
        assert_eq!(reply.status, StatusCode::OK);
        assert!(reply.html.contains("<strong>bold</strong>") && !reply.html.contains("script"));
    }
    let unknown = ann.post("/admin/preview/title", &[]).await?;
    assert_eq!(unknown.status, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test]
async fn an_author_belongs_to_at_most_one_admin(pool: PgPool) -> TestResult {
    sqlx::raw_sql("INSERT INTO authors (name, slug, about) VALUES ('Existing', 'ann', 'Kept')")
        .execute(&pool)
        .await?;
    create_admin(&pool, "ann", "hash", "ann", "Ignored").await?;
    let (name, about): (String, String) = sqlx::query_as("SELECT name, about FROM authors")
        .fetch_one(&pool)
        .await?;
    assert_eq!((name.as_str(), about.as_str()), ("Existing", "Kept"));

    let same_author = create_admin(&pool, "Ann", "hash", "ann", "Ann").await;
    assert_eq!(
        same_author
            .err()
            .as_ref()
            .and_then(|e| e.unique_constraint()),
        Some("admin_users_author_id_key")
    );
    let same_username = create_admin(&pool, "ann", "hash", "other", "Other").await;
    assert_eq!(
        same_username
            .err()
            .as_ref()
            .and_then(|e| e.unique_constraint()),
        Some("admin_users_username_key")
    );
    // The failed attempts leave no author behind.
    let authors: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM authors")
        .fetch_one(&pool)
        .await?;
    assert_eq!(authors, 1);
    Ok(())
}
