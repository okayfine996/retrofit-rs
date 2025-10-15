#![cfg(feature = "sync")]

use retrofit_rs::{api, get, post, Body, Path, Query, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct TestData {
    id: u32,
    name: String,
}

// Test blocking API trait definition
#[api("https://httpbin.org", blocking)]
trait TestApi {
    #[get("/get")]
    fn simple_get(&self) -> Result<serde_json::Value>;

    #[get("/status/{code}")]
    fn get_with_path(&self, code: Path<u32>) -> Result<serde_json::Value>;

    #[get("/get")]
    fn get_with_query(&self, param: Query<String>) -> Result<serde_json::Value>;

    #[post("/post")]
    fn post_with_body(&self, data: Body<TestData>) -> Result<serde_json::Value>;
}

#[test]
fn test_blocking_api_client_creation() {
    let result = TestApiClient::new();
    assert!(result.is_ok());
}

#[test]
fn test_blocking_api_with_custom_client() {
    let client = retrofit_rs::blocking::BlockingRetrofit::builder()
        .base_url("https://httpbin.org")
        .build()
        .unwrap();

    let _api = TestApiClient::with_client(client);
    // If we get here without panic, the test passes
}

#[test]
#[ignore] // Ignore by default to avoid network calls in CI
fn test_blocking_simple_get() {
    let api = TestApiClient::new().unwrap();
    let result = api.simple_get();
    assert!(result.is_ok());
}

#[test]
#[ignore] // Ignore by default to avoid network calls in CI
fn test_blocking_path_param() {
    let api = TestApiClient::new().unwrap();
    let result = api.get_with_path(Path::new(200));
    assert!(result.is_ok());
}

#[test]
#[ignore] // Ignore by default to avoid network calls in CI
fn test_blocking_query_param() {
    let api = TestApiClient::new().unwrap();
    let result = api.get_with_query(Query::new("test_value".to_string()));
    assert!(result.is_ok());
}

#[test]
#[ignore] // Ignore by default to avoid network calls in CI
fn test_blocking_post_body() {
    let api = TestApiClient::new().unwrap();
    let data = TestData {
        id: 1,
        name: "test".to_string(),
    };
    let result = api.post_with_body(Body::new(data));
    assert!(result.is_ok());
}

// Test to ensure blocking API doesn't require async runtime
#[test]
fn test_blocking_no_async_runtime() {
    // This test proves that blocking API can be used without tokio
    // If this compiles and runs, it means no async runtime is required
    let client = retrofit_rs::blocking::BlockingRetrofit::builder()
        .base_url("https://httpbin.org")
        .build();

    assert!(client.is_ok());

    // Note: We're not in an async context here, which is the point
}
