//! The labels of a resource, a relation manager and a store-backed resource: the `Labels` of their
//! records' type, with the names that their arguments set, under their cluster's slug when they join
//! one.

use halogen_schema::names;
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Expr, Ident, LitStr, Path};

use super::Declaration;

/// The names that a macro's arguments may set on its `Labels`, each by the method that sets it: a label is a
/// string or a catalog's key.
pub(crate) struct Names<'a> {
    pub(crate) model_label: &'a Option<Expr>,
    pub(crate) plural_model_label: &'a Option<Expr>,
    pub(crate) navigation_label: &'a Option<Expr>,
    /// `None` for a relation manager, whose tab has no slug of its own.
    pub(crate) slug: Option<&'a Option<LitStr>>,
}

/// The labels of a resource's model, or of a relation manager's related model, whose tab has no slug
/// of its own. A resource's slug, declared or derived from its model's name, that isn't in kebab case
/// is a compile error. A resource with a `configuration` takes what the value `configuration`, in
/// scope where the labels are built, changes of them, before its cluster's slug.
pub(crate) fn resource_labels(declaration: &Declaration) -> syn::Result<TokenStream> {
    let Declaration {
        args,
        model_name,
        manager,
        ..
    } = *declaration;
    if manager.is_none() {
        check_slug(args.slug.as_ref(), Some(model_name))?;
    }
    let names = Names {
        model_label: &args.model_label,
        plural_model_label: &args.plural_model_label,
        navigation_label: &args.navigation_label,
        slug: manager.is_none().then_some(&args.slug),
    };
    let model_label = model_name.to_string();
    let base = quote!(::halogen::macro_support::Labels::new(#model_label));
    let base = if manager.is_some() {
        quote!(table.relation_labels(#base))
    } else {
        base
    };
    Ok(match &args.configuration {
        Some(_) => {
            let declared = labels(base, names, None);
            // The configuration's cluster, or else the resource's own, puts the slug under its path.
            let cluster = match &args.cluster {
                Some(cluster) => quote_spanned!(cluster.span()=>
                    ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>())
                ),
                None => quote!(::core::option::Option::None),
            };
            quote!(::halogen::macro_support::configured_labels(#declared, configuration, #cluster))
        }
        None => labels(base, names, args.cluster.as_ref()),
    })
}

/// Checks that a resource's slug is in kebab case, as the contract's naming rule makes every wire ID:
/// `slug`, the one it declares, or else the one that `model`'s name derives, when the macro knows it.
pub(crate) fn check_slug(slug: Option<&LitStr>, model: Option<&Ident>) -> syn::Result<()> {
    match (slug, model) {
        (Some(slug), _) if !names::is_kebab(&slug.value()) => Err(syn::Error::new_spanned(
            slug,
            "a resource's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by \
             dashes, such as `blog-posts`",
        )),
        (None, Some(model)) => {
            let name = model.to_string();
            let slug = names::plural(&names::kebab(&name));
            match names::is_kebab(&slug) {
                true => Ok(()),
                false => Err(syn::Error::new(
                    model.span(),
                    format!(
                        "`{name}` gives the slug `{slug}`, which isn't in kebab case: declare one with `slug = \"..\"`"
                    ),
                )),
            }
        }
        _ => Ok(()),
    }
}

/// `base`, an expression of `Labels`, with each of `names` that is set, under `cluster`'s slug when
/// there is one.
pub(crate) fn labels(base: TokenStream, names: Names, cluster: Option<&Path>) -> TokenStream {
    let labels = [
        ("model_label", names.model_label),
        ("plural_model_label", names.plural_model_label),
        ("navigation_label", names.navigation_label),
    ]
    .into_iter()
    .filter_map(|(method, value)| Some((method, value.as_ref()?.to_token_stream())));
    let slug = names
        .slug
        .and_then(Option::as_ref)
        .map(|slug| ("slug", slug.to_token_stream()));
    let overrides = labels.chain(slug).map(|(method, value)| {
        let method = format_ident!("{method}");
        quote!(.#method(#value))
    });
    in_cluster(quote!(#base #(#overrides)*), cluster)
}

/// `labels`, an expression of `Labels`, under `cluster`'s slug when there is one.
fn in_cluster(labels: TokenStream, cluster: Option<&Path>) -> TokenStream {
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

    #[test]
    fn a_key_needs_the_labels_that_would_follow_from_it() {
        let key: Option<Expr> = Some(syn::parse_quote!(Portal::Draft));
        let words: Option<Expr> = Some(syn::parse_quote!("bài viết"));
        let error = crate::args::check_labels(&key, &None, Some(&None)).expect_err("no plural");
        assert!(error.to_string().contains("give `plural_model_label` too"), "{error}");
        let error = crate::args::check_labels(&words, &key, Some(&None)).expect_err("no navigation label");
        assert!(error.to_string().contains("give `navigation_label` too"), "{error}");
        assert!(crate::args::check_labels(&key, &key, Some(&words)).is_ok());
        assert!(crate::args::check_labels(&key, &key, None).is_ok());
        assert!(crate::args::check_labels(&words, &None, Some(&None)).is_ok());
    }

    #[test]
    fn a_slug_outside_kebab_case_is_an_error() {
        let span = proc_macro2::Span::call_site();
        let error = |slug: Option<&str>, model: &str| {
            check_slug(
                slug.map(|slug| LitStr::new(slug, span)).as_ref(),
                Some(&Ident::new(model, span)),
            )
            .unwrap_err()
            .to_string()
        };
        assert!(error(Some("Blog_Posts"), "Post").starts_with("a resource's slug is one path segment in kebab case"));
        assert!(error(Some("settings/redirects"), "Post").starts_with("a resource's slug is one path segment"));
        assert_eq!(
            error(None, "Café"),
            "`Café` gives the slug `café`, which isn't in kebab case: declare one with `slug = \"..\"`"
        );
        let checked = |slug: Option<&str>, model: &str| {
            check_slug(
                slug.map(|slug| LitStr::new(slug, span)).as_ref(),
                Some(&Ident::new(model, span)),
            )
        };
        assert!(checked(Some("cafes"), "Café").is_ok());
        assert!(checked(None, "HttpLog").is_ok());
        assert!(checked(None, "HTTPLog").is_ok());
    }
}
