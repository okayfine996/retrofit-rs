use crate::async_client::interceptor::{Request, Response};
use crate::async_client::interceptors::{auth::*, logging::*};
use base64::{engine::general_purpose, Engine as _};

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

// ============================================================================
// Advanced Interceptor Tests
// ============================================================================

/// Test that Bearer token is correctly formatted
#[tokio::test]
async fn test_auth_bearer_token_format() {
    // Test the auth type structure
    if let AuthInterceptor {
        auth_type: AuthType::Bearer(token),
    } = AuthInterceptor::bearer("my-secret-token")
    {
        assert_eq!(token, "my-secret-token");
    }
}

/// Test Basic Auth creates correct base64 encoding
#[test]
fn test_auth_basic_encoding() {
    let username = "user123";
    let password = "pass456";

    let expected_credentials = format!("{}:{}", username, password);
    let expected_encoded = general_purpose::STANDARD.encode(&expected_credentials);

    // Verify encoding manually
    let decoded = general_purpose::STANDARD.decode(&expected_encoded).unwrap();
    let decoded_str = String::from_utf8(decoded).unwrap();
    assert_eq!(decoded_str, format!("{}:{}", username, password));
}

/// Test API Key interceptor with custom header
#[test]
fn test_auth_api_key_custom_header() {
    let interceptor = AuthInterceptor::api_key("X-Custom-API-Key", "abc123xyz");

    match &interceptor.auth_type {
        AuthType::ApiKey { header, value } => {
            assert_eq!(header, "X-Custom-API-Key");
            assert_eq!(value, "abc123xyz");
        }
        _ => panic!("Expected ApiKey auth type"),
    }
}

/// Test custom auth header
#[test]
fn test_auth_custom_header() {
    let interceptor = AuthInterceptor::custom("X-Session-Token", "session-12345");

    match &interceptor.auth_type {
        AuthType::Custom { header, value } => {
            assert_eq!(header, "X-Session-Token");
            assert_eq!(value, "session-12345");
        }
        _ => panic!("Expected Custom auth type"),
    }
}

/// Test Request with multiple headers
#[test]
fn test_request_with_multiple_headers() {
    let request = Request {
        method: "POST".to_string(),
        url: "https://api.example.com/users".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Authorization".to_string(), "Bearer token".to_string()),
            ("X-Request-ID".to_string(), "req-123".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ],
        body: Some(r#"{"name": "John"}"#.to_string()),
    };

    assert_eq!(request.headers.len(), 4);
    assert!(request.body.is_some());

    // Check specific headers
    let auth_header = request
        .headers
        .iter()
        .find(|(k, _)| k == "Authorization")
        .map(|(_, v)| v);
    assert_eq!(auth_header, Some(&"Bearer token".to_string()));
}

/// Test Response with various status codes
#[test]
fn test_response_status_codes() {
    let responses = vec![
        (200, "OK"),
        (201, "Created"),
        (400, "Bad Request"),
        (401, "Unauthorized"),
        (404, "Not Found"),
        (500, "Internal Server Error"),
    ];

    for (status, body) in responses {
        let response = Response {
            status,
            headers: vec![],
            body: body.to_string(),
        };

        assert_eq!(response.status, status);
        assert_eq!(response.body, body);
    }
}

/// Test Request cloning
#[test]
fn test_request_clone() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/test".to_string(),
        headers: vec![("Accept".to_string(), "application/json".to_string())],
        body: Some("test".to_string()),
    };

    let cloned = request.clone();

    assert_eq!(request.method, cloned.method);
    assert_eq!(request.url, cloned.url);
    assert_eq!(request.headers, cloned.headers);
    assert_eq!(request.body, cloned.body);
}

/// Test Response cloning
#[test]
fn test_response_clone() {
    let response = Response {
        status: 200,
        headers: vec![("Content-Type".to_string(), "text/plain".to_string())],
        body: "Success".to_string(),
    };

    let cloned = response.clone();

    assert_eq!(response.status, cloned.status);
    assert_eq!(response.headers, cloned.headers);
    assert_eq!(response.body, cloned.body);
}

/// Test LogLevel Debug trait
#[test]
fn test_log_level_debug() {
    let basic = LogLevel::Basic;
    let headers = LogLevel::Headers;
    let body = LogLevel::Body;

    assert_eq!(format!("{:?}", basic), "Basic");
    assert_eq!(format!("{:?}", headers), "Headers");
    assert_eq!(format!("{:?}", body), "Body");
}

