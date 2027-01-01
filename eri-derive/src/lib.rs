use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Eri, attributes(eri))]
pub fn derive_eri(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_eri(&input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}

#[proc_macro_derive(AsValue, attributes(as_value))]
pub fn derive_as_value(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_as_value(&input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()}

fn expand_as_value(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    match &input.data {
        syn::Data::Struct(data) => expand_struct(&input.ident, data),
        syn::Data::Enum(_) => expand_enum(input),
        syn::Data::Union(_) => Err(syn::Error::new_spanned(
            &input.ident,
            "AsValue doesn't support unions",
        )),
    }
}

fn expand_eri(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let syn::Data::Struct(syn::DataStruct {
        fields: syn::Fields::Named(fields),
        ..
    }) = &input.data
    else {
        return Err(syn::Error::new_spanned(
            name,
            "Eri needs a struct with named fields",
        ));
    };

    let (schema, version) = read_schema(input)?;

    let idents: Vec<_> = fields
        .named
        .iter()
        .map(|f| f.ident.as_ref().unwrap())
        .filter(|i| *i != "body")
        .collect();
    let keys: Vec<_> = idents.iter().map(|i| i.to_string()).collect();

    let body = fields
        .named
        .iter()
        .map(|f| f.ident.as_ref().unwrap())
        .find(|i| *i == "body");
    let write_body = match &body {
        Some(ident) => quote! { value.#ident },
        None => quote! { ::core::option::Option::None },
    };
    let read_body = match &body {
        Some(ident) => quote! { #ident: value.body, },
        None => quote! {},
    };

    Ok(quote! {
        impl From<#name> for ::constellation_eridanus::Eri {
            fn from(value: #name) -> Self {
                let mut content = ::std::collections::HashMap::new();
                #(
                    ::constellation_eridanus::put(&mut content, #keys, value.#idents);
                )*

                ::constellation_eridanus::Eri {
                    schema: #schema.to_string(),
                    version: #version.to_string(),
                    content,
                    body: #write_body,
                }
            }
        }

        impl TryFrom<::constellation_eridanus::Eri> for #name {
            type Error = ::constellation_eridanus::anyhow::Error;

            fn try_from(value: ::constellation_eridanus::Eri) -> Result<Self, Self::Error> {
                if value.schema != #schema {
                    return Err(::constellation_eridanus::anyhow::anyhow!(
                        "Expected schema {}, got {}",
                        #schema,
                        value.schema
                    ));
                }

                Ok(#name {
                    #(
                        #idents: ::constellation_eridanus::get(&value.content, #keys)?,
                    )*
                    #read_body
                })
            }
        }

        impl #name {
            pub const SCHEMA: &'static str = #schema;
            pub const VERSION: &'static str = #version;
        }
    })
}

fn expand_enum(input: &DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;

    let syn::Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(name, "AsValue needs an enum"));
    };

    let mut write_arms = Vec::new();
    let mut read_arms = Vec::new();

    for v in &data.variants {
        let variant = &v.ident;
        let tag = variant.to_string().to_lowercase();

        if let syn::Fields::Unnamed(_) = &v.fields {
            return Err(syn::Error::new_spanned(
                variant,
                "AsValue variants need named fields",
            ));
        }

        let idents: Vec<_> = v.fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();
        let keys: Vec<_> = idents.iter().map(|i| i.to_string()).collect();

        write_arms.push(quote! {
            #name::#variant { #(#idents),* } => {
                ::constellation_eridanus::put(&mut __map, "enum", #tag.to_string());
                #(
                    ::constellation_eridanus::put(&mut __map, #keys, #idents);
                )*
            }
        });

        read_arms.push(quote! {
            #tag => Ok(#name::#variant {
                #(
                    #idents: ::constellation_eridanus::get(map, #keys)?,
                )*
            }),
        });
    }

    Ok(quote! {
        impl ::constellation_eridanus::AsValue for #name {
            fn into_value(self) -> Option<::constellation_eridanus::Value> {
                let mut __map = ::std::collections::HashMap::new();
                match self {
                    #(#write_arms)*
                }
                Some(::constellation_eridanus::Value::Object(__map))
            }

            fn from_value(
                v: &::constellation_eridanus::Value,
            ) -> Result<Self, ::constellation_eridanus::anyhow::Error> {
                let map = v.as_object().ok_or_else(|| {
                    ::constellation_eridanus::anyhow::anyhow!("Expected an object")
                })?;
                let tag: String = ::constellation_eridanus::get(map, "enum")?;
                match tag.as_str() {
                    #(#read_arms)*
                    other => Err(::constellation_eridanus::anyhow::anyhow!(
                        "Unknown {} type: {}",
                        stringify!(#name),
                        other
                    )),
                }
            }
        }
    })
}

fn expand_struct(
    name: &syn::Ident,
    data: &syn::DataStruct,
) -> syn::Result<proc_macro2::TokenStream> {
    let syn::Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(name, "AsValue needs named fields"));
    };

    let idents: Vec<_> = fields.named.iter().map(|f| f.ident.as_ref().unwrap()).collect();
    let keys: Vec<_> = idents.iter().map(|i| i.to_string()).collect();

    Ok(quote! {
        impl ::constellation_eridanus::AsValue for #name {
            fn into_value(self) -> Option<::constellation_eridanus::Value> {
                let mut map = ::std::collections::HashMap::new();
                #(
                    ::constellation_eridanus::put(&mut map, #keys,  self.#idents);
                )*
                Some(::constellation_eridanus::Value::Object(map))
            }

            fn from_value(
                v: &::constellation_eridanus::Value,
            ) -> Result<Self, ::constellation_eridanus::anyhow::Error> {
                let map = v.as_object().ok_or_else(|| {
                    ::constellation_eridanus::anyhow::anyhow!("Expected an object")
                })?;
                Ok(#name {
                    #(
                        #idents: ::constellation_eridanus::get(map, #keys)?,
                    )*
                })
            }
        }
    })
}

fn read_schema(input: &DeriveInput) -> syn::Result<(String, String)> {
    let mut schema = None;
    let mut version = None;

    for attr in input.attrs.iter().filter(|a| a.path().is_ident("eri")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("schema") {
                schema = Some(meta.value()?.parse::<syn::LitStr>()?.value());
                return Ok(());
            }
            if meta.path.is_ident("version") {
                version = Some(meta.value()?.parse::<syn::LitStr>()?.value());
                return Ok(());
            }
            Err(meta.error("unknown eri attribute"))
        })?;
    }

    let schema = schema.ok_or_else(|| {
        syn::Error::new_spanned(&input.ident, "missing #[eri(schema = \"...\")]")
    })?;
    let version = version.ok_or_else(|| {
        syn::Error::new_spanned(&input.ident, "missing #[eri(version = \"...\")]")
    })?;

    Ok((schema, version))
}
