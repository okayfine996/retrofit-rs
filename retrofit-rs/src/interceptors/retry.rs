use crate::error::{Result, RetrofitError};
use crate::interceptor::{Chain, Interceptor, Response};
use async_trait::async_trait;
use std::time::Duration;

#[cfg(feature = "retry")]
use tokio::time::sleep;

/// Retry interceptor for automatically retrying failed requests
pub struct RetryInterceptor {
    pub(crate) max_retries: u32,
    pub(crate) retry_delay: Duration,
    pub(crate) retry_on_timeout: bool,
    pub(crate) retry_on_5xx: bool,
}

impl RetryInterceptor {
    pub fn new(max_retries: u32) -> Self {
        Self {
            max_retries,
            retry_delay: Duration::from_millis(1000),
            retry_on_timeout: true,
            retry_on_5xx: true,
        }
    }

    pub fn with_delay(mut self, delay: Duration) -> Self {
        self.retry_delay = delay;
        self
    }

    pub fn retry_on_timeout(mut self, enabled: bool) -> Self {
        self.retry_on_timeout = enabled;
        self
    }

    pub fn retry_on_5xx(mut self, enabled: bool) -> Self {
        self.retry_on_5xx = enabled;
        self
    }

    fn should_retry(&self, error: &RetrofitError) -> bool {
        // Use the new is_retryable() method from RetrofitError
        if error.is_retryable() {
            match error {
                RetrofitError::TimeoutError { .. } | RetrofitError::ConnectionError { .. } => {
                    self.retry_on_timeout
                }
                RetrofitError::HttpError { status, .. } => {
                    self.retry_on_5xx && (*status >= 500 && *status < 600 || *status == 429)
                }
                _ => false,
            }
        } else {
            false
        }
    }
}

#[async_trait]
impl Interceptor for RetryInterceptor {
    async fn intercept(&self, chain: &mut Chain) -> Result<Response> {
        let request = chain.request().clone();
        let mut attempts = 0;

        loop {
            let result = chain.proceed(request.clone()).await;

            match result {
                Ok(response) => return Ok(response),
                Err(e) => {
                    attempts += 1;

                    if attempts > self.max_retries || !self.should_retry(&e) {
                        return Err(e);
                    }

                    println!(
                        "⚠️  Request failed, retrying in {} seconds... (attempt {}/{})",
                        self.retry_delay.as_secs(),
                        attempts,
                        self.max_retries
                    );

                    sleep(self.retry_delay).await;
                }
            }
        }
    }
}
