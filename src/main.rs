//! 9 Developers website.

use std::{net::SocketAddr, sync::Arc, time::Duration};

use axum::{
    Router,
    extract::State,
    http::{StatusCode, Uri},
    middleware::{from_fn, from_fn_with_state, map_response},
    routing::{get, post},
    serve,
};
use axum_login::AuthManagerLayerBuilder;
use nine_dev_site_lib::{
    browser::security_headers,
    server::{self, Server},
    startup,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::net::TcpListener;
use tower_sessions::{SessionManagerLayer, cookie::SameSite};
use tracing::{info, warn};

pub use types::*;

mod admin_cli;
mod auth;
mod csrf;
mod database;
mod icon;
mod login_csrf;
mod observability;
mod page;
mod session;
mod static_assets;
mod types;

#[cfg(test)]
mod admin_tests;
#[cfg(test)]
mod integration_tests;

pub const ADMIN_ROUTE: &str = "/admin";
pub const LOGIN_ROUTE: &str = "/login";
const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(2);

fn main() -> Result<()> {
    startup::load_local_dotenv().map_err(|error| Error::Configuration(error.to_string()))?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => server::run(observability::init()?, run),
        [command] if command == "migrate" => migrate_database(),
        [admin, create, username] if admin == "admin" && create == "create" => {
            let username = username
                .to_str()
                .ok_or_else(|| Error::Configuration("username must be valid UTF-8".to_owned()))?;
            create_admin(username)
        }
        _ => Err(Error::Configuration(
            "usage: nine-dev-tech [migrate | admin create <username>]".to_owned(),
        )),
    }
}

/// Apply embedded migrations, then exit. Railway runs this as the pre-deploy command.
#[tokio::main(flavor = "current_thread")]
async fn migrate_database() -> Result<()> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&configured_database_url()?)
        .await?;
    let result = database::migrate(&pool).await;
    pool.close().await;
    result?;
    println!("Database migrations complete.");
    Ok(())
}

/// Create an admin interactively, then exit.
#[tokio::main(flavor = "current_thread")]
async fn create_admin(username: &str) -> Result<()> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&configured_database_url()?)
        .await?;
    let result = admin_cli::create(&pool, username).await;
    pool.close().await;
    result
}

async fn run(server: Server) -> Result<()> {
    let allowed_origins = configured_allowed_origins()?;
    let auth_security = Arc::new(auth::AuthSecurity::new(auth::AuthConfig::from_env()?));
    let db_pool = PgPoolOptions::new()
        .max_connections(configured_max_connections()?)
        .connect(&configured_database_url()?)
        .await?;
    let result = run_http(server, db_pool.clone(), auth_security, allowed_origins).await;
    db_pool.close().await;
    result
}

async fn run_http(
    server: Server,
    db_pool: PgPool,
    auth_security: Arc<auth::AuthSecurity>,
    allowed_origins: Vec<String>,
) -> Result<()> {
    database::check_schema(&db_pool).await?;
    let login_csrf_key = login_csrf::load_key(&db_pool).await?;
    let listener = TcpListener::bind(server.address)
        .await
        .map_err(Error::Network)?;
    info!(target: observability::LIFECYCLE_TARGET, address = %server.address, "listening");
    let cleanup = session::spawn_cleanup(
        session::PostgresSessionStore::new(db_pool.clone()),
        Arc::clone(&auth_security),
    );
    let state = AppState {
        db_pool,
        auth_security,
        login_csrf_key,
        allowed_origins,
    };

    let app = server
        .requests
        .instrument(routes(state), &static_assets::CATALOG);
    let result = serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        server.shutdown.await;
        info!(target: observability::LIFECYCLE_TARGET, "shutting down HTTP server");
    })
    .await;
    cleanup.abort();
    result.map_err(Error::Network)
}

