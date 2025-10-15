use crate::sync_client::interceptor::{Request, Response};
use crate::sync_client::interceptors::{auth::*, logging::*};
use base64::{engine::general_purpose, Engine as _};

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

// ============================================================================
// Advanced Interceptor Tests (Sync Version)
// ============================================================================

/// Test Basic Auth base64 encoding
#[test]
fn test_auth_basic_base64_encoding() {
    let username = "admin";
    let password = "secret123";

    let credentials = format!("{}:{}", username, password);
    let encoded = general_purpose::STANDARD.encode(&credentials);

    // Verify we can decode it back
    let decoded = general_purpose::STANDARD.decode(&encoded).unwrap();
    let decoded_str = String::from_utf8(decoded).unwrap();
    assert_eq!(decoded_str, credentials);
}

/// Test API Key with various header names
#[test]
fn test_auth_api_key_various_headers() {
    let headers = vec![
        ("X-API-Key", "key1"),
        ("X-Auth-Token", "token1"),
        ("Authorization", "ApiKey abc123"),
        ("X-Custom-Header", "custom-value"),
    ];

    for (header, value) in headers {
        let interceptor = AuthInterceptor::api_key(header, value);
        match &interceptor.auth_type {
            AuthType::ApiKey {
                header: h,
                value: v,
            } => {
                assert_eq!(h, header);
                assert_eq!(v, value);
            }
            _ => panic!("Expected ApiKey auth type"),
        }
    }
}

/// Test Request with various HTTP methods
#[test]
fn test_request_http_methods() {
    let methods = vec!["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];

    for method in methods {
        let request = Request {
            method: method.to_string(),
            url: "https://api.example.com/resource".to_string(),
            headers: vec![],
            body: None,
        };
        assert_eq!(request.method, method);
    }
}

/// Test Response with different content types
#[test]
fn test_response_content_types() {
    let content_types = vec![
        "application/json",
        "text/plain",
        "text/html",
        "application/xml",
        "multipart/form-data",
    ];

    for content_type in content_types {
        let response = Response {
            status: 200,
            headers: vec![("Content-Type".to_string(), content_type.to_string())],
            body: "test".to_string(),
        };

        let ct = response
            .headers
            .iter()
            .find(|(k, _)| k == "Content-Type")
            .map(|(_, v)| v.as_str());
        assert_eq!(ct, Some(content_type));
    }
}

/// Test Request cloning
#[test]
fn test_request_clone() {
    let request = Request {
        method: "POST".to_string(),
        url: "https://api.example.com/data".to_string(),
        headers: vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ],
        body: Some(r#"{"key": "value"}"#.to_string()),
    };

    let cloned = request.clone();

    assert_eq!(request.method, cloned.method);
    assert_eq!(request.url, cloned.url);
    assert_eq!(request.headers.len(), cloned.headers.len());
    assert_eq!(request.body, cloned.body);
}

/// Test Response cloning with large body
#[test]
fn test_response_clone_large_body() {
    let large_body = "x".repeat(5000);
    let response = Response {
        status: 200,
        headers: vec![("Content-Length".to_string(), "5000".to_string())],
        body: large_body.clone(),
    };

    let cloned = response.clone();

    assert_eq!(response.status, cloned.status);
    assert_eq!(response.body.len(), cloned.body.len());
    assert_eq!(response.body, cloned.body);
}

/// Test LogLevel partial ordering
#[test]
fn test_log_level_partial_ord() {
    assert!(LogLevel::Basic < LogLevel::Headers);
    assert!(LogLevel::Headers < LogLevel::Body);
    assert!(LogLevel::Basic < LogLevel::Body);
    assert!(LogLevel::Body >= LogLevel::Basic);
    assert!(LogLevel::Basic <= LogLevel::Basic);
}

/// Test AuthType Clone
#[test]
fn test_auth_type_clone() {
    let bearer = AuthType::Bearer("token".to_string());
    let basic = AuthType::Basic {
        username: "user".to_string(),
        password: "pass".to_string(),
    };

    let bearer_clone = bearer.clone();
    let basic_clone = basic.clone();

    match (&bearer, &bearer_clone) {
        (AuthType::Bearer(t1), AuthType::Bearer(t2)) => assert_eq!(t1, t2),
        _ => panic!("Bearer clone failed"),
    }

    match (&basic, &basic_clone) {
        (
            AuthType::Basic {
                username: u1,
                password: p1,
            },
            AuthType::Basic {
                username: u2,
                password: p2,
            },
        ) => {
            assert_eq!(u1, u2);
            assert_eq!(p1, p2);
        }
        _ => panic!("Basic clone failed"),
    }
}

/// Test Request with URL encoding
#[test]
fn test_request_url_encoding() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/search?q=hello+world&lang=en".to_string(),
        headers: vec![],
        body: None,
    };

    assert!(request.url.contains("?"));
    assert!(request.url.contains("&"));
    assert!(request.url.contains("="));
}

