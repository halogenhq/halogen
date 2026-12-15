//! `#[derive(halogen::Cluster)]` on a unit struct, with its `#[cluster(..)]`: implements
//! `halogen::Cluster` with the slug and title derived from the type's name unless given.

use halogen_schema::names;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Attribute, Data, DeriveInput, Expr, ExprLit, Fields, Lit, LitInt, LitStr};

use crate::action::derived_id;

const USAGE: &str = "`#[derive(halogen::Cluster)]` goes on a unit struct, as in \
                     `#[derive(halogen::Cluster)] pub struct WebsiteCluster;`";

/// The arguments of `#[cluster(..)]`.
#[derive(Default)]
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
    /// The arguments of the `#[cluster(..)]` attributes among `attrs`.
    fn parse(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut args = Self::default();
        for attr in attrs.iter().filter(|attr| attr.path().is_ident("cluster")) {
            attr.parse_nested_meta(|meta| args.set(&meta))?;
        }
        if let Some(slug) = args.slug.as_ref().filter(|slug| !names::is_kebab(&slug.value())) {
            return Err(syn::Error::new_spanned(
                slug,
                "a cluster's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by \
                 dashes, such as `website`",
            ));
        }
        Ok(args)
    }

    fn set(&mut self, meta: &ParseNestedMeta) -> syn::Result<()> {
        fn set<T: syn::parse::Parse>(slot: &mut Option<T>, meta: &ParseNestedMeta) -> syn::Result<()> {
            if slot.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            *slot = Some(meta.value()?.parse()?);
            Ok(())
        }
        if meta.path.is_ident("slug") {
            return set(&mut self.slug, meta);
        }
        let labels = [
            ("title", &mut self.title),
            ("navigation_label", &mut self.navigation_label),
            ("breadcrumb", &mut self.breadcrumb),
        ];
        for (name, slot) in labels {
            if meta.path.is_ident(name) {
                return set(slot, meta);
            }
        }
        if meta.path.is_ident("navigation_icon") {
            set::<Expr>(&mut self.navigation_icon, meta)?;
            if let Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. })) = &self.navigation_icon {
                return Err(meta.error("`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Globe`"));
            }
            return Ok(());
        }
        if meta.path.is_ident("navigation_group") {
            set::<Expr>(&mut self.navigation_group, meta)?;
            self.navigation_group = self
                .navigation_group
                .take()
                .map(crate::args::navigation_group)
                .transpose()?;
            return Ok(());
        }
        if meta.path.is_ident("navigation_sort") {
            set::<LitInt>(&mut self.navigation_sort, meta)
                .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
            return self
                .navigation_sort
                .as_ref()
                .map_or(Ok(()), |sort| sort.base10_parse::<i32>().map(drop));
        }
        Err(meta.error(
            "unknown argument; expected `slug`, `title`, `navigation_label`, `navigation_icon`, \
             `navigation_group`, `navigation_sort` or `breadcrumb`",
        ))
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
    let args = Args::parse(&input.attrs)?;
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
            #[cluster(label = "Website")]
            pub struct WebsiteCluster;
        ));
        assert!(unknown.starts_with("unknown argument"), "{unknown}");
    }
}
