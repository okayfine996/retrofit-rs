use crate::async_client::interceptor::{Chain, Interceptor, Response};
use crate::core::Result;
use async_trait::async_trait;
use base64::{engine::general_purpose, Engine as _};

/// Authentication interceptor for automatically adding auth headers
pub struct AuthInterceptor {
    pub(crate) auth_type: AuthType,
}

#[derive(Debug, Clone)]
pub enum AuthType {
    /// Bearer token authentication
    Bearer(String),
    /// Basic authentication (username and password)
    Basic { username: String, password: String },
    /// API key authentication
    ApiKey { header: String, value: String },
    /// Custom authentication
    Custom { header: String, value: String },
}

impl AuthInterceptor {
    pub fn bearer(token: impl Into<String>) -> Self {
        Self {
            auth_type: AuthType::Bearer(token.into()),
        }
    }

    pub fn basic(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            auth_type: AuthType::Basic {
                username: username.into(),
                password: password.into(),
            },
        }
    }

    pub fn api_key(header: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            auth_type: AuthType::ApiKey {
                header: header.into(),
                value: value.into(),
            },
        }
    }

    pub fn custom(header: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            auth_type: AuthType::Custom {
                header: header.into(),
                value: value.into(),
            },
        }
    }
}

#[async_trait]
impl Interceptor for AuthInterceptor {
    async fn intercept(&self, chain: &mut Chain) -> Result<Response> {
        let mut request = chain.request().clone();

        // Add authentication header
        let (header_name, header_value) = match &self.auth_type {
            AuthType::Bearer(token) => ("Authorization".to_string(), format!("Bearer {}", token)),
            AuthType::Basic { username, password } => {
                let credentials =
                    general_purpose::STANDARD.encode(format!("{}:{}", username, password));
                (
                    "Authorization".to_string(),
                    format!("Basic {}", credentials),
                )
            }
            AuthType::ApiKey { header, value } => (header.clone(), value.clone()),
            AuthType::Custom { header, value } => (header.clone(), value.clone()),
        };

        // Check if header already exists, add if not
        if !request
            .headers
            .iter()
            .any(|(k, _)| k.eq_ignore_ascii_case(&header_name))
        {
            request.headers.push((header_name, header_value));
        }

        chain.proceed(request).await
    }
}
