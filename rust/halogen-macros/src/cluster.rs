//! `#[derive(halogen::Cluster)]` on a unit struct, with its `#[cluster(..)]`: implements
//! `halogen::Cluster` with the slug and title derived from the type's name unless given.

use darling::FromDeriveInput;
use darling::util::PreservedStrExpr;
use halogen_schema::names;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Expr, Fields, LitInt, LitStr};

use crate::action::derived_id;
use crate::args::Navigation;

const USAGE: &str = "`#[derive(halogen::Cluster)]` goes on a unit struct, as in \
                     `#[derive(halogen::Cluster)] pub struct WebsiteCluster;`";

/// The arguments of `#[cluster(..)]`, as darling reads them.
#[derive(FromDeriveInput)]
#[darling(attributes(cluster))]
struct ClusterArgs {
    slug: Option<LitStr>,
    title: Option<PreservedStrExpr>,
    navigation_label: Option<PreservedStrExpr>,
    breadcrumb: Option<PreservedStrExpr>,
    #[darling(flatten)]
    navigation: Navigation<()>,
}

/// The arguments of `#[cluster(..)]`.
struct Args {
    slug: Option<LitStr>,
    /// Words or a catalog's key, as `navigation_label` and `breadcrumb`.
    title: Option<Expr>,
    navigation_label: Option<Expr>,
    breadcrumb: Option<Expr>,
    /// An `Icon`, such as `Icon::Globe`.
    navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Administration`.
    navigation_group: Option<Expr>,
    navigation_sort: Option<LitInt>,
}

impl Args {
    /// The arguments of `input`'s `#[cluster(..)]`: a cluster's item takes an icon, a group and a sort,
    /// but no parent, active icon or switch, which would be new behaviour of the navigation.
    fn parse(input: &DeriveInput) -> syn::Result<Self> {
        let ClusterArgs {
            slug,
            title,
            navigation_label,
            breadcrumb,
            navigation,
        } = ClusterArgs::from_derive_input(input)?;
        let (navigation, ()) = navigation.split()?;
        let refused = [
            ("navigation_parent_item", navigation.parent_item.is_some()),
            ("navigation_active_icon", navigation.active_icon.is_some()),
            ("navigation", navigation.shown.is_some()),
        ];
        if let Some((name, _)) = refused.into_iter().find(|(_, set)| *set) {
            return Err(syn::Error::new_spanned(
                &input.ident,
                format!("a cluster's item takes an icon, a group and a sort, but no `{name}`"),
            ));
        }
        if let Some(slug) = slug.as_ref().filter(|slug| !names::is_kebab(&slug.value())) {
            return Err(syn::Error::new_spanned(
                slug,
                "a cluster's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by \
                 dashes, such as `website`",
            ));
        }
        Ok(Self {
            slug,
            title: crate::args::expr(title),
            navigation_label: crate::args::expr(navigation_label),
            breadcrumb: crate::args::expr(breadcrumb),
            navigation_icon: navigation.icon,
            navigation_group: navigation.group,
            navigation_sort: navigation.sort,
        })
    }
}

