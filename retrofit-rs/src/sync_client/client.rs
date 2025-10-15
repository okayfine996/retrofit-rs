//! Blocking (synchronous) HTTP client implementation
//!
//! This module provides a synchronous version of the Retrofit client that can be used
//! without async/await. It's useful for CLI tools, scripts, or applications that don't
//! need async capabilities.
//!
//! # Example
//!
//! ```no_run
//! use retrofit_rs::blocking::BlockingRetrofit;
//! use serde::Deserialize;
//!
//! #[derive(Deserialize)]
//! struct User {
//!     name: String,
//! }
//!
//! fn main() -> retrofit_rs::Result<()> {
//!     let client = BlockingRetrofit::builder()
//!         .base_url("https://api.example.com")
//!         .build()?;
//!
//!     let request = client.get("/users/1");
//!     let user: User = client.execute(request)?;
//!     println!("User: {}", user.name);
//!     Ok(())
//! }
//! ```

use crate::core::{RequestBuilder, Result, RetrofitError};
use crate::sync_client::interceptor::{Chain, Interceptor};
use reqwest::blocking::Client;
use reqwest::Method;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{debug, info, trace, warn};

/// Blocking Retrofit HTTP client for synchronous operations
///
/// This client provides a synchronous API for making HTTP requests without async/await.
/// It uses `reqwest::blocking::Client` under the hood.
#[derive(Clone)]
pub struct BlockingRetrofit {
    base_url: String,
    client: Client,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl std::fmt::Debug for BlockingRetrofit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlockingRetrofit")
            .field("base_url", &self.base_url)
            .field("default_headers", &self.default_headers)
            .finish()
    }
}

impl BlockingRetrofit {
    /// Create a new blocking builder
    pub fn builder() -> BlockingRetrofitBuilder {
        BlockingRetrofitBuilder::new()
    }

    /// Execute a request synchronously and return deserialized response
    ///
    /// # Type Parameters
    ///
    /// * `T` - The type to deserialize the response into. Must implement `DeserializeOwned`.
    ///
    /// # Arguments
    ///
    /// * `request` - The request to execute, built using `RequestBuilder`
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - The HTTP request fails (network error, timeout, etc.)
    /// - The response status is not 2xx
    /// - The response body cannot be deserialized into type `T`
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use retrofit_rs::blocking::BlockingRetrofit;
    /// # use serde::Deserialize;
    /// # #[derive(Deserialize)]
    /// # struct User { name: String }
    /// # fn example() -> retrofit_rs::Result<()> {
    /// let client = BlockingRetrofit::builder()
    ///     .base_url("https://api.example.com")
    ///     .build()?;
    ///
    /// let request = client.get("/users/1");
    /// let user: User = client.execute(request)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn execute<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T> {
        let url = request.build_url()?;
        let text = self.execute_internal(request)?;

