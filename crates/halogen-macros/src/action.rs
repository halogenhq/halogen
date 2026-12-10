use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

/// `#[derive(halogen::Action)]`: the action's wire name, its type's name in kebab case.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    let name = kebab(&ident.to_string());
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::halogen::action::ActionName for #ident #type_generics #where_clause {
            const NAME: &'static str = #name;
        }
    })
}

/// A type's name in kebab case, as Laravel's `Str::kebab` writes it: a dash before each capital
/// but the first, so `PublishSelected` is `publish-selected`.
pub(crate) fn kebab(name: &str) -> String {
    let name = name.strip_prefix("r#").unwrap_or(name);
    let mut kebab = String::with_capacity(name.len() + 4);
    for (index, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() && index > 0 {
            kebab.push('-');
        }
        kebab.push(c.to_ascii_lowercase());
    }
    kebab
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_kebab_case() {
        assert_eq!(kebab("Publish"), "publish");
        assert_eq!(kebab("PublishSelected"), "publish-selected");
        assert_eq!(kebab("ChangeAuthor2"), "change-author2");
        assert_eq!(kebab("archive"), "archive");
    }

    #[test]
    fn the_derive_implements_the_name() {
        let tokens = expand(quote!(
            pub struct PublishSelected;
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("ActionName for PublishSelected"), "{tokens}");
        assert!(tokens.contains("\"publish-selected\""), "{tokens}");
    }
}