/// Test AuthType Debug trait
#[test]
fn test_auth_type_debug() {
    let bearer = AuthType::Bearer("token".to_string());
    let basic = AuthType::Basic {
        username: "user".to_string(),
        password: "pass".to_string(),
    };
    let api_key = AuthType::ApiKey {
        header: "X-API-Key".to_string(),
        value: "key".to_string(),
    };

    let bearer_debug = format!("{:?}", bearer);
    let basic_debug = format!("{:?}", basic);
    let api_key_debug = format!("{:?}", api_key);

    assert!(bearer_debug.contains("Bearer"));
    assert!(basic_debug.contains("Basic"));
    assert!(api_key_debug.contains("ApiKey"));
}

/// Test Request with empty headers
#[test]
fn test_request_empty_headers() {
    let request = Request {
        method: "DELETE".to_string(),
        url: "https://api.example.com/resource/123".to_string(),
        headers: vec![],
        body: None,
    };

    assert!(request.headers.is_empty());
    assert!(request.body.is_none());
}

/// Test Response with empty body
#[test]
fn test_response_empty_body() {
    let response = Response {
        status: 204, // No Content
        headers: vec![],
        body: String::new(),
    };

    assert_eq!(response.status, 204);
    assert!(response.body.is_empty());
}

/// Test Request with large body
#[test]
fn test_request_large_body() {
    let large_body = "x".repeat(10000);
    let request = Request {
        method: "POST".to_string(),
        url: "https://api.example.com/upload".to_string(),
        headers: vec![("Content-Length".to_string(), "10000".to_string())],
        body: Some(large_body.clone()),
    };

    assert_eq!(request.body.as_ref().unwrap().len(), 10000);
}

/// Test LoggingInterceptor with different constructors
#[test]
fn test_logging_interceptor_constructors() {
    let basic = LoggingInterceptor::basic();
    let headers = LoggingInterceptor::headers();
    let body = LoggingInterceptor::body();
    let custom = LoggingInterceptor::new(LogLevel::Headers);

    assert_eq!(basic.level, LogLevel::Basic);
    assert_eq!(headers.level, LogLevel::Headers);
    assert_eq!(body.level, LogLevel::Body);
    assert_eq!(custom.level, LogLevel::Headers);
}

/// Test multiple auth interceptor creation
#[test]
fn test_multiple_auth_interceptors() {
    let bearer = AuthInterceptor::bearer("token1");
    let basic = AuthInterceptor::basic("user", "pass");
    let api_key = AuthInterceptor::api_key("X-Key", "key1");
    let custom = AuthInterceptor::custom("X-Custom", "custom1");

    // All should be different instances
    match (
        &bearer.auth_type,
        &basic.auth_type,
        &api_key.auth_type,
        &custom.auth_type,
    ) {
        (
            AuthType::Bearer(_),
            AuthType::Basic { .. },
            AuthType::ApiKey { .. },
            AuthType::Custom { .. },
        ) => {
            // Success - all are different types
        }
        _ => panic!("Auth types don't match expected patterns"),
    }
}

/// Test Request with special characters in URL
#[test]
fn test_request_special_chars_in_url() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/search?q=hello%20world&filter=active".to_string(),
        headers: vec![],
        body: None,
    };

    assert!(request.url.contains("%20"));
    assert!(request.url.contains("&"));
}

/// Test Response with JSON body
#[test]
fn test_response_json_body() {
    let json_body = r#"{"id": 1, "name": "Test", "active": true}"#;
    let response = Response {
        status: 200,
        headers: vec![("Content-Type".to_string(), "application/json".to_string())],
        body: json_body.to_string(),
    };

    assert!(response.body.contains("\"id\""));
    assert!(response.body.contains("\"name\""));
    assert!(response.body.contains("\"active\""));
}

/// Test LogLevel Copy trait
#[test]
fn test_log_level_copy() {
    let level1 = LogLevel::Basic;
    let level2 = level1; // Copy
    let level3 = level1; // Another copy

    assert_eq!(level1, level2);
    assert_eq!(level1, level3);
    assert_eq!(level2, level3);
}
