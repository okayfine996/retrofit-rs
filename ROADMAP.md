# Retrofit Implementation Roadmap

## Phase 1: Core Features ✅ (Completed)

### Basic Infrastructure
- [x] Project structure setup
- [x] Dependencies configuration
- [x] Error type definitions

### HTTP Client
- [x] Retrofit client wrapper
- [x] RetrofitBuilder (builder pattern)
- [x] HTTP requests based on reqwest
- [x] Timeout configuration
- [x] Header management (global and request-level)

### Request Building
- [x] RequestBuilder implementation
- [x] Path parameter support (`/users/{id}`)
- [x] Query parameter support (`?page=1&size=10`)
- [x] JSON request body support
- [x] URL building and validation

### HTTP Methods
- [x] GET requests
- [x] POST requests
- [x] PUT requests
- [x] DELETE requests
- [x] PATCH requests

### Response Handling
- [x] Automatic JSON deserialization
- [x] Text responses
- [x] HTTP status code handling
- [x] Error response handling

### Examples and Documentation
- [x] Simple usage examples
- [x] GitHub API example
- [x] Advanced usage example
- [x] Design documentation
- [x] README documentation
- [x] Quick start guide

## Phase 2: Procedural Macro Support ✅ (Completed)

### Macro Foundation
- [x] Create `ferrite-macros` crate
- [x] Set up proc-macro2, syn, quote dependencies
- [x] Basic macro framework

### API Definition Macros
- [x] `#[api]` attribute macro
  - [x] Trait parsing
  - [x] Base URL configuration
  - [x] Method code generation

### HTTP Method Annotations
- [x] `#[get("path")]`
- [x] `#[post("path")]`
- [x] `#[put("path")]`
- [x] `#[delete("path")]`
- [x] `#[patch("path")]`
- [x] `#[head("path")]`

### Parameter Handling
- [x] Path parameters (implicit by name matching)
- [x] Query parameters (implicit from URL)
- [x] Request body support
- [ ] `#[header]` - Header parameters (future)
- [ ] `#[field]` - Form fields (future)

### Code Generation
- [x] Automatic trait method implementation
- [x] Request building code generation
- [x] Type conversion handling
- [x] Error handling code generation

### Example
```rust
#[ferrite::api("https://api.github.com")]
trait GitHubApi {
    #[get("/users/{username}")]
    async fn get_user(&self, username: &str) -> Result<User>;

    #[get("/users/{username}/repos?per_page={per_page}")]
    async fn list_repos(
        &self,
        username: &str,
        per_page: u32,
    ) -> Result<Vec<Repo>>;

    #[post("/users")]
    async fn create_user(&self, user: User) -> Result<User>;
}

// Usage
let api = GitHubApiClient::new()?;
let user = api.get_user("octocat").await?;
```

## Phase 3: Advanced Features ✅ (Completed)

### Interceptor System
- [x] Request interceptor interface
- [x] Response interceptor interface
- [x] Interceptor chain
- [x] Logging interceptor
- [x] Authentication interceptor
- [x] Retry interceptor

```rust
trait Interceptor {
    async fn intercept(&self, chain: &mut Chain) -> Result<Response>;
}

let client = Retrofit::builder()
    .add_interceptor(LoggingInterceptor::new())
    .add_interceptor(AuthInterceptor::bearer(token))
    .add_interceptor(RetryInterceptor::new(3))
    .build()?;
```

## Phase 4: Future Enhancements 🔮

### Converter System
- [ ] Custom converter interface
- [x] JSON converter (available)
- [ ] XML converter
- [ ] Protocol Buffers converter
- [ ] Custom format converters

```rust
trait Converter {
    fn to_request_body<T: Serialize>(&self, value: &T) -> Result<String>;
    fn from_response_body<T: DeserializeOwned>(&self, body: &str) -> Result<T>;
}
```

### Enhanced Retry Mechanism
- [x] Automatic retry configuration
- [ ] Retry strategies (exponential backoff, fixed delay)
- [x] Retry conditions (network errors, specific status codes)
- [x] Maximum retry count