/// Expands `#[derive(halogen::Cluster)]` on a unit struct: implements `halogen::Cluster` for it,
/// with its slug and title derived from the type's name without `Cluster` unless its
/// `#[cluster(..)]` gives them.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let unit = matches!(&input.data, Data::Struct(data) if matches!(data.fields, Fields::Unit));
    if !unit || !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(&input.ident, USAGE));
    }
    let args = Args::parse(&input)?;
    let cluster = &input.ident;
    let name = cluster.to_string();
    let base = name
        .strip_suffix("Cluster")
        .filter(|base| !base.is_empty())
        .unwrap_or(&name);
    let slug = match &args.slug {
        Some(slug) => slug.clone(),
        None => derived_id(cluster, "cluster", "slug", base)?,
    };
    let title = match &args.title {
        Some(title) => title.to_token_stream(),
        None => LitStr::new(&names::headline(base), cluster.span()).to_token_stream(),
    };
    let label_fn = |name: &str, words: Option<&Expr>| {
        words.map(|words| {
            let function = syn::Ident::new(name, words.span());
            quote! {
                fn #function() -> ::halogen::i18n::Label {
                    ::core::convert::Into::into(#words)
                }
            }
        })
    };
    let navigation_label = label_fn("navigation_label", args.navigation_label.as_ref());
    let breadcrumb = label_fn("breadcrumb", args.breadcrumb.as_ref());
    let icon = args.navigation_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    });
    let group = args.navigation_group.as_ref().map(|group| {
        quote_spanned!(group.span()=>
            fn navigation_group() -> ::core::option::Option<::halogen::i18n::Label> {
                ::core::option::Option::Some(::core::convert::Into::into(#group))
            }
        )
    });
    let sort = args
        .navigation_sort
        .as_ref()
        .map(|sort| quote!(const NAVIGATION_SORT: ::core::option::Option<i32> = ::core::option::Option::Some(#sort);));
    Ok(quote! {
        impl ::halogen::Cluster for #cluster {
            const SLUG: &'static str = #slug;
            #icon
            #group
            #sort

            fn title() -> ::halogen::i18n::Label {
                ::core::convert::Into::into(#title)
            }

            #navigation_label
            #breadcrumb
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expanded(item: TokenStream) -> String {
        expand(item).map_or_else(|error| error.to_string(), |tokens| tokens.to_string())
    }

    #[test]
    fn the_derive_names_the_cluster_by_its_type() {
        let tokens = expanded(quote!(
            pub struct SiteSettingsCluster;
        ));
        assert!(
            tokens.contains("impl :: halogen :: Cluster for SiteSettingsCluster"),
            "{tokens}"
        );
        assert!(
            tokens.contains("const SLUG : & 'static str = \"site-settings\""),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "fn title () -> :: halogen :: i18n :: Label { :: core :: convert :: Into :: into (\"Site Settings\") }"
            ),
            "{tokens}"
        );
        assert!(!tokens.contains("pub struct"), "{tokens}");
        assert!(!tokens.contains("NAVIGATION_ICON"), "{tokens}");
        assert!(!tokens.contains("fn breadcrumb"), "{tokens}");
    }

    #[test]
    fn the_cluster_takes_its_navigation_item() {
        let tokens = expanded(quote!(
            #[cluster(
                slug = "website",
                title = Forge::Website,
                navigation_icon = Icon::Globe,
                navigation_group = Desk::Administration,
                navigation_sort = 2,
                breadcrumb = "Site"
            )]
            pub struct WebsiteCluster;
        ));
        assert!(tokens.contains("Some (Icon :: Globe)"), "{tokens}");
        assert!(
            tokens.contains(
                "fn navigation_group () -> :: core :: option :: Option < :: halogen :: i18n :: Label > { :: core :: \
                 option :: Option :: Some (:: core :: convert :: Into :: into (Desk :: Administration)) }"
            ),
            "{tokens}"
        );
        assert!(tokens.contains("const NAVIGATION_SORT"), "{tokens}");
        assert!(
            tokens.contains(":: core :: convert :: Into :: into (Forge :: Website)"),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "fn breadcrumb () -> :: halogen :: i18n :: Label { :: core :: convert :: Into :: into (\"Site\") }"
            ),
            "{tokens}"
        );
        assert!(!tokens.contains("fn navigation_label"), "{tokens}");
    }

    #[test]
    fn the_cluster_is_a_unit_struct_with_a_plain_slug() {
        let named = expanded(quote!(
            pub struct WebsiteCluster {
                name: String,
            }
        ));
        assert_eq!(named, USAGE);
        let generic = expanded(quote!(
            pub struct WebsiteCluster<T>;
        ));
        assert_eq!(generic, USAGE);
        let enumeration = expanded(quote!(
            pub enum WebsiteCluster {}
        ));
        assert_eq!(enumeration, USAGE);
        let slug = expanded(quote!(
            #[cluster(slug = "web/site")]
            pub struct WebsiteCluster;
        ));
        assert!(
            slug.starts_with("a cluster's slug is one path segment in kebab case"),
            "{slug}"
        );
        let icon = expanded(quote!(
            #[cluster(navigation_icon = "globe")]
            pub struct WebsiteCluster;
        ));
        assert!(icon.contains("takes an `Icon`"), "{icon}");
        let unknown = expanded(quote!(
            #[cluster(navigation_lable = "Website")]
            pub struct WebsiteCluster;
        ));
        assert_eq!(
            unknown,
            "Unknown field: `navigation_lable`. Did you mean `navigation_label`?"
        );
        let parent = expanded(quote!(
            #[cluster(navigation_parent_item = PostResource)]
            pub struct WebsiteCluster;
        ));
        assert!(parent.ends_with("but no `navigation_parent_item`"), "{parent}");
    }
}
