//! # Retrofit-rs
//!
//! A type-safe, declarative HTTP client library for Rust, inspired by Java Retrofit.
//!
//! ## Features
//!
//! - 🎯 Declarative API with procedural macros
//! - 🔒 Type-safe at compile time
//! - ⚡ Async/await support
//! - 🔄 Powerful interceptor system
//! - 📝 Automatic serialization/deserialization
//!
//! ## Quick Start (Async)
//!
//! ```rust,ignore
//! use retrofit_rs::{api, get, Result};
//! use serde::Deserialize;
//!
//! #[derive(Deserialize)]
//! struct User {
//!     name: String,
//! }
//!
//! #[api("https://api.example.com")]
//! trait MyApi {
//!     #[get("/users/{id}")]
//!     async fn get_user(&self, id: u64) -> Result<User>;
//! }
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     let api = MyApiClient::new()?;
//!     let user = api.get_user(1).await?;
//!     println!("{}", user.name);
//!     Ok(())
//! }
//! ```

// Core module with shared functionality
pub mod core;

// Async client support (enabled by "async" feature)
#[cfg(feature = "async")]
pub mod async_client;

// Sync (blocking) client support (enabled by "sync" feature)
#[cfg(feature = "sync")]
pub mod sync_client;

// Re-export core types (always available)
pub use core::{Body, Header, Path, Query, RequestBuilder, Result, RetrofitError};

// Re-export async client items
#[cfg(feature = "async")]
pub use async_client::{Chain, Interceptor, Request, Response, Retrofit, RetrofitBuilder};

// Re-export sync client items
#[cfg(feature = "sync")]
pub use sync_client::{BlockingRetrofit, BlockingRetrofitBuilder};

// Also provide under 'blocking' module for API clarity
#[cfg(feature = "sync")]
pub mod blocking {
    pub use crate::sync_client::{
        interceptor::{Chain, Interceptor, Request, Response},
        interceptors, BlockingRetrofit, BlockingRetrofitBuilder,
    };
}

// Re-export macros
pub use retrofit_rs_macros::*;

// Re-export async_trait for macro usage
pub use async_trait::async_trait;
