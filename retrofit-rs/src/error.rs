use std::collections::HashMap;
use std::time::Duration;
use thiserror::Error;

/// Retrofit error types with detailed context
#[derive(Error, Debug)]
pub enum RetrofitError {
    /// Connection failed (network unreachable, connection refused, etc.)
    #[error("Connection failed to {url}: {message}")]
    ConnectionError { url: String, message: String },

    /// Request timeout
    #[error("Request timeout after {duration:?} for {method} {url}")]
    TimeoutError {
        method: String,
        url: String,
        duration: Duration,
    },

    /// DNS resolution failed
    #[error("DNS resolution failed for {host}: {message}")]
    DnsError { host: String, message: String },

    /// TLS/SSL error
    #[error("TLS error for {url}: {message}")]
    TlsError { url: String, message: String },

    /// HTTP status error with detailed context
    #[error("HTTP {status} {reason} for {method} {url}")]
    HttpError {
        status: u16,
        reason: String,
        method: String,
        url: String,
        headers: Box<HashMap<String, String>>,
        body: Option<Box<String>>,
    },

    /// JSON serialization/deserialization failed
    #[error("JSON error in {context}: {message}")]
    JsonError { context: String, message: String },

    /// Invalid response format
    #[error("Invalid response format: expected {expected}, got {actual}")]
    InvalidResponseFormat { expected: String, actual: String },

    /// URL parsing/building failed
    #[error("URL parse error for {url}: {message}")]
    UrlParseError { url: String, message: String },

    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),

    /// Request building error
    #[error("Request building error for {method} {path}: {message}")]
    RequestBuildError {
        method: String,
        path: String,
        message: String,
    },

    /// Too many redirects
    #[error("Too many redirects ({count}) for {url}")]
    TooManyRedirects { url: String, count: usize },

    /// Body reading error
    #[error("Failed to read response body from {url}: {message}")]
    BodyReadError { url: String, message: String },

    /// Generic request error (catch-all for reqwest errors)
    #[error("HTTP request error: {0}")]
    RequestError(String),
}

impl RetrofitError {
    /// Create a connection error
    pub fn connection_error(url: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ConnectionError {
            url: url.into(),
            message: message.into(),
        }
    }

    /// Create a timeout error
    pub fn timeout_error(
        method: impl Into<String>,
        url: impl Into<String>,
        duration: Duration,
    ) -> Self {
        Self::TimeoutError {
            method: method.into(),
            url: url.into(),
            duration,
        }
    }

    /// Create an HTTP error
    pub fn http_error(
        status: u16,
        method: impl Into<String>,
        url: impl Into<String>,
        body: Option<String>,
    ) -> Self {
        let reason = Self::status_reason(status);
        Self::HttpError {
            status,
            reason,
            method: method.into(),
            url: url.into(),
            headers: Box::new(HashMap::new()),
            body: body.map(Box::new),
        }
    }

    /// Create an HTTP error with headers
    pub fn http_error_with_headers(
        status: u16,
        method: impl Into<String>,
        url: impl Into<String>,
        headers: HashMap<String, String>,
        body: Option<String>,
    ) -> Self {
        let reason = Self::status_reason(status);
        Self::HttpError {
            status,
            reason,
            method: method.into(),
            url: url.into(),
            headers: Box::new(headers),
            body: body.map(Box::new),
        }
    }

    /// Get HTTP status reason phrase
    fn status_reason(status: u16) -> String {
        match status {
            400 => "Bad Request".to_string(),
            401 => "Unauthorized".to_string(),
            403 => "Forbidden".to_string(),
            404 => "Not Found".to_string(),
            405 => "Method Not Allowed".to_string(),
            408 => "Request Timeout".to_string(),
            429 => "Too Many Requests".to_string(),
            500 => "Internal Server Error".to_string(),
            502 => "Bad Gateway".to_string(),
            503 => "Service Unavailable".to_string(),
            504 => "Gateway Timeout".to_string(),
            _ if (400..500).contains(&status) => "Client Error".to_string(),
            _ if status >= 500 => "Server Error".to_string(),
            _ => format!("Status {}", status),
        }
    }

