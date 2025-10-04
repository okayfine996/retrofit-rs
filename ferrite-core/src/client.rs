use crate::error::{FerriteError, Result};
use crate::interceptor::{Chain, Interceptor};
use crate::request::RequestBuilder;
use reqwest::Method;
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

/// Ferrite HTTP client
#[derive(Clone)]
pub struct Ferrite {
    base_url: String,
    client: reqwest::Client,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl std::fmt::Debug for Ferrite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ferrite")
            .field("base_url", &self.base_url)
            .field("default_headers", &self.default_headers)
            .field("interceptors_count", &self.interceptors.len())
            .finish()
    }
}

impl Ferrite {
    /// Create a new builder
    pub fn builder() -> FerriteBuilder {
        FerriteBuilder::new()
    }

    /// Execute a request and return deserialized response
    pub async fn execute<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T> {
        let text = self.execute_with_interceptors(request).await?;
        let data = serde_json::from_str::<T>(&text)?;
        Ok(data)
    }

    /// Execute request with interceptors
    async fn execute_with_interceptors(&self, request: RequestBuilder) -> Result<String> {
        let url = request.build_url()?;
        let method = request.method().to_string();

        // Merge headers
        let mut headers = Vec::new();
        for (key, value) in &self.default_headers {
            headers.push((key.clone(), value.clone()));
        }
        for (key, value) in request.headers() {
            headers.push((key.clone(), value.clone()));
        }

        // Build interceptor request
        let interceptor_request = crate::interceptor::Request {
            method,
            url,
            headers,
            body: request.body().map(|s| s.to_string()),
        };

        // Use interceptor chain
        if !self.interceptors.is_empty() {
            let mut chain = Chain::new(
                self.interceptors.clone(),
                interceptor_request,
                self.client.clone(),
            );
            let response = chain.proceed(chain.request().clone()).await?;

            if response.status >= 200 && response.status < 300 {
                Ok(response.body)
            } else {
                Err(FerriteError::HttpError {
                    status: response.status,
                    body: response.body,
                })
            }
        } else {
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
            let text = response.text().await?;

            if !status.is_success() {
                return Err(FerriteError::HttpError {
                    status: status.as_u16(),
                    body: text,
                });
            }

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

/// Ferrite builder
pub struct FerriteBuilder {
    base_url: Option<String>,
    timeout: Option<Duration>,
    default_headers: HashMap<String, String>,
    interceptors: Vec<Arc<dyn Interceptor>>,
}

impl FerriteBuilder {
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

    /// Build Ferrite client
    pub fn build(self) -> Result<Ferrite> {
        let base_url = self
            .base_url
            .ok_or_else(|| FerriteError::ConfigError("base_url is required".to_string()))?;

        let mut client_builder = reqwest::Client::builder();

        if let Some(timeout) = self.timeout {
            client_builder = client_builder.timeout(timeout);
        }

        let client = client_builder
            .build()
            .map_err(|e| FerriteError::ConfigError(format!("Failed to create client: {}", e)))?;

        Ok(Ferrite {
            base_url,
            client,
            default_headers: self.default_headers,
            interceptors: self.interceptors,
        })
    }
}

impl Default for FerriteBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_new() {
        let builder = FerriteBuilder::new();
        assert!(builder.base_url.is_none());
        assert!(builder.timeout.is_some());
        assert_eq!(builder.default_headers.len(), 0);
    }

    #[test]
    fn test_builder_base_url() {
        let builder = Ferrite::builder().base_url("https://api.example.com");

        assert_eq!(
            builder.base_url,
            Some("https://api.example.com".to_string())
        );
    }

    #[test]
    fn test_builder_timeout() {
        let custom_timeout = Duration::from_secs(60);
        let builder = Ferrite::builder().timeout(custom_timeout);

        assert_eq!(builder.timeout, Some(custom_timeout));
    }

    #[test]
    fn test_builder_add_header() {
        let builder = Ferrite::builder()
            .add_header("Authorization", "Bearer token")
            .add_header("User-Agent", "Ferrite/0.3.0");

        assert_eq!(builder.default_headers.len(), 2);
        assert_eq!(
            builder.default_headers.get("Authorization"),
            Some(&"Bearer token".to_string())
        );
    }

    #[test]
    fn test_builder_build_without_base_url() {
        let result = Ferrite::builder().build();

        assert!(result.is_err());
        match result.unwrap_err() {
            FerriteError::ConfigError(msg) => {
                assert!(msg.contains("base_url is required"));
            }
            _ => panic!("Expected ConfigError"),
        }
    }

    #[test]
    fn test_builder_build_success() {
        let result = Ferrite::builder()
            .base_url("https://api.example.com")
            .timeout(Duration::from_secs(30))
            .add_header("User-Agent", "Ferrite")
            .build();

        assert!(result.is_ok());
        let client = result.unwrap();
        assert_eq!(client.default_headers.len(), 1);
    }

    #[test]
    fn test_client_get_request() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.get("/users");
        assert_eq!(request.method(), &Method::GET);
    }

    #[test]
    fn test_client_post_request() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.post("/users");
        assert_eq!(request.method(), &Method::POST);
    }

    #[test]
    fn test_client_put_request() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.put("/users/1");
        assert_eq!(request.method(), &Method::PUT);
    }

    #[test]
    fn test_client_delete_request() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.delete("/users/1");
        assert_eq!(request.method(), &Method::DELETE);
    }

    #[test]
    fn test_client_patch_request() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .build()
            .unwrap();

        let request = client.patch("/users/1");
        assert_eq!(request.method(), &Method::PATCH);
    }

    #[test]
    fn test_client_clone() {
        let client = Ferrite::builder()
            .base_url("https://api.example.com")
            .add_header("Authorization", "Bearer token")
            .build()
            .unwrap();

        let cloned = client.clone();
        assert_eq!(cloned.base_url, client.base_url);
        assert_eq!(cloned.default_headers, client.default_headers);
    }
}
