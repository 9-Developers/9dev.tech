//! 9 Developers website.

use std::time::Duration;

use axum::{
    Router, extract::State, http::StatusCode, middleware::map_response, routing::get, serve,
};
use nine_dev_site_lib::{
    browser::security_headers,
    server::{self, Server},
    startup,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use tokio::net::TcpListener;
use tracing::info;

pub use types::*;

mod database;
mod icon;
mod observability;
mod page;
mod static_assets;
mod types;

#[cfg(test)]
mod integration_tests;

const HEALTH_CHECK_TIMEOUT: Duration = Duration::from_secs(2);

fn main() -> Result<()> {
    startup::load_local_dotenv().map_err(|error| Error::Configuration(error.to_string()))?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => server::run(observability::init()?, run),
        [command] if command == "migrate" => migrate_database(),
        _ => Err(Error::Configuration(
            "usage: nine-dev-tech [migrate]".to_owned(),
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

async fn run(server: Server) -> Result<()> {
    let db_pool = PgPoolOptions::new()
        .max_connections(configured_max_connections()?)
        .connect(&configured_database_url()?)
        .await?;
    let result = run_http(server, db_pool.clone()).await;
    db_pool.close().await;
    result
}

async fn run_http(server: Server, db_pool: PgPool) -> Result<()> {
    database::check_schema(&db_pool).await?;
    let listener = TcpListener::bind(server.address)
        .await
        .map_err(Error::Network)?;
    info!(target: observability::LIFECYCLE_TARGET, address = %server.address, "listening");

    let app = server
        .requests
        .instrument(routes(AppState { db_pool }), &static_assets::CATALOG);
    serve(listener, app)
        .with_graceful_shutdown(async move {
            server.shutdown.await;
            info!(target: observability::LIFECYCLE_TARGET, "shutting down HTTP server");
        })
        .await
        .map_err(Error::Network)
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
