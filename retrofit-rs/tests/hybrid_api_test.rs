#![cfg(all(feature = "async", feature = "sync"))]

use retrofit_rs::{api, get, Path, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct IpInfo {
    origin: String,
}

// Define the SAME API in both async and blocking modes
#[api("https://httpbin.org")]
trait AsyncApi {
    #[get("/ip")]
    async fn get_ip(&self) -> Result<IpInfo>;

    #[allow(dead_code)]
    #[get("/status/{code}")]
    async fn get_status(&self, code: Path<u32>) -> Result<String>;
}

#[api("https://httpbin.org", blocking)]
trait BlockingApi {
    #[get("/ip")]
    fn get_ip(&self) -> Result<IpInfo>;

    #[allow(dead_code)]
    #[get("/status/{code}")]
    fn get_status(&self, code: Path<u32>) -> Result<String>;
}

#[test]
fn test_both_clients_can_coexist() {
    // Create both clients in the same test
    let async_client = retrofit_rs::Retrofit::builder()
        .base_url("https://httpbin.org")
        .build();

    let blocking_client = retrofit_rs::blocking::BlockingRetrofit::builder()
        .base_url("https://httpbin.org")
        .build();

    assert!(async_client.is_ok());
    assert!(blocking_client.is_ok());

    // Both API implementations should exist
    let _async_api = AsyncApiClient::with_client(async_client.unwrap());
    let _blocking_api = BlockingApiClient::with_client(blocking_client.unwrap());
}

#[tokio::test]
#[ignore] // Ignore by default to avoid network calls in CI
async fn test_async_api_usage() {
    let api = AsyncApiClient::new().unwrap();
    let result = api.get_ip().await;
    assert!(result.is_ok());

    let ip_info = result.unwrap();
    assert!(!ip_info.origin.is_empty());
}

#[test]
#[ignore] // Ignore by default to avoid network calls in CI
fn test_blocking_api_usage() {
    let api = BlockingApiClient::new().unwrap();
    let result = api.get_ip();
    assert!(result.is_ok());

    let ip_info = result.unwrap();
    assert!(!ip_info.origin.is_empty());
}

// This test demonstrates that you can use both in the same function
#[tokio::test]
#[ignore] // Ignore by default to avoid network calls in CI
async fn test_hybrid_usage() {
    // Use async API
    let async_api = AsyncApiClient::new().unwrap();
    let async_result = async_api.get_ip().await;
    assert!(async_result.is_ok());

    // Use blocking API (even in async context)
    let blocking_api = BlockingApiClient::new().unwrap();
    let blocking_result = blocking_api.get_ip();
    assert!(blocking_result.is_ok());

    // Both should return valid results
    println!("Async IP: {}", async_result.as_ref().unwrap().origin);
    println!("Blocking IP: {}", blocking_result.as_ref().unwrap().origin);
}

#[test]
fn test_different_generated_struct_names() {
    // This test verifies that async and blocking versions generate different structs
    // AsyncApiClient and BlockingApiClient should be different types

    use std::any::TypeId;

    // These are different types, so their TypeIds should be different
    assert_ne!(
        TypeId::of::<AsyncApiClient>(),
        TypeId::of::<BlockingApiClient>()
    );
}

#[test]
fn test_trait_implementation() {
    // Verify that the generated clients implement their respective traits
    fn assert_async_trait<T: AsyncApi>() {}
    fn assert_blocking_trait<T: BlockingApi>() {}

    assert_async_trait::<AsyncApiClient>();
    assert_blocking_trait::<BlockingApiClient>();
}
