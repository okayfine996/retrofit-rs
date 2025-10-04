use thiserror::Error;

/// Ferrite error types
#[derive(Error, Debug)]
pub enum FerriteError {
    /// HTTP request failed
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    /// JSON serialization/deserialization failed
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),

    /// URL parsing failed
    #[error("URL parse error: {0}")]
    UrlParseError(String),

    /// HTTP status code error
    #[error("HTTP error: status {status}, body: {body}")]
    HttpError { status: u16, body: String },

    /// Configuration error
    #[error("Config error: {0}")]
    ConfigError(String),
}

/// Result type alias for Ferrite operations
pub type Result<T> = std::result::Result<T, FerriteError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_parse_error() {
        let error = FerriteError::UrlParseError("invalid url".to_string());
        assert!(error.to_string().contains("URL parse error"));
        assert!(error.to_string().contains("invalid url"));
    }

    #[test]
    fn test_http_error() {
        let error = FerriteError::HttpError {
            status: 404,
            body: "Not Found".to_string(),
        };
        assert!(error.to_string().contains("404"));
        assert!(error.to_string().contains("Not Found"));
    }

    #[test]
    fn test_config_error() {
        let error = FerriteError::ConfigError("base_url is required".to_string());
        assert!(error.to_string().contains("Config error"));
        assert!(error.to_string().contains("base_url is required"));
    }

    #[test]
    fn test_json_error_conversion() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json");
        assert!(json_err.is_err());

        let ferrite_err: FerriteError = json_err.unwrap_err().into();
        match ferrite_err {
            FerriteError::JsonError(_) => (),
            _ => panic!("Expected JsonError"),
        }
    }
}
