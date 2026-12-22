//! Shared application state and error types.

use std::{
    fmt::{Display, Formatter},
    sync::Arc,
};

use axum::extract::FromRef;
use axum_extra::extract::cookie::Key;
use axum_login::{AuthSession, AuthnBackend};
use sqlx::{Error as SqlxError, PgPool};

use crate::{
    auth::{AuthSecurity, ClientIdentity},
    database::{Admin, get_admin, get_admin_by_username},
};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub(crate) db_pool: PgPool,
    pub(crate) auth_security: Arc<AuthSecurity>,
    pub(crate) login_csrf_key: Key,
    /// Origins that may submit admin forms. Empty disables the check.
    pub(crate) allowed_origins: Vec<String>,
}

impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.login_csrf_key.clone()
    }
}

/// The signed-in admin, if any, and their session.
pub type AdminSession = AuthSession<AppState>;

/// Submitted login credentials.
pub struct Credentials {
    pub(crate) client: ClientIdentity,
    pub(crate) username: String,
    pub(crate) password: String,
}

impl AuthnBackend for AppState {
    type User = Admin;
    type Credentials = Credentials;
    type Error = Error;

    async fn authenticate(&self, credentials: Credentials) -> Result<Option<Admin>> {
        let Credentials {
            client,
            username,
            password,
        } = credentials;
        if !self
            .auth_security
            .allow_client(&self.db_pool, client)
            .await?
        {
            return Ok(None);
        }
        let Some(permit) = self.auth_security.verification_permit() else {
            return Ok(None);
        };

        let admin = get_admin_by_username(&self.db_pool, &username).await?;
        let id = admin.as_ref().map(|admin| admin.id);
        if !self
            .auth_security
            .allow_account(&self.db_pool, id, &username, client)
            .await?
        {
            return Ok(None);
        }

        // Unknown accounts still run a verification, so timing does not reveal them.
        let hash = admin.as_ref().map(|admin| admin.password_hash.clone());
        let valid = self
            .auth_security
            .verify_password(password, hash, permit)
            .await;
        Ok(admin.filter(|_| valid))
    }

    async fn get_user(&self, id: &i64) -> Result<Option<Admin>> {
        get_admin(&self.db_pool, *id).await
    }
}

/// Internal error type.
#[derive(Debug)]
pub enum Error {
    /// Invalid application configuration.
    Configuration(String),
    /// A database query or connection error.
    Database(SqlxError),
    /// An error listening on the specified TCP port.
    Network(std::io::Error),
    /// Another failure, such as reading from the terminal.
    System(String),
}

impl Error {
    /// The unique constraint that a query violated, if that is why it failed.
    pub(crate) fn unique_constraint(&self) -> Option<&str> {
        let Self::Database(error) = self else {
            return None;
        };
        error
            .as_database_error()
            .filter(|error| error.is_unique_violation())?
            .constraint()
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Configuration(error) => write!(f, "configuration error: {error}"),
            Self::Database(error) => write!(f, "database error: {error}"),
            Self::Network(error) => write!(f, "network error: {error}"),
            Self::System(error) => write!(f, "system error: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Configuration(_) | Self::System(_) => None,
            Self::Database(error) => Some(error),
            Self::Network(error) => Some(error),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        // The server runner reports invalid HOST and PORT as I/O input errors.
        match error.kind() {
            std::io::ErrorKind::InvalidData | std::io::ErrorKind::InvalidInput => {
                Self::Configuration(error.to_string())
            }
            _ => Self::Network(error),
        }
    }
}

impl From<SqlxError> for Error {
    fn from(error: SqlxError) -> Self {
        Self::Database(error)
    }
}

/// Result type.
pub type Result<T> = core::result::Result<T, Error>;
