//! Shared application state and error types.

use std::fmt::{Display, Formatter};

use sqlx::{Error as SqlxError, PgPool};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub(crate) db_pool: PgPool,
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
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Configuration(error) => write!(f, "configuration error: {error}"),
            Self::Database(error) => write!(f, "database error: {error}"),
            Self::Network(error) => write!(f, "network error: {error}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Configuration(_) => None,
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
