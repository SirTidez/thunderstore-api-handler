//! Error types for the ThunderStore API client.

use std::fmt;

#[derive(Debug)]
pub enum ThunderStoreError {
    /// Input failed pre-validation before any request was sent.
    InvalidInput(String),
    /// HTTP client construction/configuration failure.
    Client(String),
    /// Network or transport failure.
    Network(String),
}

impl fmt::Display for ThunderStoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThunderStoreError::InvalidInput(s) => write!(f, "Invalid input: {}", s),
            ThunderStoreError::Client(s) => write!(f, "Client error: {}", s),
            ThunderStoreError::Network(s) => write!(f, "Network error: {}", s),
        }
    }
}

impl std::error::Error for ThunderStoreError {}
