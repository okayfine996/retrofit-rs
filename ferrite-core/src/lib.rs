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
//! ## Quick Start
//!
//! ```rust,no_run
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

mod client;
mod error;
pub mod interceptor;
pub mod interceptors;
mod request;
pub mod types;

pub use client::{Ferrite, FerriteBuilder};
pub use error::{FerriteError, Result};
pub use interceptor::{Chain, Interceptor, Request, Response};
pub use request::RequestBuilder;
pub use types::{Body, Header, Path, Query};

// 重新导出宏
pub use retrofit_rs_macros::*;

// 重新导出 async_trait，供宏使用
pub use async_trait::async_trait;