        serde_json::from_str::<T>(&text).map_err(|e| RetrofitError::JsonError {
            context: format!("deserializing response from {}", url),
            message: e.to_string(),
        })
    }

    /// Execute request synchronously and return raw response body text
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use retrofit_rs::blocking::BlockingRetrofit;
    /// # fn example() -> retrofit_rs::Result<()> {
    /// let client = BlockingRetrofit::builder()
    ///     .base_url("https://api.example.com")
    ///     .build()?;
    ///
    /// let request = client.get("/health");
    /// let response_text = client.execute_text(request)?;
    /// println!("Response: {}", response_text);
    /// # Ok(())
    /// # }
    /// ```
    pub fn execute_text(&self, request: RequestBuilder) -> Result<String> {
        self.execute_internal(request)
    }

    /// Internal method to execute HTTP request
    fn execute_internal(&self, request: RequestBuilder) -> Result<String> {
        let url = request.build_url()?;
        let method = request.method().to_string();

        // Log request start
        info!(
            method = %method,
            url = %url,
            "Starting HTTP request (blocking)"
        );
        let start_time = Instant::now();

        // Merge headers
        let mut headers = Vec::new();
        for (key, value) in &self.default_headers {
            headers.push((key.clone(), value.clone()));
        }
        for (key, value) in request.headers() {
            headers.push((key.clone(), value.clone()));
        }

        // Log request headers if trace level
        trace!(headers = ?headers, "Request headers");

        // Log request body if trace level
        if let Some(body) = request.body() {
            trace!(body_len = body.len(), "Request body");
        }

        // Build interceptor request
        let interceptor_request = crate::sync_client::interceptor::Request {
            method: method.clone(),
            url: url.clone(),
            headers: headers.clone(),
            body: request.body().map(|s| s.to_string()),
        };

        // Use interceptor chain if interceptors are configured
        if !self.interceptors.is_empty() {
            debug!(
                interceptor_count = self.interceptors.len(),
                "Executing request with interceptors"
            );
            let mut chain = Chain::new(
                self.interceptors.clone(),
                interceptor_request.clone(),
                self.client.clone(),
            );

            let interceptor_response = chain.proceed(interceptor_request)?;

            let duration = start_time.elapsed();

            // Check if response is successful
            if interceptor_response.status < 200 || interceptor_response.status >= 300 {
                warn!(
                    method = %method,
                    url = %url,
                    status = interceptor_response.status,
                    duration_ms = duration.as_millis(),
                    "HTTP request returned error status"
                );
                let header_map: HashMap<String, String> =
                    interceptor_response.headers.into_iter().collect();
                return Err(RetrofitError::http_error_with_headers(
                    interceptor_response.status,
                    method,
                    url,
                    header_map,
                    Some(interceptor_response.body.clone()),
                ));
            }

            info!(
                method = %method,
                url = %url,
                status = interceptor_response.status,
                duration_ms = duration.as_millis(),
                body_size = interceptor_response.body.len(),
                "HTTP request succeeded (with interceptors)"
            );

            return Ok(interceptor_response.body);
        }

        // No interceptors, use direct HTTP request
        // Build request
        let mut req = self.client.request(request.method().clone(), &url);

        for (key, value) in &headers {
            req = req.header(key, value);
        }

        if let Some(body) = request.body() {
            req = req.body(body.to_string());
        }

        let response = req.send()?;
        let status = response.status();

        // Extract response headers
        let header_map: HashMap<String, String> = response
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let text = response.text().map_err(|e| RetrofitError::BodyReadError {
            url: url.clone(),
            message: e.to_string(),
        })?;

        let duration = start_time.elapsed();

        if !status.is_success() {
            warn!(
                method = %method,
                url = %url,
                status = status.as_u16(),
                duration_ms = duration.as_millis(),
                "HTTP request returned error status"
            );
            return Err(RetrofitError::http_error_with_headers(
                status.as_u16(),
                method,
                url,
                header_map,
                Some(text),
            ));
        }

        info!(
            method = %method,
            url = %url,
            status = status.as_u16(),
            duration_ms = duration.as_millis(),
            body_size = text.len(),
            "HTTP request succeeded"
        );
        debug!(headers = ?header_map, "Response headers");

        Ok(text)
    }

    /// Create a GET request builder
    pub fn get(&self, path: &str) -> RequestBuilder {
        RequestBuilder::new(self.base_url.clone(), path.to_string(), Method::GET)
    }

    /// Create a POST request builder
    pub fn post(&self, path: &str) -> RequestBuilder {
        RequestBuilder::new(self.base_url.clone(), path.to_string(), Method::POST)
    }

    /// Create a PUT request builder
    pub fn put(&self, path: &str) -> RequestBuilder {
        RequestBuilder::new(self.base_url.clone(), path.to_string(), Method::PUT)
    }

    /// Create a DELETE request builder
    pub fn delete(&self, path: &str) -> RequestBuilder {
        RequestBuilder::new(self.base_url.clone(), path.to_string(), Method::DELETE)
    }

    /// Create a PATCH request builder
    pub fn patch(&self, path: &str) -> RequestBuilder {
        RequestBuilder::new(self.base_url.clone(), path.to_string(), Method::PATCH)
    }
}

/// Blocking Retrofit builder
///
/// Provides a fluent API for configuring a blocking Retrofit client.
///
/// # Example
///
/// ```no_run
/// use retrofit_rs::blocking::BlockingRetrofit;
/// use std::time::Duration;
///
/// # fn example() -> retrofit_rs::Result<()> {
/// let client = BlockingRetrofit::builder()
///     .base_url("https://api.example.com")
///     .timeout(Duration::from_secs(60))
///     .connect_timeout(Duration::from_secs(10))
///     .add_header("User-Agent", "MyApp/1.0")
///     .build()?;
/// # Ok(())
/// # }
/// ```
pub struct BlockingRetrofitBuilder {
    base_url: Option<String>,
    timeout: Option<Duration>,
    connect_timeout: Option<Duration>,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl BlockingRetrofitBuilder {
    pub fn new() -> Self {
        Self {
            base_url: None,
            interceptors: Vec::new(),
            timeout: Some(Duration::from_secs(30)),
            connect_timeout: Some(Duration::from_secs(10)),
            default_headers: HashMap::new(),
        }
    }

    /// Set base URL
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Set timeout duration for the entire request
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Set connection timeout
    pub fn connect_timeout(mut self, timeout: Duration) -> Self {
        self.connect_timeout = Some(timeout);
        self
    }

    /// Add a default header that will be included in all requests
    pub fn add_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.insert(key.into(), value.into());
        self
    }

