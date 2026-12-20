//! Typed errors for the le-innovate Phase 1 runtime.

use std::fmt;
use std::io;

#[derive(Debug)]
pub enum RuntimeError {
    Io(io::Error),
    JsonParse(String),
    Catalog(String),
    InvalidGraph(String),
    InvalidConfig(String),
    Provider {
        role_id: String,
        message: String,
        retryable: bool,
    },
    Validation(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::JsonParse(msg) => write!(f, "JSON parse error: {msg}"),
            Self::Catalog(msg) => write!(f, "Catalog error: {msg}"),
            Self::InvalidGraph(msg) => write!(f, "Task graph error: {msg}"),
            Self::InvalidConfig(msg) => write!(f, "Invalid configuration: {msg}"),
            Self::Provider {
                role_id,
                message,
                retryable,
            } => write!(
                f,
                "Provider error for {role_id} (retryable={retryable}): {message}"
            ),
            Self::Validation(msg) => write!(f, "Validation error: {msg}"),
        }
    }
}

impl std::error::Error for RuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for RuntimeError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
