use proc_macro2::Ident;
use syn::{FnArg, Pat, PatType};

/// Parameter information
pub struct ParamInfo {
    pub all_params: Vec<Ident>,
}

/// Parse function parameters and extract all parameter names
pub fn parse_param_attrs(
    inputs: &syn::punctuated::Punctuated<FnArg, syn::token::Comma>,
) -> syn::Result<ParamInfo> {
    let mut all_params = Vec::new();

    for input in inputs {
        match input {
            FnArg::Receiver(_) => continue, // Skip self
            FnArg::Typed(PatType { pat, .. }) => {
                // Extract parameter name
                if let Pat::Ident(pat_ident) = &**pat {
                    all_params.push(pat_ident.ident.clone());
                }
            }
        }
    }

    Ok(ParamInfo { all_params })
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
