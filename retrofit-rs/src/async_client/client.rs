use crate::async_client::interceptor::{Chain, Interceptor};
use crate::core::{RequestBuilder, Result, RetrofitError};
use reqwest::Method;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{debug, error, info, instrument, trace, warn};

/// Retrofit HTTP client
#[derive(Clone)]
pub struct Retrofit {
    base_url: String,
    client: reqwest::Client,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl std::fmt::Debug for Retrofit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Retrofit")
            .field("base_url", &self.base_url)
            .field("default_headers", &self.default_headers)
            .field("interceptors_count", &self.interceptors.len())
            .finish()
    }
}

impl Retrofit {
    /// Create a new builder
    pub fn builder() -> RetrofitBuilder {
        RetrofitBuilder::new()
    }

    /// Execute a request and return deserialized response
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
    /// # use retrofit_rs::*;
    /// # use serde::Deserialize;
    /// # #[derive(Deserialize)]
    /// # struct User { name: String }
    /// # async fn example() -> Result<()> {
    /// let client = Retrofit::builder()
    ///     .base_url("https://api.example.com")
    ///     .build()?;
    ///
    /// let request = client.get("/users/1");
    /// let user: User = client.execute(request).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn execute<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T> {
        let url = request.build_url()?;
        let text = self.execute_with_interceptors(request).await?;

        serde_json::from_str::<T>(&text).map_err(|e| RetrofitError::JsonError {
            context: format!("deserializing response from {}", url),
            message: e.to_string(),
        })
    }

    /// Execute request with interceptors
    #[instrument(skip(self, request), fields(method, url))]
    async fn execute_with_interceptors(&self, request: RequestBuilder) -> Result<String> {
        let url = request.build_url()?;
        let method = request.method().to_string();

        // Log request start
        info!(
            method = %method,
            url = %url,
            "Starting HTTP request"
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
        let interceptor_request = crate::async_client::interceptor::Request {
            method,
            url: url.clone(),
            headers,
            body: request.body().map(|s| s.to_string()),
        };

        // Use interceptor chain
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
            let response = chain.proceed(chain.request().clone()).await.map_err(|e| {
                let duration = start_time.elapsed();
                error!(
                    method = %interceptor_request.method,
                    url = %interceptor_request.url,
                    duration_ms = duration.as_millis(),
                    error = %e,
                    "HTTP request failed"
                );
                e
            })?;

            let duration = start_time.elapsed();
            if response.status >= 200 && response.status < 300 {
                info!(
                    method = %interceptor_request.method,
                    url = %interceptor_request.url,
                    status = response.status,
                    duration_ms = duration.as_millis(),
                    body_size = response.body.len(),
                    "HTTP request succeeded"
                );
                debug!(headers = ?response.headers, "Response headers");
                Ok(response.body)
            } else {
                // Convert response headers to HashMap
                let header_map: HashMap<String, String> = response
                    .headers
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();

                warn!(
                    method = %interceptor_request.method,
                    url = %interceptor_request.url,
                    status = response.status,
                    duration_ms = duration.as_millis(),
                    "HTTP request returned error status"
                );

                Err(RetrofitError::http_error_with_headers(
                    response.status,
                    interceptor_request.method.clone(),
                    interceptor_request.url.clone(),
                    header_map,
                    Some(response.body),
                ))
            }
        } else {
            debug!("Executing request without interceptors");
            // No interceptors, execute request directly
            let mut req = self
                .client
                .request(request.method().clone(), &interceptor_request.url);

            for (key, value) in &interceptor_request.headers {
                req = req.header(key, value);
            }

            if let Some(body) = &interceptor_request.body {
                req = req.body(body.clone());
            }

            let response = req.send().await?;
            let status = response.status();

            // Extract response headers
            let header_map: HashMap<String, String> = response
                .headers()
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();

            let text = response
                .text()
                .await
                .map_err(|e| RetrofitError::BodyReadError {
                    url: interceptor_request.url.clone(),
                    message: e.to_string(),
                })?;

            let duration = start_time.elapsed();
            if !status.is_success() {
                warn!(
                    method = %interceptor_request.method,
                    url = %interceptor_request.url,
                    status = status.as_u16(),
                    duration_ms = duration.as_millis(),
                    "HTTP request returned error status"
                );
                return Err(RetrofitError::http_error_with_headers(
                    status.as_u16(),
                    interceptor_request.method.clone(),
                    interceptor_request.url.clone(),
                    header_map,
                    Some(text),
                ));
            }

            info!(
                method = %interceptor_request.method,
                url = %interceptor_request.url,
                status = status.as_u16(),
                duration_ms = duration.as_millis(),
                body_size = text.len(),
                "HTTP request succeeded"
            );
            debug!(headers = ?header_map, "Response headers");

            Ok(text)
        }
    }

    /// Execute request and return raw response body text
    pub async fn execute_text(&self, request: RequestBuilder) -> Result<String> {
        self.execute_with_interceptors(request).await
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

/// Retrofit builder
pub struct RetrofitBuilder {
    base_url: Option<String>,
    timeout: Option<Duration>,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl RetrofitBuilder {
    pub fn new() -> Self {
        Self {
            base_url: None,
            timeout: Some(Duration::from_secs(30)),
            default_headers: HashMap::new(),
            interceptors: Vec::new(),
        }
    }

    /// Set base URL
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    /// Set timeout duration
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Add a default header
    pub fn add_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.insert(key.into(), value.into());
        self
    }

    /// Add an interceptor
    pub fn add_interceptor<I: Interceptor + 'static>(mut self, interceptor: I) -> Self {
        self.interceptors.push(Arc::new(interceptor));
        self
    }

    /// Build Retrofit client
    pub fn build(self) -> Result<Retrofit> {
        let base_url = self
            .base_url
            .ok_or_else(|| RetrofitError::ConfigError("base_url is required".to_string()))?;

        let mut client_builder = reqwest::Client::builder();

        if let Some(timeout) = self.timeout {
            client_builder = client_builder.timeout(timeout);
        }

        let client = client_builder
            .build()
            .map_err(|e| RetrofitError::ConfigError(format!("Failed to create client: {}", e)))?;

        Ok(Retrofit {
            base_url,
            client,
            default_headers: self.default_headers,
            interceptors: self.interceptors,
        })
    }
}

