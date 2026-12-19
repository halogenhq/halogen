use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{ExprPath, Ident, Path};

const USAGE: &str = "name the ability by its owner and its method, as `ability!(PostPolicy::view_fee)`";

pub(crate) fn expand(input: TokenStream) -> syn::Result<TokenStream> {
    let function: ExprPath = syn::parse2(input)?;
    if let Some(qself) = &function.qself {
        return Err(syn::Error::new(qself.lt_token.span(), USAGE));
    }
    let (owner, method) = owner_and_method(&function.path).ok_or_else(|| syn::Error::new(function.span(), USAGE))?;
    Ok(quote! {
        ::halogen::NamedAbility::new(#function, ::core::stringify!(#owner), ::core::stringify!(#method))
    })
}

/// The identifiers of the last two segments of `path`, the owner and the method, without their generic arguments.
pub(crate) fn owner_and_method(path: &Path) -> Option<(&Ident, &Ident)> {
    let mut segments = path.segments.iter().rev();
    let method = &segments.next()?.ident;
    let owner = &segments.next()?.ident;
    Some((owner, method))
}

#[cfg(test)]
mod tests {
    use halogen_schema::names;
    use serde_json::Value;

    use super::*;

    #[test]
    fn an_ability_is_named_by_its_path_as_the_conformance_vectors_say() {
        let vectors: Value = serde_json::from_str(include_str!("../../../conformance/vectors/ability-names.json"))
            .expect("the ability names' vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the ability names' cases");
        assert!(!cases.is_empty());
        for case in cases {
            let expected = case["name"].as_str();
            let go = (
                case["go"]["owner"].as_str().unwrap(),
                case["go"]["method"].as_str().unwrap(),
            );
            assert_eq!(names::ability(go.0, go.1).ok().as_deref(), expected, "{go:?}");
            let Some(tokens) = case["rust"].as_str() else {
                continue;
            };
            let function: ExprPath = syn::parse_str(tokens).expect("a case's path");
            let named = match owner_and_method(&function.path) {
                Some((owner, method)) => names::ability(&owner.to_string(), &method.to_string()).ok(),
                None => None,
            };
            assert_eq!(named.as_deref(), expected, "{tokens}");
        }
    }

    #[test]
    fn a_function_of_one_segment_names_no_ability() {
        let error = expand(quote!(view_fee)).unwrap_err().to_string();
        assert!(error.starts_with("name the ability by its owner"), "{error}");

        let tokens = expand(quote!(HealthPolicy::view::<U>)).unwrap().to_string();
        assert!(
            tokens.contains(
                ":: halogen :: NamedAbility :: new (HealthPolicy :: view :: < U > , :: core :: stringify ! (HealthPolicy) , :: \
                 core :: stringify ! (view))"
            ),
            "{tokens}"
        );
    }
}
