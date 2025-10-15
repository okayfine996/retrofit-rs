use crate::async_client::interceptor::{Chain, Interceptor, Response};
use crate::core::Result;
use async_trait::async_trait;
use std::time::Instant;

/// Logging interceptor for recording request and response information
pub struct LoggingInterceptor {
    pub(crate) level: LogLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Log only basic info (method and URL)
    Basic,
    /// Log with headers
    Headers,
    /// Log full info (including body)
    Body,
}

impl LoggingInterceptor {
    pub fn new(level: LogLevel) -> Self {
        Self { level }
    }

    pub fn basic() -> Self {
        Self::new(LogLevel::Basic)
    }

    pub fn headers() -> Self {
        Self::new(LogLevel::Headers)
    }

    pub fn body() -> Self {
        Self::new(LogLevel::Body)
    }
}

#[async_trait]
impl Interceptor for LoggingInterceptor {
    async fn intercept(&self, chain: &mut Chain) -> Result<Response> {
        let request = chain.request().clone();
        let start = Instant::now();

        // Log request
        println!("╭─────────────────────────────────────╮");
        println!("│ 🚀 HTTP Request                     │");
        println!("╰─────────────────────────────────────╯");
        println!("  {} {}", request.method, request.url);

        if self.level >= LogLevel::Headers && !request.headers.is_empty() {
            println!("  Headers:");
            for (key, value) in &request.headers {
                println!("    {}: {}", key, value);
            }
        }

        if self.level >= LogLevel::Body {
            if let Some(body) = &request.body {
                println!("  Body: {}", body);
            }
        }

        // Execute request
        let response = chain.proceed(request).await;

        let duration = start.elapsed();

        // Log response
        match &response {
            Ok(resp) => {
                println!();
                println!("╭─────────────────────────────────────╮");
                println!("│ ✅ HTTP Response                    │");
                println!("╰─────────────────────────────────────╯");
                println!("  Status: {}", resp.status);
                println!("  Duration: {:?}", duration);

                if self.level >= LogLevel::Headers && !resp.headers.is_empty() {
                    println!("  Headers:");
                    for (key, value) in &resp.headers {
                        println!("    {}: {}", key, value);
                    }
                }

                if self.level >= LogLevel::Body {
                    let body_preview = if resp.body.len() > 200 {
                        format!("{}... ({} bytes)", &resp.body[..200], resp.body.len())
                    } else {
                        resp.body.clone()
                    };
                    println!("  Body: {}", body_preview);
                }
                println!();
            }
            Err(e) => {
                println!();
                println!("╭─────────────────────────────────────╮");
                println!("│ ❌ HTTP Error                       │");
                println!("╰─────────────────────────────────────╯");
                println!("  Error: {}", e);
                println!("  Duration: {:?}", duration);
                println!();
            }
        }

        response
    }
}
