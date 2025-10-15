use crate::core::Result;
use async_trait::async_trait;
use std::sync::Arc;

/// HTTP request information
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
}

/// HTTP response information
#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// Interceptor chain for processing requests and responses
///
/// The chain reuses a `reqwest::Client` from the parent `Retrofit` instance
/// to avoid creating a new client for each request, which improves performance
/// and enables connection pooling.
pub struct Chain {
    interceptors: Vec<Arc<dyn Interceptor>>,
    index: usize,
    request: Request,
    /// Reused HTTP client from Retrofit (cheap to clone, uses Arc internally)
    client: reqwest::Client,
}

impl Chain {
    /// Create a new interceptor chain
    ///
    /// # Parameters
    /// - `interceptors`: List of interceptors to apply
    /// - `request`: The HTTP request to process
    /// - `client`: Reusable HTTP client from Retrofit (enables connection pooling)
    pub fn new(
        interceptors: Vec<Arc<dyn Interceptor>>,
        request: Request,
        client: reqwest::Client,
    ) -> Self {
        Self {
            interceptors,
            index: 0,
            request,
            client,
        }
    }

    /// Get current request
    pub fn request(&self) -> &Request {
        &self.request
    }

    /// Proceed to next interceptor
    pub async fn proceed(&mut self, request: Request) -> Result<Response> {
        if self.index >= self.interceptors.len() {
            // All interceptors executed, perform actual network request
            return self.execute_request(request).await;
        }

        let interceptor = self.interceptors[self.index].clone();
        self.index += 1;
        self.request = request;

        interceptor.intercept(self).await
    }

    /// Execute actual network request
    async fn execute_request(&self, request: Request) -> Result<Response> {
        // Reuse the client from Retrofit (avoids creating new client each time)
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|e| crate::core::error::RetrofitError::ConfigError(e.to_string()))?;

        let mut req = self.client.request(method, &request.url);

        // Add headers
        for (key, value) in &request.headers {
            req = req.header(key, value);
        }

        // Add body
        if let Some(body) = &request.body {
            req = req.body(body.clone());
        }

        let resp = req.send().await?;
        let status = resp.status().as_u16();

        // Extract response headers
        let headers: Vec<(String, String)> = resp
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();

        let body = resp.text().await?;

        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

/// Interceptor trait
#[async_trait]
pub trait Interceptor: Send + Sync {
    /// Intercept request/response
    async fn intercept(&self, chain: &mut Chain) -> Result<Response>;
}
