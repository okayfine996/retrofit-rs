//! Core module containing shared types and utilities

pub mod error;
pub mod request;
pub mod types;

// Re-export commonly used items
pub use error::{Result, RetrofitError};
pub use request::RequestBuilder;
pub use types::{Body, Header, Path, Query};
