# 🔧 Ferrite

[![Crates.io](https://img.shields.io/crates/v/ferrite.svg)](https://crates.io/crates/ferrite)
[![Documentation](https://docs.rs/ferrite/badge.svg)](https://docs.rs/ferrite)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

> A type-safe, declarative HTTP client library for Rust, inspired by Java Retrofit.

## ✨ Features

- 🎯 **Declarative API** - Define your API with simple macros
- 🔒 **Type-Safe** - Compile-time type checking
- ⚡ **Async/Await** - Built on tokio for high performance
- 🔄 **Interceptors** - Powerful middleware system
- 📝 **Auto Serialization** - Automatic JSON handling with serde
- 🛡️ **Memory Safe** - Leveraging Rust's ownership system

## 🚀 Quick Start

Add Ferrite to your `Cargo.toml`:

```toml
[dependencies]
ferrite = "0.3"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
```

Define your API:

```rust
use ferrite::{api, get, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct User {
    id: u64,
    name: String,
}

#[api("https://api.github.com")]
trait GitHubApi {
    #[get("/users/{username}")]
    async fn get_user(&self, username: &str) -> Result<User>;
}

#[tokio::main]
async fn main() -> Result<()> {
    let api = GitHubApiClient::new()?;
    let user = api.get_user("octocat").await?;
    println!("{:#?}", user);
    Ok(())
}
```

## 📖 Documentation

- **[Quick Start Guide](QUICKSTART.md)** - Get started in 10 minutes
- **[Design Document](DESIGN.md)** - Architecture and design decisions
- **[API Documentation](https://docs.rs/ferrite)** - Full API reference

## 💡 Examples

### Basic Usage

```rust
use ferrite::{Ferrite, Result};

let client = Ferrite::builder()
    .base_url("https://api.example.com")
    .build()?;

let request = client.get("/users/{id}")
    .path_param("id", "123");

let user: User = client.execute(request).await?;
```

### With Interceptors

```rust
use ferrite::interceptors::{LoggingInterceptor, AuthInterceptor};

let client = Ferrite::builder()
    .base_url("https://api.example.com")
    .add_interceptor(LoggingInterceptor::body())
    .add_interceptor(AuthInterceptor::bearer("token"))
    .build()?;
```

### Declarative API

```rust
#[api("https://api.example.com")]
trait MyApi {
    #[get("/users/{id}")]
    async fn get_user(&self, id: u64) -> Result<User>;

    #[post("/users")]
    async fn create_user(&self, #[body] user: User) -> Result<User>;
}
```

## 🎯 Run Examples

```bash
# Basic usage
cargo run --example simple_usage

# Declarative API with macros
cargo run --example macro_usage

# Interceptors (logging, auth, retry)
cargo run --example interceptor_usage

# Real-world GitHub API integration
cargo run --example github_api

# Advanced features
cargo run --example advanced_usage
```

## 🔧 Built-in Interceptors

### Logging Interceptor

```rust
use ferrite::interceptors::LoggingInterceptor;

// Basic logging (method and URL)
.add_interceptor(LoggingInterceptor::basic())

// With headers
.add_interceptor(LoggingInterceptor::headers())

// Full logging (including body)
.add_interceptor(LoggingInterceptor::body())
```

### Auth Interceptor

```rust
use ferrite::interceptors::AuthInterceptor;

// Bearer token
.add_interceptor(AuthInterceptor::bearer("token"))

// Basic auth
.add_interceptor(AuthInterceptor::basic("user", "pass"))

// API Key
.add_interceptor(AuthInterceptor::api_key("X-API-Key", "key"))
```

### Retry Interceptor

```rust
use ferrite::interceptors::RetryInterceptor;
use std::time::Duration;

.add_interceptor(
    RetryInterceptor::new(3)
        .with_delay(Duration::from_secs(1))
)
```

## 🏗️ Architecture

```
ferrite/
├── ferrite           # Core library
│   ├── Client        # HTTP client
│   ├── Interceptors  # Middleware system
│   └── Builder       # Fluent API
│
└── ferrite-macros    # Procedural macros
    ├── #[api]        # API definition
    └── #[get/post]   # HTTP methods
```

## 📈 Comparison

| Feature | Java Retrofit | Ferrite |
|---------|--------------|---------|
| API Style | Annotations | Macros ✨ |
| Type Safety | Runtime | **Compile-time** ✅ |
| Async | Callback/RxJava | **async/await** ✅ |
| Performance | JVM overhead | **Zero-cost** ✅ |
| Memory Safety | GC | **Ownership** ✅ |

## 🎓 Why "Ferrite"?

**Ferrite** (铁氧体/铁素体) is a form of iron - perfectly complementing Rust's theme while representing the core strength and reliability of this HTTP client library.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📝 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

Inspired by [Square's Retrofit](https://square.github.io/retrofit/) for Java.

---

**Made with ❤️ and 🦀 by the Rust community**
