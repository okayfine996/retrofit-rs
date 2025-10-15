//! Built-in interceptors for synchronous HTTP client

pub mod auth;
pub mod logging;

#[cfg(test)]
mod tests;

pub use auth::{AuthInterceptor, AuthType};
pub use logging::{LogLevel, LoggingInterceptor};
