//! serde's own reading of a type's `#[serde(..)]` attributes, through `serde_derive_internals`, so
//! that the keys a derive names are the ones serde reads: `rename`, `rename_all`, `flatten`, `skip`
//! and the defaults, as serde applies them.

use proc_macro2::{Ident, Span};
use serde_derive_internals::ast::Container;
use serde_derive_internals::{Ctxt, Derive};
use syn::DeriveInput;

/// `input` as serde's `Deserialize` derive reads it, or serde's errors in its attributes.
pub(crate) fn container(input: &DeriveInput) -> syn::Result<Container<'_>> {
    let ctxt = Ctxt::new();
    // serde names its private module in the paths it builds; the derives here read no such path.
    let private = Ident::new("__halogen", Span::call_site());
    let container = Container::from_ast(&ctxt, input, Derive::Deserialize, &private);
    ctxt.check()?;
    container.ok_or_else(|| syn::Error::new_spanned(&input.ident, "serde derives on a struct or an enum"))
}

/// `name` in snake case, as `two_columns` for `TwoColumns`: a block's typed key, and a catalog's
/// key that its variant doesn't declare.
pub(crate) fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for (index, character) in name.char_indices() {
        if index > 0 && character.is_uppercase() {
            snake.push('_');
        }
        snake.push(character.to_ascii_lowercase());
    }
    snake
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use serde_derive_internals::ast::Data;

    use super::*;

    fn keys(input: proc_macro2::TokenStream) -> Vec<String> {
        let input: DeriveInput = syn::parse2(input).unwrap();
        let container = container(&input).unwrap();
        let Data::Struct(_, fields) = &container.data else {
            panic!("a struct");
        };
        fields
            .iter()
            .map(|field| field.attrs.name().deserialize_name().value.clone())
            .collect()
    }

    #[test]
    fn a_field_is_named_as_serde_renames_it() {
        let names = keys(quote!(
            #[serde(rename_all = "camelCase")]
            struct Publish {
                published_at: Option<String>,
                #[serde(rename = "note_text")]
                note: String,
            }
        ));
        assert_eq!(names, ["publishedAt", "note_text"]);
    }

    #[test]
    fn a_misspelt_serde_attribute_is_serdes_error() {
        let input: DeriveInput = syn::parse2(quote!(
            #[serde(rename_all = "camel")]
            struct Publish {
                note: String,
            }
        ))
        .unwrap();
        assert!(container(&input).is_err());
    }

    #[test]
    fn snake_case_splits_at_each_capital() {
        assert_eq!(snake_case("TwoColumns"), "two_columns");
        assert_eq!(snake_case("StartsAt"), "starts_at");
    }
}
