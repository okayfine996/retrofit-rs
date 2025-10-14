use crate::async_client::interceptor::{Request, Response};
use crate::async_client::interceptors::{auth::*, logging::*};

#[tokio::test]
async fn test_logging_interceptor_levels() {
    let basic = LoggingInterceptor::basic();
    let headers = LoggingInterceptor::headers();
    let body = LoggingInterceptor::body();

    // Just check they can be created
    assert_eq!(
        std::mem::discriminant(&basic.level),
        std::mem::discriminant(&LogLevel::Basic)
    );
    assert_eq!(
        std::mem::discriminant(&headers.level),
        std::mem::discriminant(&LogLevel::Headers)
    );
    assert_eq!(
        std::mem::discriminant(&body.level),
        std::mem::discriminant(&LogLevel::Body)
    );
}

#[test]
fn test_auth_interceptor_bearer() {
    let interceptor = AuthInterceptor::bearer("test-token");
    match &interceptor.auth_type {
        AuthType::Bearer(token) => assert_eq!(token, "test-token"),
        _ => panic!("Expected Bearer auth type"),
    }
}

#[test]
fn test_auth_interceptor_basic() {
    let interceptor = AuthInterceptor::basic("user", "pass");
    match &interceptor.auth_type {
        AuthType::Basic { username, password } => {
            assert_eq!(username, "user");
            assert_eq!(password, "pass");
        }
        _ => panic!("Expected Basic auth type"),
    }
}

#[test]
fn test_auth_interceptor_api_key() {
    let interceptor = AuthInterceptor::api_key("X-API-Key", "secret");
    match &interceptor.auth_type {
        AuthType::ApiKey { header, value } => {
            assert_eq!(header, "X-API-Key");
            assert_eq!(value, "secret");
        }
        _ => panic!("Expected ApiKey auth type"),
    }
}

#[test]
fn test_request_creation() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/test".to_string(),
        headers: vec![
            ("Authorization".to_string(), "Bearer token".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ],
        body: None,
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://api.example.com/test");
    assert_eq!(request.headers.len(), 2);
    assert!(request.body.is_none());
}

#[test]
fn test_response_creation() {
    let response = Response {
        status: 200,
        headers: vec![("Content-Type".to_string(), "application/json".to_string())],
        body: "{\"success\": true}".to_string(),
    };

    assert_eq!(response.status, 200);
    assert_eq!(response.headers.len(), 1);
    assert!(response.body.contains("success"));
}

#[test]
fn test_log_level_ordering() {
    assert!(LogLevel::Basic < LogLevel::Headers);
    assert!(LogLevel::Headers < LogLevel::Body);
    assert!(LogLevel::Basic <= LogLevel::Basic);
}

#[test]
fn test_log_level_equality() {
    assert_eq!(LogLevel::Basic, LogLevel::Basic);
    assert_eq!(LogLevel::Headers, LogLevel::Headers);
    assert_eq!(LogLevel::Body, LogLevel::Body);
    assert_ne!(LogLevel::Basic, LogLevel::Headers);
}