    /// Add an interceptor to the client
    pub fn add_interceptor(mut self, interceptor: Arc<dyn Interceptor>) -> Self {
        self.interceptors.push(interceptor);
        self
    }

    /// Build blocking Retrofit client
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Base URL is not set
    /// - Failed to create the underlying HTTP client
    pub fn build(self) -> Result<BlockingRetrofit> {
        let base_url = self
            .base_url
            .ok_or_else(|| RetrofitError::ConfigError("base_url is required".to_string()))?;

        let mut client_builder = Client::builder();

        if let Some(timeout) = self.timeout {
            client_builder = client_builder.timeout(timeout);
        }

        if let Some(connect_timeout) = self.connect_timeout {
            client_builder = client_builder.connect_timeout(connect_timeout);
        }

        let client = client_builder
            .build()
            .map_err(|e| RetrofitError::ConfigError(format!("Failed to create client: {}", e)))?;

        Ok(BlockingRetrofit {
            base_url,
            client,
            default_headers: self.default_headers,
            interceptors: self.interceptors,
        })
    }
}

impl Default for BlockingRetrofitBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_new() {
        let builder = BlockingRetrofitBuilder::new();
        assert!(builder.base_url.is_none());
        assert!(builder.timeout.is_some());
        assert_eq!(builder.default_headers.len(), 0);
    }

    #[test]
    fn test_builder_base_url() {
        let builder = BlockingRetrofit::builder().base_url("https://api.example.com");

        assert_eq!(
            builder.base_url,
            Some("https://api.example.com".to_string())
        );
    }

    #[test]
    fn test_builder_timeout() {
        let custom_timeout = Duration::from_secs(60);
        let builder = BlockingRetrofit::builder().timeout(custom_timeout);

        assert_eq!(builder.timeout, Some(custom_timeout));
    }

    #[test]
    fn test_builder_connect_timeout() {
        let custom_timeout = Duration::from_secs(5);
        let builder = BlockingRetrofit::builder().connect_timeout(custom_timeout);

        assert_eq!(builder.connect_timeout, Some(custom_timeout));
    }

    #[test]
    fn test_builder_add_header() {
        let builder = BlockingRetrofit::builder()
            .add_header("Authorization", "Bearer token")
            .add_header("User-Agent", "Retrofit/0.4.0");

        assert_eq!(builder.default_headers.len(), 2);
        assert_eq!(
            builder.default_headers.get("Authorization"),
            Some(&"Bearer token".to_string())
        );
    }

    #[test]
    fn test_builder_build_without_base_url() {
        let result = BlockingRetrofit::builder().build();

        assert!(result.is_err());
        match result.unwrap_err() {
            RetrofitError::ConfigError(msg) => {
                assert!(msg.contains("base_url is required"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_builder_build_success() {
        let result = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .timeout(Duration::from_secs(30))
            .add_header("User-Agent", "Retrofit")
            .build();

        assert!(result.is_ok());
        let client = result.unwrap();
        assert_eq!(client.default_headers.len(), 1);
    }

    #[test]
    fn test_client_get_request() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.get("/users");
        assert_eq!(request.method(), &Method::GET);
    }

    #[test]
    fn test_client_post_request() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.post("/users");
        assert_eq!(request.method(), &Method::POST);
    }

    #[test]
    fn test_client_put_request() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.put("/users/1");
        assert_eq!(request.method(), &Method::PUT);
    }

    #[test]
    fn test_client_delete_request() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.delete("/users/1");
        assert_eq!(request.method(), &Method::DELETE);
    }

    #[test]
    fn test_client_patch_request() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.patch("/users/1");
        assert_eq!(request.method(), &Method::PATCH);
    }

    #[test]
    fn test_client_clone() {
        let client = BlockingRetrofit::builder()
            .base_url("https://api.example.com")
            .add_header("Authorization", "Bearer token")
            .build()
            .unwrap();

        let cloned = client.clone();
        assert_eq!(cloned.base_url, client.base_url);
        assert_eq!(cloned.default_headers, client.default_headers);
    }
}
