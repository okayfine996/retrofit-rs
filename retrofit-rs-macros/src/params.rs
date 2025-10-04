use proc_macro2::Ident;
use syn::{FnArg, GenericArgument, Pat, PatType, PathArguments, Type};

/// Parameter type classification
#[derive(Debug, Clone, PartialEq)]
pub enum ParamKind {
    Path,
    Query,
    Body,
    Header,
    Regular, // Regular parameter (will be matched by name to path placeholders)
}

/// Parameter information
#[derive(Debug, Clone)]
pub struct ParamData {
    pub name: Ident,
    pub kind: ParamKind,
}

pub struct ParamInfo {
    pub params: Vec<ParamData>,
}

impl ParamInfo {
    pub fn path_params(&self) -> impl Iterator<Item = &ParamData> {
        self.params.iter().filter(|p| p.kind == ParamKind::Path)
    }

    pub fn query_params(&self) -> impl Iterator<Item = &ParamData> {
        self.params.iter().filter(|p| p.kind == ParamKind::Query)
    }

    pub fn body_param(&self) -> Option<&ParamData> {
        self.params.iter().find(|p| p.kind == ParamKind::Body)
    }

    pub fn header_params(&self) -> impl Iterator<Item = &ParamData> {
        self.params.iter().filter(|p| p.kind == ParamKind::Header)
    }

    pub fn regular_params(&self) -> impl Iterator<Item = &ParamData> {
        self.params.iter().filter(|p| p.kind == ParamKind::Regular)
    }

    #[allow(dead_code)]
    pub fn all_params(&self) -> &[ParamData] {
        &self.params
    }
}

/// Parse function parameters and classify them by type wrapper
pub fn parse_param_attrs(
    inputs: &syn::punctuated::Punctuated<FnArg, syn::token::Comma>,
) -> syn::Result<ParamInfo> {
    let mut params = Vec::new();

    for input in inputs {
        match input {
            FnArg::Receiver(_) => continue, // Skip self
            FnArg::Typed(PatType { pat, ty, .. }) => {
                // Extract parameter name
                if let Pat::Ident(pat_ident) = &**pat {
                    let param_name = pat_ident.ident.clone();
                    let param_kind = classify_param_type(ty);

                    // Validate: only one Body parameter allowed
                    if param_kind == ParamKind::Body
                        && params.iter().any(|p: &ParamData| p.kind == ParamKind::Body)
                    {
                        return Err(syn::Error::new_spanned(
                            pat_ident,
                            "Only one Body<T> parameter is allowed per method",
                        ));
                    }

                    params.push(ParamData {
                        name: param_name,
                        kind: param_kind,
                    });
                }
            }
        }
    }

    Ok(ParamInfo { params })
}

/// Classify parameter type based on its wrapper
fn classify_param_type(ty: &Type) -> ParamKind {
    if let Type::Path(type_path) = ty {
        if let Some(segment) = type_path.path.segments.last() {
            let type_name = segment.ident.to_string();

            match type_name.as_str() {
                "Path" => return ParamKind::Path,
                "Query" => return ParamKind::Query,
                "Body" => return ParamKind::Body,
                "Header" => return ParamKind::Header,
                _ => {}
            }
        }
    }

    ParamKind::Regular
}

/// Extract the inner type from a wrapper type (e.g., Path<u64> -> u64)
#[allow(dead_code)]
pub fn extract_inner_type(ty: &Type) -> Option<&Type> {
    if let Type::Path(type_path) = ty {
        if let Some(segment) = type_path.path.segments.last() {
            if let PathArguments::AngleBracketed(args) = &segment.arguments {
                if let Some(GenericArgument::Type(inner_ty)) = args.args.first() {
                    return Some(inner_ty);
                }
            }
        }
    }
    None
}

/// Extract all placeholders from a path string
/// Example: "/users/{id}/posts?page={page}" -> ["id", "page"]
pub fn extract_placeholders(path: &str) -> Vec<String> {
    let mut placeholders = Vec::new();
    let mut in_placeholder = false;
    let mut current = String::new();

    for ch in path.chars() {
        match ch {
            '{' => {
                in_placeholder = true;
                current.clear();
            }
            '}' if in_placeholder => {
                in_placeholder = false;
                if !current.is_empty() {
                    placeholders.push(current.clone());
                }
            }
            _ if in_placeholder => {
                current.push(ch);
            }
            _ => {}
        }
    }

    placeholders
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn test_classify_param_type() {
        let path_ty: Type = parse_quote!(Path<u64>);
        assert_eq!(classify_param_type(&path_ty), ParamKind::Path);

        let query_ty: Type = parse_quote!(Query<String>);
        assert_eq!(classify_param_type(&query_ty), ParamKind::Query);

        let body_ty: Type = parse_quote!(Body<User>);
        assert_eq!(classify_param_type(&body_ty), ParamKind::Body);

        let header_ty: Type = parse_quote!(Header<String>);
        assert_eq!(classify_param_type(&header_ty), ParamKind::Header);

        let regular_ty: Type = parse_quote!(u64);
        assert_eq!(classify_param_type(&regular_ty), ParamKind::Regular);
    }

    #[test]
    fn test_extract_placeholders() {
        let path = "/users/{id}/posts/{post_id}";
        let placeholders = extract_placeholders(path);
        assert_eq!(placeholders, vec!["id", "post_id"]);

        let path = "/search?q={query}";
        let placeholders = extract_placeholders(path);
        assert_eq!(placeholders, vec!["query"]);
    }
}