    /// Check if this is a timeout error
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::TimeoutError { .. })
    }

    /// Check if this is a client error (4xx)
    pub fn is_client_error(&self) -> bool {
        matches!(self, Self::HttpError { status, .. } if *status >= 400 && *status < 500)
    }

    /// Check if this is a server error (5xx)
    pub fn is_server_error(&self) -> bool {
        matches!(self, Self::HttpError { status, .. } if *status >= 500)
    }

    /// Check if error is retryable
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::TimeoutError { .. } => true,
            Self::ConnectionError { .. } => true,
            Self::HttpError { status, .. } => *status >= 500 || *status == 429,
            Self::TooManyRedirects { .. } => false,
            _ => false,
        }
    }

    /// Get the URL associated with this error, if any
    pub fn url(&self) -> Option<&str> {
        match self {
            Self::ConnectionError { url, .. }
            | Self::TimeoutError { url, .. }
            | Self::DnsError { host: url, .. }
            | Self::TlsError { url, .. }
            | Self::HttpError { url, .. }
            | Self::UrlParseError { url, .. }
            | Self::TooManyRedirects { url, .. }
            | Self::BodyReadError { url, .. } => Some(url),
            _ => None,
        }
    }
}

/// Convert from reqwest::Error with context
impl From<reqwest::Error> for RetrofitError {
    fn from(err: reqwest::Error) -> Self {
        let url = err
            .url()
            .map(|u| u.to_string())
            .unwrap_or_else(|| "unknown".to_string());

        if err.is_timeout() {
            Self::TimeoutError {
                method: "UNKNOWN".to_string(),
                url,
                duration: Duration::from_secs(30), // Default, actual duration unknown
            }
        } else if err.is_connect() {
            Self::ConnectionError {
                url,
                message: err.to_string(),
            }
        } else if err.is_body() || err.is_decode() {
            Self::BodyReadError {
                url,
                message: err.to_string(),
            }
        } else {
            Self::RequestError(err.to_string())
        }
    }
}

/// Convert from serde_json::Error with context
impl From<serde_json::Error> for RetrofitError {
    fn from(err: serde_json::Error) -> Self {
        Self::JsonError {
            context: "unknown".to_string(),
            message: err.to_string(),
        }
    }
}

/// Result type alias for Retrofit operations
pub type Result<T> = std::result::Result<T, RetrofitError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_error() {
        let error = RetrofitError::connection_error("https://api.example.com", "refused");
        assert!(error.to_string().contains("Connection failed"));
        assert!(error.to_string().contains("api.example.com"));
        assert!(error.url().unwrap().contains("api.example.com"));
    }

    #[test]
    fn test_timeout_error() {
        let error =
            RetrofitError::timeout_error("GET", "https://api.example.com", Duration::from_secs(30));
        assert!(error.to_string().contains("Request timeout"));
        assert!(error.is_timeout());
        assert!(error.is_retryable());
    }

    #[test]
    fn test_http_error() {
        let error = RetrofitError::http_error(
            404,
            "GET",
            "https://api.example.com/users",
            Some("{}".to_string()),
        );
        assert!(error.to_string().contains("404"));
        assert!(error.to_string().contains("Not Found"));
        assert!(error.is_client_error());
        assert!(!error.is_server_error());
        assert!(!error.is_retryable());
    }

    #[test]
    fn test_http_500_error() {
        let error = RetrofitError::http_error(
            500,
            "POST",
            "https://api.example.com/data",
            Some("error".to_string()),
        );
        assert!(error.is_server_error());
        assert!(!error.is_client_error());
        assert!(error.is_retryable()); // 5xx errors are retryable
    }

    #[test]
    fn test_config_error() {
        let error = RetrofitError::ConfigError("base_url is required".to_string());
        assert!(error.to_string().contains("Configuration error"));
        assert!(error.to_string().contains("base_url is required"));
    }

    #[test]
    fn test_json_error() {
        let error = RetrofitError::JsonError {
            context: "response deserialization".to_string(),
            message: "expected string".to_string(),
        };
        assert!(error.to_string().contains("JSON error"));
        assert!(error.to_string().contains("response deserialization"));
    }

    #[test]
    fn test_url_parse_error() {
        let error = RetrofitError::UrlParseError {
            url: "/invalid".to_string(),
            message: "missing scheme".to_string(),
        };
        assert!(error.to_string().contains("URL parse error"));
        assert!(error.url().unwrap().contains("/invalid"));
    }

    #[test]
    fn test_is_retryable() {
        assert!(RetrofitError::timeout_error("GET", "url", Duration::from_secs(1)).is_retryable());
        assert!(RetrofitError::connection_error("url", "msg").is_retryable());
        assert!(RetrofitError::http_error(500, "GET", "url", None).is_retryable());
        assert!(RetrofitError::http_error(429, "GET", "url", None).is_retryable());
        assert!(!RetrofitError::http_error(404, "GET", "url", None).is_retryable());
    }

    #[test]
    fn test_status_reason() {
        let error = RetrofitError::http_error(401, "GET", "url", None);
        assert!(error.to_string().contains("Unauthorized"));

        let error = RetrofitError::http_error(503, "GET", "url", None);
        assert!(error.to_string().contains("Service Unavailable"));
    }
}
