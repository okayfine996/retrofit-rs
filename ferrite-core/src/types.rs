//! Type wrappers for parameter identification
//!
//! These types are used to identify parameter types in API definitions
//! without requiring attribute macros on function parameters.

use std::ops::Deref;

/// Path parameter wrapper
///
/// Use this to mark a parameter as a path parameter.
///
/// # Example
///
/// ```ignore
/// #[get("/users/{id}")]
/// async fn get_user(&self, id: Path<u64>) -> Result<User>;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Path<T>(pub T);

impl<T> Path<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Path<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<T> for Path<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

/// Query parameter wrapper
///
/// Use this to mark a parameter as a query parameter.
///
/// # Example
///
/// ```ignore
/// #[get("/search")]
/// async fn search(&self, q: Query<String>, page: Query<u32>) -> Result<SearchResult>;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Query<T>(pub T);

impl<T> Query<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Query<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<T> for Query<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

/// Request body wrapper
///
/// Use this to mark a parameter as the request body.
///
/// # Example
///
/// ```ignore
/// #[post("/users")]
/// async fn create_user(&self, user: Body<CreateUser>) -> Result<User>;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Body<T>(pub T);

impl<T> Body<T> {
    pub fn new(value: T) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> Deref for Body<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> From<T> for Body<T> {
    fn from(value: T) -> Self {
        Self(value)
    }
}

/// HTTP Header parameter wrapper
///
/// Use this to mark a parameter as an HTTP header.
/// The parameter name will be used as the header name unless specified.
///
/// # Example
///
/// ```ignore
/// #[get("/user")]
/// async fn get_current_user(&self, auth: Header<String>) -> Result<User>;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Header<T> {
    value: T,
    name: Option<String>,
}

impl<T> Header<T> {
    pub fn new(value: T) -> Self {
        Self { value, name: None }
    }

    pub fn with_name(value: T, name: impl Into<String>) -> Self {
        Self {
            value,
            name: Some(name.into()),
        }
    }

    pub fn into_inner(self) -> T {
        self.value
    }

    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

impl<T> Deref for Header<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> From<T> for Header<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_path_wrapper() {
        let path = Path::new(42u64);
        assert_eq!(*path, 42);
        assert_eq!(path.into_inner(), 42);
    }

    #[test]
    fn test_query_wrapper() {
        let query = Query::new("rust".to_string());
        assert_eq!(*query, "rust");
        assert_eq!(query.into_inner(), "rust");
    }

    #[test]
    fn test_body_wrapper() {
        let body = Body::new(vec![1, 2, 3]);
        assert_eq!(*body, vec![1, 2, 3]);
        assert_eq!(body.into_inner(), vec![1, 2, 3]);
    }

    #[test]
    fn test_header_wrapper() {
        let header = Header::new("Bearer token".to_string());
        assert_eq!(*header, "Bearer token");
        assert_eq!(header.name(), None);

        let header = Header::with_name("token123", "Authorization");
        assert_eq!(*header, "token123");
        assert_eq!(header.name(), Some("Authorization"));
    }
}
