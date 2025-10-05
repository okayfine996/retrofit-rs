use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemTrait, LitStr};

mod method;
mod params;

use method::parse_method_attrs;
use params::parse_param_attrs;

/// `#[api(base_url)]` macro for defining API traits
///
/// # Example
///
/// ```ignore
/// use retrofit_rs::{api, get, post, Path, Query, Body, Header, Result};
///
/// #[api("https://api.github.com")]
/// trait GitHubApi {
///     // Implicit path parameters (matched by name)
///     #[get("/users/{username}")]
///     async fn get_user(&self, username: &str) -> Result<User>;
///
///     // Explicit path parameter using Path<T> wrapper
///     #[get("/users/{id}")]
///     async fn get_user_by_id(&self, id: Path<u64>) -> Result<User>;
///
///     // Query parameters using Query<T> wrapper
///     #[get("/search/users")]
///     async fn search_users(&self, q: Query<String>, per_page: Query<u32>) -> Result<SearchResult>;
///
///     // POST request with body using Body<T> wrapper
///     #[post("/users")]
///     async fn create_user(&self, user: Body<User>) -> Result<User>;
///
///     // Custom header using Header<T> wrapper
///     #[get("/user")]
///     async fn get_authenticated_user(&self, authorization: Header<String>) -> Result<User>;
/// }
/// ```
#[proc_macro_attribute]
pub fn api(args: TokenStream, input: TokenStream) -> TokenStream {
    let base_url_lit = parse_macro_input!(args as LitStr);
    let input = parse_macro_input!(input as ItemTrait);

    let base_url = base_url_lit.value();

    let trait_name = &input.ident;
    let trait_vis = &input.vis;

    // Generate implementation struct name
    let impl_name = syn::Ident::new(&format!("{}Client", trait_name), trait_name.span());

    // Process each method
    let mut method_impls = Vec::new();

    for item in &input.items {
        if let syn::TraitItem::Fn(method) = item {
            let method_name = &method.sig.ident;
            let method_inputs = &method.sig.inputs;
            let method_output = &method.sig.output;

            // Parse method attributes (e.g., #[get], #[post], etc.)
            let method_info = match parse_method_attrs(&method.attrs) {
                Ok(info) => info,
                Err(e) => return e.to_compile_error().into(),
            };

            if let Some((http_method, path)) = method_info {
                // Parse parameters
                let param_info = match parse_param_attrs(method_inputs) {
                    Ok(info) => info,
                    Err(e) => return e.to_compile_error().into(),
                };

                // Generate method implementation
                let impl_body = generate_method_impl(&http_method, &path, &param_info);

                method_impls.push(quote! {
                    async fn #method_name(#method_inputs) #method_output {
                        #impl_body
                    }
                });
            }
        }
    }

    // Generate final code
    let expanded = quote! {
        #[::async_trait::async_trait]
        #input

        #trait_vis struct #impl_name {
            client: ::retrofit_rs::Retrofit,
        }

        impl #impl_name {
            pub fn new() -> ::retrofit_rs::Result<Self> {
                let client = ::retrofit_rs::Retrofit::builder()
                    .base_url(#base_url)
                    .build()?;
                Ok(Self { client })
            }

            pub fn with_client(client: ::retrofit_rs::Retrofit) -> Self {
                Self { client }
            }
        }

        #[::async_trait::async_trait]
        impl #trait_name for #impl_name {
            #(#method_impls)*
        }
    };

    TokenStream::from(expanded)
}

fn generate_method_impl(
    http_method: &str,
    path: &str,
    param_info: &params::ParamInfo,
) -> proc_macro2::TokenStream {
    let method_builder = match http_method.to_lowercase().as_str() {
        "get" => quote! { self.client.get },
        "post" => quote! { self.client.post },
        "put" => quote! { self.client.put },
        "delete" => quote! { self.client.delete },
        "patch" => quote! { self.client.patch },
        _ => quote! { self.client.get },
    };

    // Extract all placeholders from the path
    let placeholders = params::extract_placeholders(path);

    // Generate path parameter replacement code
    let mut builder_calls = Vec::new();

    // Handle path parameters (explicit Path<T> wrapper)
    for param in param_info.path_params() {
        let param_name = &param.name;
        let param_name_str = param_name.to_string();
        builder_calls.push(quote! {
            .path_param(#param_name_str, #param_name.0.to_string())
        });
    }

    // Handle implicit path parameters (regular types, matched by name)
    for placeholder in &placeholders {
        // Check if there's a corresponding regular parameter
        if let Some(param) = param_info
            .regular_params()
            .find(|p| p.name == placeholder.as_str())
        {
            let param_name = &param.name;
            builder_calls.push(quote! {
                .path_param(#placeholder, #param_name.to_string())
            });
        }
    }

    // Handle query parameters (Query<T> wrapper)
    for param in param_info.query_params() {
        let param_name = &param.name;
        let param_name_str = param_name.to_string();
        builder_calls.push(quote! {
            .query(#param_name_str, #param_name.0.to_string())
        });
    }

    // Handle header parameters (Header<T> wrapper)
    for param in param_info.header_params() {
        let param_name = &param.name;
        let header_name_str = param_name.to_string();
        builder_calls.push(quote! {
            .header(#header_name_str, #param_name.0.to_string())
        });
    }

    // Handle request body (Body<T> wrapper)
    if let Some(body_param) = param_info.body_param() {
        let param_name = &body_param.name;
        builder_calls.push(quote! {
            .json_body(&#param_name.0)?
        });

        // Return Result if body is present
        return quote! {
            let request = #method_builder(#path)
                #(#builder_calls)*;
            self.client.execute(request).await
        };
    }

    // Case without body
    quote! {
        let request = #method_builder(#path)
            #(#builder_calls)*;
        self.client.execute(request).await
    }
}

/// HTTP method attribute macro: GET
#[proc_macro_attribute]
pub fn get(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP method attribute macro: POST
#[proc_macro_attribute]
pub fn post(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP method attribute macro: PUT
#[proc_macro_attribute]
pub fn put(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP method attribute macro: DELETE
#[proc_macro_attribute]
pub fn delete(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP method attribute macro: PATCH
#[proc_macro_attribute]
pub fn patch(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}
