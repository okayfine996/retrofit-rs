use crate::sync_client::interceptor::{Request, Response};
use crate::sync_client::interceptors::{auth::*, logging::*};

#[test]
fn test_logging_interceptor_levels() {
    let basic = LoggingInterceptor::basic();
    let headers = LoggingInterceptor::headers();
    let body = LoggingInterceptor::body();

    assert!(basic.level == LogLevel::Basic);
    assert!(headers.level == LogLevel::Headers);
    assert!(body.level == LogLevel::Body);
}

#[test]
fn test_logging_interceptor_ordering() {
    assert!(LogLevel::Basic < LogLevel::Headers);
    assert!(LogLevel::Headers < LogLevel::Body);
}

#[test]
fn test_auth_interceptor_bearer() {
    let interceptor = AuthInterceptor::bearer("test-token");
    match interceptor.auth_type {
        AuthType::Bearer(token) => assert_eq!(token, "test-token"),
        _ => panic!("Expected Bearer auth type"),
    }
}

#[test]
fn test_auth_interceptor_basic() {
    let interceptor = AuthInterceptor::basic("user", "pass");
    match interceptor.auth_type {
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
    match interceptor.auth_type {
        AuthType::ApiKey { header, value } => {
            assert_eq!(header, "X-API-Key");
            assert_eq!(value, "secret");
        }
        _ => panic!("Expected ApiKey auth type"),
    }
}

#[test]
fn test_auth_interceptor_custom() {
    let interceptor = AuthInterceptor::custom("X-Custom", "value");
    match interceptor.auth_type {
        AuthType::Custom { header, value } => {
            assert_eq!(header, "X-Custom");
            assert_eq!(value, "value");
        }
        _ => panic!("Expected Custom auth type"),
    }
}

#[test]
fn test_request_response_types() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/test".to_string(),
        headers: vec![("Content-Type".to_string(), "application/json".to_string())],
        body: Some("test body".to_string()),
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://api.example.com/test");
    assert_eq!(request.headers.len(), 1);
    assert!(request.body.is_some());

    let response = Response {
        status: 200,
        headers: vec![("Content-Type".to_string(), "application/json".to_string())],
        body: "response body".to_string(),
    };

    assert_eq!(response.status, 200);
    assert_eq!(response.headers.len(), 1);
    assert_eq!(response.body, "response body");
}