impl Default for RetrofitBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_new() {
        let builder = RetrofitBuilder::new();
        assert!(builder.base_url.is_none());
        assert!(builder.timeout.is_some());
        assert_eq!(builder.default_headers.len(), 0);
    }

    #[test]
    fn test_builder_base_url() {
        let builder = Retrofit::builder().base_url("https://api.example.com");

        assert_eq!(
            builder.base_url,
            Some("https://api.example.com".to_string())
        );
    }

    #[test]
    fn test_builder_timeout() {
        let custom_timeout = Duration::from_secs(60);
        let builder = Retrofit::builder().timeout(custom_timeout);

        assert_eq!(builder.timeout, Some(custom_timeout));
    }

    #[test]
    fn test_builder_add_header() {
        let builder = Retrofit::builder()
            .add_header("Authorization", "Bearer token")
            .add_header("User-Agent", "Retrofit/0.3.0");

        assert_eq!(builder.default_headers.len(), 2);
        assert_eq!(
            builder.default_headers.get("Authorization"),
            Some(&"Bearer token".to_string())
        );
    }

    #[test]
    fn test_builder_build_without_base_url() {
        let result = Retrofit::builder().build();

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
        let result = Retrofit::builder()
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
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.get("/users");
        assert_eq!(request.method(), &Method::GET);
    }

    #[test]
    fn test_client_post_request() {
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.post("/users");
        assert_eq!(request.method(), &Method::POST);
    }

    #[test]
    fn test_client_put_request() {
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.put("/users/1");
        assert_eq!(request.method(), &Method::PUT);
    }

    #[test]
    fn test_client_delete_request() {
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.delete("/users/1");
        assert_eq!(request.method(), &Method::DELETE);
    }

    #[test]
    fn test_client_patch_request() {
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.patch("/users/1");
        assert_eq!(request.method(), &Method::PATCH);
    }

    #[test]
    fn test_client_clone() {
        let client = Retrofit::builder()
            .base_url("https://api.example.com")
            .add_header("Authorization", "Bearer token")
            .build()
            .unwrap();

        let cloned = client.clone();
        assert_eq!(cloned.base_url, client.base_url);
        assert_eq!(cloned.default_headers, client.default_headers);
    }
}