/// Login and admin routes. Only these use sessions, so public pages set no cookies.
fn admin_routes(state: &AppState) -> Router<AppState> {
    let sessions =
        SessionManagerLayer::new(session::PostgresSessionStore::new(state.db_pool.clone()))
            .with_name(session::COOKIE_NAME)
            .with_secure(!cfg!(debug_assertions))
            .with_same_site(SameSite::Lax)
            .with_expiry(session::idle_expiry());

    // Layers added last run first.
    Router::new()
        .route(ADMIN_ROUTE, get(page::admin_index))
        .route("/admin/logout", post(page::logout))
        .route(
            "/admin/posts",
            get(page::admin_posts).post(page::create_post),
        )
        .route("/admin/posts/new", get(page::new_post))
        .route("/admin/posts/{id}", post(page::update_post))
        .route("/admin/posts/{id}/delete", post(page::delete_post))
        .route("/admin/posts/{id}/edit", get(page::edit_post))
        .route("/admin/posts/{id}/republish", post(page::republish))
        .route("/admin/posts/{id}/unpublish", post(page::unpublish))
        .route("/admin/preview/{field}", post(page::preview_markdown))
        .route(
            "/admin/profile",
            get(page::edit_profile).post(page::save_profile),
        )
        .route("/admin/tags", get(page::admin_tags).post(page::create_tag))
        .route("/admin/tags/{id}", post(page::update_tag))
        .route("/admin/tags/{id}/delete", post(page::delete_tag))
        .route_layer(from_fn(page::require_admin))
        .route(LOGIN_ROUTE, get(page::login_page).post(page::login))
        .route_layer(from_fn_with_state(state.clone(), csrf::check_origin))
        .route_layer(from_fn(session::admin_session_lifetime))
        .route_layer(AuthManagerLayerBuilder::new(state.clone(), sessions).build())
        .route_layer(from_fn(session::private_no_store))
}

fn routes(state: AppState) -> Router {
    Router::new()
        .route("/", get(page::home))
        .route("/author/{slug}", get(page::author))
        .route("/blog", get(page::blog_index))
        .route("/blog/{slug}", get(page::blog_post))
        .route("/health", get(health_check))
        .route("/licenses", get(page::licenses))
        .route("/project", get(page::project_index))
        .route("/project/{slug}", get(page::project))
        .route("/tag", get(page::tag_index))
        .route("/tag/{slug}", get(page::tag_posts))
        .merge(admin_routes(&state))
        .fallback(page::not_found)
        .with_state(state)
        .merge(static_assets::routes())
        .layer(map_response(security_headers))
}

async fn health_check(State(state): State<AppState>) -> StatusCode {
    let check = sqlx::query_scalar!("SELECT 1").fetch_one(&state.db_pool);
    match tokio::time::timeout(HEALTH_CHECK_TIMEOUT, check).await {
        Ok(Ok(_)) => StatusCode::OK,
        Ok(Err(_)) | Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn optional_config(name: &str) -> Result<Option<String>> {
    startup::optional_env(name).map_err(|error| Error::Configuration(error.to_string()))
}

fn configured_database_url() -> Result<String> {
    let url = optional_config("DATABASE_URL")?
        .ok_or_else(|| Error::Configuration("DATABASE_URL is required".to_owned()))?;
    if url.starts_with("postgres://") || url.starts_with("postgresql://") {
        Ok(url)
    } else {
        Err(Error::Configuration(
            "DATABASE_URL must be a PostgreSQL URL".to_owned(),
        ))
    }
}

fn configured_allowed_origins() -> Result<Vec<String>> {
    let Some(value) = optional_config("CSRF_ALLOWED_ORIGINS")? else {
        warn!(
            target: observability::LIFECYCLE_TARGET,
            "CSRF_ALLOWED_ORIGINS is not set; admin forms are protected by tokens only"
        );
        return Ok(Vec::new());
    };
    value
        .split(',')
        .map(str::trim)
        .map(|origin| {
            let uri: Option<Uri> = origin.parse().ok();
            // Origins are compared as text, so only accept the form that browsers send.
            uri.filter(|uri| {
                matches!(uri.scheme_str(), Some("http" | "https"))
                    && uri
                        .authority()
                        .is_some_and(|host| origin.ends_with(&format!("://{host}")))
            })
            .map(|_| origin.to_owned())
            .ok_or_else(|| {
                Error::Configuration(
                    "CSRF_ALLOWED_ORIGINS must be a comma-separated list of origins such as https://9dev.tech"
                        .to_owned(),
                )
            })
        })
        .collect()
}

fn configured_max_connections() -> Result<u32> {
    let Some(value) = optional_config("DATABASE_MAX_CONNECTIONS")? else {
        return Ok(5);
    };
    value
        .parse()
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| {
            Error::Configuration("DATABASE_MAX_CONNECTIONS must be a positive integer".to_owned())
        })
}
