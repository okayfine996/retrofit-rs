//! Integration tests for interceptors
//! Tests the actual execution of interceptor chains with real HTTP requests

use serde_json::Value;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ============================================================================
// Async Interceptor Integration Tests
// ============================================================================

#[cfg(feature = "async")]
mod async_interceptor_tests {
    use super::*;
    use retrofit_rs::async_client::interceptors::auth::AuthInterceptor;
    use retrofit_rs::async_client::interceptors::logging::LoggingInterceptor;
    use retrofit_rs::Retrofit;

    #[tokio::test]
    async fn test_async_auth_bearer_interceptor() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/data"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "result": "success"
            })))
            .mount(&mock_server)
            .await;

        let client = Retrofit::builder()
            .base_url(mock_server.uri())
            .add_interceptor(AuthInterceptor::bearer("test-token"))
            .build()
            .unwrap();

        let result = client.execute::<Value>(client.get("/api/data")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_async_logging_interceptor() {
        let mock_server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/test"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "message": "hello"
            })))
            .mount(&mock_server)
            .await;

        let client = Retrofit::builder()
            .base_url(mock_server.uri())
            .add_interceptor(LoggingInterceptor::basic())
            .build()
            .unwrap();

        let result = client.execute::<Value>(client.get("/test")).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_async_multiple_interceptors() {
        let mock_server = MockServer::start().await;

        Mock::given(method("POST"))
            .and(path("/create"))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                "id": 1
            })))
            .mount(&mock_server)
            .await;

        let client = Retrofit::builder()
            .base_url(mock_server.uri())
            .add_interceptor(LoggingInterceptor::headers())
            .add_interceptor(AuthInterceptor::basic("user", "pass"))
            .build()
            .unwrap();

        let data = serde_json::json!({"name": "test"});
        let result = client
            .execute::<Value>(client.post("/create").json_body(&data).unwrap())
            .await;
        assert!(result.is_ok());
    }
}

// ============================================================================
// Sync Interceptor Integration Tests
// ============================================================================

#[cfg(feature = "sync")]
mod sync_interceptor_tests {
    use super::*;
    use retrofit_rs::sync_client::interceptors::auth::AuthInterceptor;
    use retrofit_rs::sync_client::interceptors::logging::LoggingInterceptor;
    use retrofit_rs::BlockingRetrofit;
    use std::sync::Arc;

    #[test]
    fn test_sync_auth_bearer_interceptor() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/api/data"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "result": "success"
                })))
                .mount(&mock_server)
                .await;

            let uri = mock_server.uri();

            let handle = std::thread::spawn(move || {
                let client = BlockingRetrofit::builder()
                    .base_url(&uri)
                    .add_interceptor(Arc::new(AuthInterceptor::bearer("test-token")))
                    .build()
                    .unwrap();

                let result = client.execute::<Value>(client.get("/api/data"));
                assert!(result.is_ok());
            });

            handle.join().unwrap();
        });
    }

    #[test]
    fn test_sync_logging_interceptor() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let mock_server = MockServer::start().await;

            Mock::given(method("GET"))
                .and(path("/test"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "message": "hello"
                })))
                .mount(&mock_server)
                .await;

            let uri = mock_server.uri();

            let handle = std::thread::spawn(move || {
                let client = BlockingRetrofit::builder()
                    .base_url(&uri)
                    .add_interceptor(Arc::new(LoggingInterceptor::basic()))
                    .build()
                    .unwrap();

                let result = client.execute::<Value>(client.get("/test"));
                assert!(result.is_ok());
            });

            handle.join().unwrap();
        });
    }

    #[test]
    fn test_sync_multiple_interceptors() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let mock_server = MockServer::start().await;

            Mock::given(method("POST"))
                .and(path("/create"))
                .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
                    "id": 1
                })))
                .mount(&mock_server)
                .await;

            let uri = mock_server.uri();

            let handle = std::thread::spawn(move || {
                let client = BlockingRetrofit::builder()
                    .base_url(&uri)
                    .add_interceptor(Arc::new(LoggingInterceptor::headers()))
                    .add_interceptor(Arc::new(AuthInterceptor::basic("user", "pass")))
                    .build()
                    .unwrap();

                let data = serde_json::json!({"name": "test"});
                let result =
                    client.execute::<Value>(client.post("/create").json_body(&data).unwrap());
                assert!(result.is_ok());
            });

            handle.join().unwrap();
        });
    }
}
