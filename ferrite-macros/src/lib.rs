use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemTrait, LitStr};

mod method;
mod params;

use method::parse_method_attrs;
use params::parse_param_attrs;

/// `#[api(base_url)]` 宏，用于定义 API trait
///
/// # 示例
///
/// ```ignore
/// #[retrofit::api("https://api.github.com")]
/// trait GitHubApi {
///     #[get("/users/{username}")]
///     async fn get_user(&self, #[path] username: &str) -> Result<User>;
/// }
/// ```
#[proc_macro_attribute]
pub fn api(args: TokenStream, input: TokenStream) -> TokenStream {
    let base_url_lit = parse_macro_input!(args as LitStr);
    let input = parse_macro_input!(input as ItemTrait);

    let base_url = base_url_lit.value();

    let trait_name = &input.ident;
    let trait_vis = &input.vis;

    // 生成实现结构体名称
    let impl_name = syn::Ident::new(&format!("{}Client", trait_name), trait_name.span());

    // 处理每个方法
    let mut method_impls = Vec::new();

    for item in &input.items {
        if let syn::TraitItem::Fn(method) = item {
            let method_name = &method.sig.ident;
            let method_inputs = &method.sig.inputs;
            let method_output = &method.sig.output;

            // 解析方法属性（如 #[get], #[post] 等）
            let method_info = match parse_method_attrs(&method.attrs) {
                Ok(info) => info,
                Err(e) => return e.to_compile_error().into(),
            };

            if let Some((http_method, path)) = method_info {
                // 解析参数
                let param_info = match parse_param_attrs(method_inputs) {
                    Ok(info) => info,
                    Err(e) => return e.to_compile_error().into(),
                };

                // 生成方法实现
                let impl_body = generate_method_impl(&http_method, &path, &param_info);

                method_impls.push(quote! {
                    async fn #method_name(#method_inputs) #method_output {
                        #impl_body
                    }
                });
            }
        }
    }

    // 生成最终代码
    let expanded = quote! {
        #[::async_trait::async_trait]
        #input

        #trait_vis struct #impl_name {
            client: ::ferrite::Ferrite,
        }

        impl #impl_name {
            pub fn new() -> ::ferrite::Result<Self> {
                let client = ::ferrite::Ferrite::builder()
                    .base_url(#base_url)
                    .build()?;
                Ok(Self { client })
            }

            pub fn with_client(client: ::ferrite::Ferrite) -> Self {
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

    // 提取路径中的所有占位符
    let placeholders = params::extract_placeholders(path);

    // 生成路径参数替换代码
    let mut builder_calls = Vec::new();
    for placeholder in &placeholders {
        // 查找匹配的参数
        if let Some(param) = param_info
            .all_params
            .iter()
            .find(|p| p.to_string() == *placeholder)
        {
            builder_calls.push(quote! {
                .path_param(#placeholder, #param.to_string())
            });
        }
    }

    quote! {
        let request = #method_builder(#path)
            #(#builder_calls)*;
        self.client.execute(request).await
    }
}

/// HTTP 方法属性宏：GET
#[proc_macro_attribute]
pub fn get(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP 方法属性宏：POST
#[proc_macro_attribute]
pub fn post(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP 方法属性宏：PUT
#[proc_macro_attribute]
pub fn put(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP 方法属性宏：DELETE
#[proc_macro_attribute]
pub fn delete(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// HTTP 方法属性宏：PATCH
#[proc_macro_attribute]
pub fn patch(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// 参数属性宏：路径参数
#[proc_macro_attribute]
pub fn path(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// 参数属性宏：查询参数
#[proc_macro_attribute]
pub fn query(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// 参数属性宏：请求体
#[proc_macro_attribute]
pub fn body(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}

/// 参数属性宏：Header
#[proc_macro_attribute]
pub fn header(_args: TokenStream, input: TokenStream) -> TokenStream {
    input
}
