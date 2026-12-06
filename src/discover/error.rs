#[derive(Debug)]
pub enum SearchError {
    RequestFailed,
    InvalidResponse,
    ProviderError,
}

use std::fmt;

impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SearchError::RequestFailed => write!(f, "HTTP request failed"),
            SearchError::InvalidResponse => write!(f, "Invalid search response"),
            SearchError::ProviderError => write!(f, "Search provider error"),
        }
    }
}

impl std::error::Error for SearchError {}
