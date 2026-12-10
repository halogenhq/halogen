use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{DeriveInput, LitStr, MetaNameValue, Token};

use crate::blocks::RenameAll;
use crate::options::unit_variants;

/// `#[derive(Catalog)]`: the enum's `#[catalog(en = .., vi = ..)]` gives each locale's messages, and
/// each variant's key is its `#[key("..")]`, or its name in snake case.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, "Catalog")?;
    let name = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "`Catalog` derives on an enum without generics, whose messages it keeps in a static",
        ));
    }
    let attribute = input
        .attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("catalog"))
        .ok_or_else(|| {
            syn::Error::new_spanned(
                name,
                "`Catalog` needs each locale's messages, as `#[catalog(en = include_str!(\"../lang/en.json\"))]`",
            )
        })?;
    let locales = attribute
        .parse_args_with(Punctuated::<MetaNameValue, Token![,]>::parse_terminated)?
        .into_iter()
        .map(|locale| {
            let tag = locale.path.require_ident()?.to_string().replace('_', "-");
            let json = locale.value;
            Ok(quote!((#tag, #json)))
        })
        .collect::<syn::Result<Vec<_>>>()?;
    let mut keys = Vec::new();
    let mut arms = Vec::new();
    for variant in &variants {
        let ident = &variant.ident;
        let key = match variant.attrs.iter().find(|attribute| attribute.path().is_ident("key")) {
            Some(attribute) => attribute.parse_args::<LitStr>()?,
            None => LitStr::new(&RenameAll::SnakeCase.apply(&ident.to_string()), ident.span()),
        };
        keys.push(quote!(Self::#ident));
        arms.push(quote!(Self::#ident => #key,));
    }
    Ok(quote! {
        impl ::halogen::i18n::Catalog for #name {
            const KEYS: &'static [Self] = &[#(#keys),*];
            const LOCALES: &'static [(&'static str, &'static str)] = &[#(#locales),*];

            fn key(self) -> &'static str {
                match self {
                    #(#arms)*
                }
            }

            fn messages() -> &'static ::halogen::i18n::Messages {
                static MESSAGES: ::std::sync::LazyLock<::halogen::i18n::Messages> = ::std::sync::LazyLock::new(|| {
                    ::halogen::i18n::Messages::new(<#name as ::halogen::i18n::Catalog>::LOCALES)
                });
                &MESSAGES
            }
        }

        impl ::std::fmt::Display for #name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(&::halogen::i18n::Catalog::message(*self))
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_is_a_key_and_each_locale_has_its_messages() {
        let expanded = expand(quote!(
            #[catalog(en = include_str!("en.json"), pt_BR = "{}")]
            enum Forge {
                Calendar,
                #[key("meetups.this_week")]
                MeetupsThisWeek,
            }
        ))
        .unwrap()
        .to_string();
        for part in [
            "Self :: Calendar => \"calendar\"",
            "Self :: MeetupsThisWeek => \"meetups.this_week\"",
            "(\"en\" , include_str ! (\"en.json\"))",
            "(\"pt-BR\" , \"{}\")",
        ] {
            assert!(expanded.contains(part), "{part} in {expanded}");
        }
    }

    #[test]
    fn a_catalog_names_its_messages() {
        let error = expand(quote!(
            enum Forge {
                Calendar,
            }
        ))
        .unwrap_err();
        assert!(
            error.to_string().starts_with("`Catalog` needs each locale's messages"),
            "{error}"
        );
    }
}
