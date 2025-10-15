//! Synchronous (blocking) HTTP client implementation

pub mod client;
pub mod interceptor;
pub mod interceptors;

// Re-export commonly used items
pub use client::{BlockingRetrofit, BlockingRetrofitBuilder};
pub use interceptor::{Chain, Interceptor, Request, Response};
