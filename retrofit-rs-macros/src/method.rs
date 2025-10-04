use syn::Attribute;

/// Parse method attributes to extract HTTP method and path
pub fn parse_method_attrs(attrs: &[Attribute]) -> syn::Result<Option<(String, String)>> {
    for attr in attrs {
        if let Some(method_name) = attr.path().get_ident() {
            let method = method_name.to_string();
            let method_upper = method.to_uppercase();

            // Check if it's a supported HTTP method
            if matches!(
                method_upper.as_str(),
                "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD"
            ) {
                // Parse attribute arguments
                let path = attr.parse_args::<syn::LitStr>()?.value();
                return Ok(Some((method_upper, path)));
            }
        }
    }
    Ok(None)
}
