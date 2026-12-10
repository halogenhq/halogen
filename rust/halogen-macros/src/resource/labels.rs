//! The labels of a resource, a relation manager and a store-backed resource: the `Labels` of their
//! records' type, with the names that their arguments set, under their cluster's slug when they join
//! one.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{LitStr, Path};

use super::Declaration;

/// The names that a macro's arguments may set on its `Labels`, each by the method that sets it.
pub(crate) struct Names<'a> {
    pub(crate) model_label: &'a Option<LitStr>,
    pub(crate) plural_model_label: &'a Option<LitStr>,
    pub(crate) navigation_label: &'a Option<LitStr>,
    /// `None` for a relation manager, whose tab has no slug of its own.
    pub(crate) slug: Option<&'a Option<LitStr>>,
}

/// The labels of a resource's model, or of a relation manager's related model, whose tab has no slug
/// of its own.
pub(super) fn resource_labels(declaration: &Declaration) -> TokenStream {
    let Declaration {
        args,
        model_name,
        manager,
        ..
    } = *declaration;
    let names = Names {
        model_label: &args.model_label,
        plural_model_label: &args.plural_model_label,
        navigation_label: &args.navigation_label,
        slug: manager.is_none().then_some(&args.slug),
    };
    let model_label = model_name.to_string();
    labels(
        quote!(::halogen::macro_support::Labels::new(#model_label)),
        names,
        args.cluster.as_ref(),
    )
}

/// `base`, an expression of `Labels`, with each of `names` that is set, under `cluster`'s slug when
/// there is one.
pub(crate) fn labels(base: TokenStream, names: Names, cluster: Option<&Path>) -> TokenStream {
    let none = None;
    let overrides = [
        ("model_label", names.model_label),
        ("plural_model_label", names.plural_model_label),
        ("navigation_label", names.navigation_label),
        ("slug", names.slug.unwrap_or(&none)),
    ]
    .into_iter()
    .filter_map(|(method, value)| {
        let method = format_ident!("{method}");
        value.as_ref().map(|value| quote!(.#method(#value)))
    });
    let labels = quote!(#base #(#overrides)*);
    match cluster {
        // A member of a cluster lives under the cluster's path, which its slug is the whole of.
        Some(cluster) => quote_spanned!(cluster.span()=> {
            let labels = #labels;
            let slug = ::std::format!("{}/{}", <#cluster as ::halogen::Cluster>::SLUG, labels.slug);
            labels.slug(&slug)
        }),
        None => labels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names<'a>(label: &'a Option<LitStr>, slug: Option<&'a Option<LitStr>>) -> Names<'a> {
        Names {
            model_label: label,
            plural_model_label: &None,
            navigation_label: &None,
            slug,
        }
    }

    #[test]
    fn the_arguments_set_their_names_on_the_models_labels() {
        let label = Some(LitStr::new("Story", proc_macro2::Span::call_site()));
        let slug = Some(LitStr::new("stories", proc_macro2::Span::call_site()));
        let base = quote!(::halogen::macro_support::Labels::new("Post"));
        assert_eq!(
            labels(base.clone(), names(&label, Some(&slug)), None).to_string(),
            quote!(
                ::halogen::macro_support::Labels::new("Post")
                    .model_label("Story")
                    .slug("stories")
            )
            .to_string()
        );
        assert_eq!(
            labels(base.clone(), names(&None, None), None).to_string(),
            base.to_string()
        );
    }

    #[test]
    fn a_member_of_a_cluster_lives_under_its_slug() {
        let cluster: Path = syn::parse_quote!(Settings);
        let code = labels(quote!(labels()), names(&None, None), Some(&cluster)).to_string();
        assert!(code.contains("< Settings as :: halogen :: Cluster > :: SLUG"), "{code}");
        assert!(code.contains("labels . slug (& slug)"), "{code}");
    }

    #[test]
    fn a_resources_labels_are_its_models() {
        let args = quote!(model = Post, policy = PostPolicy, slug = "stories");
        crate::resource::declared(args, quote!(impl PostResource {}), |declaration| {
            let code = resource_labels(declaration).to_string();
            assert_eq!(
                code,
                ":: halogen :: macro_support :: Labels :: new (\"Post\") . slug (\"stories\")"
            );
        });
    }
}