/// Test Response with error status codes
#[test]
fn test_response_error_status_codes() {
    let error_codes = vec![400, 401, 403, 404, 500, 502, 503];

    for code in error_codes {
        let response = Response {
            status: code,
            headers: vec![],
            body: format!("Error {}", code),
        };
        assert_eq!(response.status, code);
        assert!(response.status >= 400);
    }
}

/// Test Request with multiple headers of same name
#[test]
fn test_request_duplicate_header_names() {
    let request = Request {
        method: "GET".to_string(),
        url: "https://api.example.com/test".to_string(),
        headers: vec![
            ("Accept".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "text/html".to_string()),
        ],
        body: None,
    };

    // Should have both headers
    let accept_headers: Vec<_> = request
        .headers
        .iter()
        .filter(|(k, _)| k == "Accept")
        .collect();
    assert_eq!(accept_headers.len(), 2);
}

/// Test Response with empty headers
#[test]
fn test_response_no_headers() {
    let response = Response {
        status: 200,
        headers: vec![],
        body: "OK".to_string(),
    };

    assert!(response.headers.is_empty());
}

/// Test Request with JSON body
#[test]
fn test_request_json_body() {
    let json = r#"{"name": "John Doe", "age": 30, "email": "john@example.com"}"#;
    let request = Request {
        method: "POST".to_string(),
        url: "https://api.example.com/users".to_string(),
        headers: vec![("Content-Type".to_string(), "application/json".to_string())],
        body: Some(json.to_string()),
    };

    assert!(request.body.is_some());
    let body = request.body.unwrap();
    assert!(body.contains("John Doe"));
    assert!(body.contains("\"age\": 30"));
}

/// Test LoggingInterceptor constructors
#[test]
fn test_logging_interceptor_all_constructors() {
    let basic = LoggingInterceptor::basic();
    let headers = LoggingInterceptor::headers();
    let body = LoggingInterceptor::body();
    let custom = LoggingInterceptor::new(LogLevel::Body);

    assert_eq!(basic.level, LogLevel::Basic);
    assert_eq!(headers.level, LogLevel::Headers);
    assert_eq!(body.level, LogLevel::Body);
    assert_eq!(custom.level, LogLevel::Body);
}

/// Test AuthInterceptor all types
#[test]
fn test_auth_interceptor_all_types() {
    let bearer = AuthInterceptor::bearer("token");
    let basic = AuthInterceptor::basic("user", "pass");
    let api_key = AuthInterceptor::api_key("X-Key", "key");
    let custom = AuthInterceptor::custom("X-Custom", "value");

    // Verify all can be created
    matches!(bearer.auth_type, AuthType::Bearer(_));
    matches!(basic.auth_type, AuthType::Basic { .. });
    matches!(api_key.auth_type, AuthType::ApiKey { .. });
    matches!(custom.auth_type, AuthType::Custom { .. });
}

/// Test Request with empty URL
#[test]
fn test_request_empty_url() {
    let request = Request {
        method: "GET".to_string(),
        url: String::new(),
        headers: vec![],
        body: None,
    };

    assert!(request.url.is_empty());
}

/// Test Response with Unicode in body
#[test]
fn test_response_unicode_body() {
    let response = Response {
        status: 200,
        headers: vec![(
            "Content-Type".to_string(),
            "text/plain; charset=utf-8".to_string(),
        )],
        body: "Hello 世界 🌍".to_string(),
    };

    assert!(response.body.contains("世界"));
    assert!(response.body.contains("🌍"));
}

/// Test LogLevel Debug formatting
#[test]
fn test_log_level_debug_format() {
    assert_eq!(format!("{:?}", LogLevel::Basic), "Basic");
    assert_eq!(format!("{:?}", LogLevel::Headers), "Headers");
    assert_eq!(format!("{:?}", LogLevel::Body), "Body");
}

/// Test Request with max body size
#[test]
fn test_request_max_body_size() {
    let max_body = "x".repeat(100_000); // 100KB
    let request = Request {
        method: "POST".to_string(),
        url: "https://api.example.com/upload".to_string(),
        headers: vec![("Content-Length".to_string(), "100000".to_string())],
        body: Some(max_body),
    };

    assert_eq!(request.body.as_ref().unwrap().len(), 100_000);
}

/// Test Response success status codes
#[test]
fn test_response_success_status_codes() {
    let success_codes = vec![200, 201, 202, 204, 206];

    for code in success_codes {
        let response = Response {
            status: code,
            headers: vec![],
            body: String::new(),
        };
        assert!(response.status >= 200 && response.status < 300);
    }
}