```rust
let client = Retrofit::builder()
    .add_interceptor(
        RetryInterceptor::new(3)
            .with_delay(Duration::from_secs(1))
            .retry_on_timeout(true)
            .retry_on_5xx(true)
    )
    .build()?;
```

### Caching Support
- [ ] Response caching
- [ ] Cache strategies (memory, disk)
- [ ] Cache expiration
- [ ] Cache validation (ETag, Last-Modified)

```rust
let client = Retrofit::builder()
    .cache(Cache::memory(100))
    .build()?;
```

### File Operations
- [ ] File upload (multipart/form-data)
- [ ] File download
- [ ] Progress callbacks
- [ ] Streaming

```rust
#[ferrite::api("https://api.example.com")]
trait FileApi {
    #[post("/upload")]
    #[multipart]
    async fn upload_file(
        &self,
        file: File,
        description: &str,
    ) -> Result<UploadResponse>;

    #[get("/download/{id}")]
    #[streaming]
    async fn download_file(&self, id: u64) -> Result<Stream>;
}
```

### WebSocket Support
- [ ] WebSocket connections
- [ ] Message send/receive
- [ ] Connection management
- [ ] Heartbeat mechanism

```rust
#[ferrite::api("wss://api.example.com")]
trait WebSocketApi {
    #[websocket("/ws")]
    async fn connect(&self) -> Result<WebSocketConnection>;
}
```

### Mock and Testing
- [ ] Mock server
- [ ] Request recording and verification
- [ ] Response simulation
- [ ] Testing utilities

```rust
#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn test_api() {
        let mock = MockServer::start().await;
        mock.expect_get("/users/1")
            .respond_with(json!({"id": 1, "name": "Test"}));

        let client = Retrofit::builder()
            .base_url(&mock.url())
            .build()?;

        // Test...
    }
}
```

### Performance Optimizations
- [ ] Connection pool configuration
- [ ] DNS caching
- [ ] Compression support (gzip, brotli)
- [ ] HTTP/2 support
- [ ] Request batching

### Monitoring and Metrics
- [ ] Request counting
- [ ] Response time statistics
- [ ] Error rate statistics
- [ ] Custom metrics

```rust
let client = Retrofit::builder()
    .metrics(MetricsCollector::new())
    .build()?;

// Get metrics
let metrics = client.metrics();
println!("Total requests: {}", metrics.total_requests());
println!("Average response time: {:?}", metrics.avg_response_time());
```

## Phase 5: Ecosystem 🌟 (Long-term)

### Middleware Ecosystem
- [ ] Common middleware library
- [ ] Community-contributed interceptors
- [ ] Third-party service integrations (OAuth, JWT, etc.)

### Documentation and Tools
- [ ] Detailed API documentation
- [ ] Interactive documentation
- [ ] Code generation tools (from OpenAPI/Swagger)
- [ ] CLI tools

### Integrations
- [ ] actix-web integration
- [ ] axum integration
- [ ] tower middleware compatibility
- [ ] tracing integration

### Performance Testing
- [ ] Performance benchmarks
- [ ] Comparison with other libraries
- [ ] Optimization recommendations

## Contributing

### How to Participate

1. **Choose a Task**
   - Review uncompleted features
   - Discuss your ideas in Issues

2. **Development**
   - Fork the project
   - Create a feature branch
   - Write code and tests

3. **Submit**
   - Ensure tests pass
   - Update documentation
   - Submit a Pull Request

### Priority

**High Priority**
- Enhanced error handling
- More comprehensive testing
- Additional built-in interceptors

**Medium Priority**
- File upload/download
- Caching support
- Mock testing utilities

**Low Priority**
- WebSocket support
- Advanced monitoring
- Additional converters

## Version Plan

- **v0.1.0** - Basic features
- **v0.2.0** - Procedural macro support
- **v0.3.0** (current) - Interceptors and advanced features
- **v0.4.0** - File operations and streaming
- **v1.0.0** - Stable release

## Inspiration

- [Square Retrofit](https://square.github.io/retrofit/) - Java
- [reqwest](https://github.com/seanmonstar/reqwest) - Rust HTTP client
- [axios](https://axios-http.com/) - JavaScript HTTP client

## License

MIT License
