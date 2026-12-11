use halogen_schema::names;
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{DeriveInput, Ident, LitStr};

/// `#[derive(halogen::Action)]`: the action's ID, its type's name in the contract's kebab case unless
/// `#[action(id = "..")]` declares it.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    let name = declared_id(&input, "action", "id")?;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::halogen::action::ActionName for #ident #type_generics #where_clause {
            const NAME: &'static str = #name;
        }
    })
}

/// The wire ID of the type that `input` derives a name for: the `#[attribute(key = "..")]` that it
/// declares, or else its name in kebab case, each refused at compile time when it isn't kebab case.
pub(crate) fn declared_id(input: &DeriveInput, attribute: &str, key: &str) -> syn::Result<LitStr> {
    let mut declared: Option<LitStr> = None;
    for attr in input.attrs.iter().filter(|attr| attr.path().is_ident(attribute)) {
        attr.parse_nested_meta(|meta| match meta.path.is_ident(key) {
            true if declared.is_none() => {
                declared = Some(meta.value()?.parse()?);
                Ok(())
            }
            true => Err(meta.error(format!("`{key}` is declared twice"))),
            false => Err(meta.error(format!("unknown argument; expected `{key} = \"..\"`"))),
        })?;
    }
    match declared {
        Some(id) if names::is_kebab(&id.value()) => Ok(id),
        Some(id) => Err(syn::Error::new_spanned(
            &id,
            "a wire ID is in kebab case, lowercase ASCII letters and digits joined by dashes, such as `publish-selected`",
        )),
        None => derived_id(&input.ident, attribute, key, &input.ident.to_string()),
    }
}

/// `name`'s ID in the contract's kebab case, or a compile error at `ident` that asks to declare one
/// with `#[attribute(key = "..")]` when the name has letters outside ASCII.
pub(crate) fn derived_id(ident: &Ident, attribute: &str, key: &str, name: &str) -> syn::Result<LitStr> {
    let id = names::kebab(name);
    match names::is_kebab(&id) {
        true => Ok(LitStr::new(&id, Span::call_site())),
        false => Err(syn::Error::new_spanned(
            ident,
            format!(
                "`{name}` gives the ID `{id}`, which isn't in kebab case: declare one with \
                 `#[{attribute}({key} = \"..\")]`"
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expanded(item: TokenStream) -> String {
        expand(item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }

    #[test]
    fn the_derive_names_the_action_by_its_type() {
        let tokens = expanded(quote!(
            pub struct PublishSelected;
        ));
        assert!(tokens.contains("ActionName for PublishSelected"), "{tokens}");
        assert!(tokens.contains("\"publish-selected\""), "{tokens}");
        assert!(
            expanded(quote!(
                pub struct HTTPPing;
            ))
            .contains("\"http-ping\"")
        );
    }

    #[test]
    fn an_action_declares_its_id() {
        let tokens = expanded(quote!(
            #[action(id = "ping-http")]
            pub struct HttpPing;
        ));
        assert!(tokens.contains("\"ping-http\""), "{tokens}");
        let error = expanded(quote!(
            #[action(id = "Ping")]
            pub struct HttpPing;
        ));
        assert!(error.contains("a wire ID is in kebab case"), "{error}");
        let error = expanded(quote!(
            #[action(name = "ping")]
            pub struct HttpPing;
        ));
        assert!(error.contains(r#"expected `id = ".."`"#), "{error}");
        let error = expanded(quote!(
            pub struct Café;
        ));
        assert!(error.contains(r#"declare one with `#[action(id = "..")]`"#), "{error}");
    }
}
