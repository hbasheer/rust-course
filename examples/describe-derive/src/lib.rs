use proc_macro::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, parse_macro_input};

#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput); // parse the item into a syntax tree
    let name = &ast.ident;

    let fields: Vec<String> = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(named) => named.named.iter().filter_map(|f| f.ident.as_ref().map(|i| i.to_string())).collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };

    let expanded = quote! {
        // the generated code: an impl block for the type
        impl #name {
            pub fn describe() -> String {
                format!("{} has fields: {}", stringify!(#name), [#(#fields),*].join(", "))
            }
        }
    };
    expanded.into()
}
