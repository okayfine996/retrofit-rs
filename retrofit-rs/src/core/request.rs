use crate::core::error::{Result, RetrofitError};
use reqwest::Method;
use serde::Serialize;
use std::collections::HashMap;

/// HTTP request builder
#[derive(Debug, Clone)]
pub struct RequestBuilder {
    base_url: String,
    path: String,
    method: Method,
    headers: HashMap<String, String>,
    query_params: HashMap<String, String>,
    path_params: HashMap<String, String>,
    body: Option<String>,
}

impl RequestBuilder {
    pub fn new(base_url: String, path: String, method: Method) -> Self {
        Self {
            base_url,
            path,
            method,
            headers: HashMap::new(),
            query_params: HashMap::new(),
            path_params: HashMap::new(),
            body: None,
        }
    }

    /// Add a header
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.insert(key.into(), value.into());
        self
    }

    /// Add a query parameter
    pub fn query(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.query_params.insert(key.into(), value.into());
        self
    }

    /// Add a path parameter
    pub fn path_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.path_params.insert(key.into(), value.into());
        self
    }

    /// Set JSON request body
    pub fn json_body<T: Serialize>(mut self, body: &T) -> Result<Self> {
        let json_str = serde_json::to_string(body).map_err(|e| RetrofitError::JsonError {
            context: format!("serializing request body for {} {}", self.method, self.path),
            message: e.to_string(),
        })?;
        self.body = Some(json_str);
        self.headers
            .insert("Content-Type".to_string(), "application/json".to_string());
        Ok(self)
    }

    /// Build final URL
    pub fn build_url(&self) -> Result<String> {
        let mut url = format!("{}{}", self.base_url, self.path);

        // Replace path parameters
        for (key, value) in &self.path_params {
            let placeholder = format!("{{{}}}", key);
            if url.contains(&placeholder) {
                url = url.replace(&placeholder, value);
            } else {
                return Err(RetrofitError::UrlParseError {
                    url: url.clone(),
                    message: format!("Path parameter '{}' not found in URL template", key),
                });
            }
        }

        // Add query parameters
        if !self.query_params.is_empty() {
            let query_string: Vec<String> = self
                .query_params
                .iter()
                .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
                .collect();
            url = format!("{}?{}", url, query_string.join("&"));
        }

        Ok(url)
    }

    pub fn method(&self) -> &Method {
        &self.method
    }

    pub fn headers(&self) -> &HashMap<String, String> {
        &self.headers
    }

    pub fn body(&self) -> Option<&str> {
        self.body.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct TestData {
        name: String,
        value: i32,
    }

    #[test]
    fn test_request_builder_new() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users".to_string(),
            Method::GET,
        );

        assert_eq!(builder.method(), &Method::GET);
        assert_eq!(builder.headers().len(), 0);
        assert_eq!(builder.body(), None);
    }

    #[test]
    fn test_add_header() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users".to_string(),
            Method::GET,
        )
        .header("Authorization", "Bearer token")
        .header("Accept", "application/json");

        assert_eq!(builder.headers().len(), 2);
        assert_eq!(
            builder.headers().get("Authorization"),
            Some(&"Bearer token".to_string())
        );
        assert_eq!(
            builder.headers().get("Accept"),
            Some(&"application/json".to_string())
        );
    }

    #[test]
    fn test_add_query_params() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users".to_string(),
            Method::GET,
        )
        .query("page", "1")
        .query("size", "10");

        let url = builder.build_url().unwrap();
        assert!(url.contains("page=1"));
        assert!(url.contains("size=10"));
    }

    #[test]
    fn test_path_params() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users/{id}/posts/{post_id}".to_string(),
            Method::GET,
        )
        .path_param("id", "123")
        .path_param("post_id", "456");

        let url = builder.build_url().unwrap();
        assert_eq!(url, "https://api.example.com/users/123/posts/456");
    }

    #[test]
    fn test_path_param_not_found() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users".to_string(),
            Method::GET,
        )
        .path_param("id", "123");

        let result = builder.build_url();
        assert!(result.is_err());
        match result.unwrap_err() {
            RetrofitError::UrlParseError { message, .. } => {
                assert!(message.contains("not found in URL"));
            }
            _ => panic!("Expected UrlParseError"),
        }
    }

    #[test]
    fn test_json_body() {
        let data = TestData {
            name: "test".to_string(),
            value: 42,
        };

        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users".to_string(),
            Method::POST,
        )
        .json_body(&data)
        .unwrap();

        assert!(builder.body().is_some());
        assert_eq!(
            builder.headers().get("Content-Type"),
            Some(&"application/json".to_string())
        );

        let body_str = builder.body().unwrap();
        let parsed: TestData = serde_json::from_str(body_str).unwrap();
        assert_eq!(parsed, data);
    }

    #[test]
    fn test_build_url_with_query_encoding() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/search".to_string(),
            Method::GET,
        )
        .query("q", "hello world")
        .query("filter", "type=user");

        let url = builder.build_url().unwrap();
        assert!(url.contains("hello%20world"));
        assert!(url.contains("type%3Duser"));
    }

    #[test]
    fn test_build_url_complex() {
        let builder = RequestBuilder::new(
            "https://api.example.com".to_string(),
            "/users/{id}/repos".to_string(),
            Method::GET,
        )
        .path_param("id", "octocat")
        .query("sort", "updated")
        .query("per_page", "10");

        let url = builder.build_url().unwrap();
        // Query parameters order may vary (HashMap), so check components
        assert!(url.starts_with("https://api.example.com/users/octocat/repos?"));
        assert!(url.contains("sort=updated"));
        assert!(url.contains("per_page=10"));
        assert!(url.contains("&"));
    }
}
