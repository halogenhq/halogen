use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::spanned::Spanned;
use syn::{Expr, ExprLit, Fields, ItemStruct, Lit, LitInt, LitStr};

use crate::action::kebab;
use crate::page::headline;

/// The arguments of `#[halogen::cluster(..)]`.
#[derive(Default)]
struct Args {
    slug: Option<LitStr>,
    title: Option<LitStr>,
    navigation_label: Option<LitStr>,
    breadcrumb: Option<LitStr>,
    /// An `Icon`, such as `Icon::Globe`.
    navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Administration`.
    navigation_group: Option<Expr>,
    navigation_sort: Option<LitInt>,
}

impl Args {
    fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let mut args = Self::default();
        let parser = syn::meta::parser(|meta: ParseNestedMeta| {
            fn set<T: syn::parse::Parse>(slot: &mut Option<T>, meta: &ParseNestedMeta) -> syn::Result<()> {
                if slot.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                *slot = Some(meta.value()?.parse()?);
                Ok(())
            }
            let strings = [
                ("slug", &mut args.slug),
                ("title", &mut args.title),
                ("navigation_label", &mut args.navigation_label),
                ("breadcrumb", &mut args.breadcrumb),
            ];
            for (name, slot) in strings {
                if meta.path.is_ident(name) {
                    return set(slot, &meta);
                }
            }
            if meta.path.is_ident("navigation_icon") {
                set::<Expr>(&mut args.navigation_icon, &meta)?;
                if let Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. })) = &args.navigation_icon {
                    return Err(
                        meta.error("`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Globe`")
                    );
                }
                return Ok(());
            }
            if meta.path.is_ident("navigation_group") {
                set::<Expr>(&mut args.navigation_group, &meta)?;
                args.navigation_group = args
                    .navigation_group
                    .take()
                    .map(crate::args::navigation_group)
                    .transpose()?;
                return Ok(());
            }
            if meta.path.is_ident("navigation_sort") {
                set::<LitInt>(&mut args.navigation_sort, &meta)
                    .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
                return args
                    .navigation_sort
                    .as_ref()
                    .map_or(Ok(()), |sort| sort.base10_parse::<i32>().map(drop));
            }
            Err(meta.error(
                "unknown argument; expected `slug`, `title`, `navigation_label`, `navigation_icon`, \
                 `navigation_group`, `navigation_sort` or `breadcrumb`",
            ))
        });
        parser.parse2(tokens)?;
        if let Some(slug) = &args.slug {
            let value = slug.value();
            let plain = !value.is_empty()
                && value
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if !plain {
                return Err(syn::Error::new_spanned(
                    slug,
                    "a cluster's slug is one path segment of lowercase letters, digits and dashes, such as `website`",
                ));
            }
        }
        Ok(args)
    }
}

/// Expands `#[halogen::cluster]` on a unit struct: implements `halogen::Cluster` for it, with its
/// slug and title derived from the type's name without `Cluster` unless given.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let args = Args::parse(args)?;
    let item: ItemStruct = syn::parse2(item).map_err(|_| {
        syn::Error::new(
            Span::call_site(),
            "`#[halogen::cluster]` goes on a unit struct, as in `#[halogen::cluster] pub struct WebsiteCluster;`",
        )
    })?;
    if !matches!(item.fields, Fields::Unit) || !item.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &item.ident,
            "`#[halogen::cluster]` goes on a unit struct, as in `#[halogen::cluster] pub struct WebsiteCluster;`",
        ));
    }
    let cluster = &item.ident;
    let name = cluster.to_string();
    let base = name
        .strip_suffix("Cluster")
        .filter(|base| !base.is_empty())
        .unwrap_or(&name);
    let slug = args
        .slug
        .clone()
        .unwrap_or_else(|| LitStr::new(&kebab(base), cluster.span()));
    let title = args
        .title
        .clone()
        .unwrap_or_else(|| LitStr::new(&headline(base), cluster.span()));
    let label = args
        .navigation_label
        .as_ref()
        .map(|label| quote!(const NAVIGATION_LABEL: &'static str = #label;));
    let breadcrumb = args
        .breadcrumb
        .as_ref()
        .map(|breadcrumb| quote!(const BREADCRUMB: &'static str = #breadcrumb;));
    let icon = args.navigation_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    });
    let group = args.navigation_group.as_ref().map(|group| {
        quote_spanned!(group.span()=>
            const NAVIGATION_GROUP: ::core::option::Option<&'static (dyn ::halogen::HasLabel + ::core::marker::Sync)> =
                ::core::option::Option::Some(&#group);
        )
    });
    let sort = args
        .navigation_sort
        .as_ref()
        .map(|sort| quote!(const NAVIGATION_SORT: ::core::option::Option<i32> = ::core::option::Option::Some(#sort);));
    Ok(quote! {
        #item

        impl ::halogen::Cluster for #cluster {
            const SLUG: &'static str = #slug;
            const TITLE: &'static str = #title;
            #label
            #icon
            #group
            #sort
            #breadcrumb
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cluster_derives_its_slug_and_title_from_its_name() {
        let tokens = expand(
            quote!(),
            quote!(
                pub struct SiteSettingsCluster;
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("impl :: halogen :: Cluster for SiteSettingsCluster"),
            "{tokens}"
        );
        assert!(
            tokens.contains("const SLUG : & 'static str = \"site-settings\""),
            "{tokens}"
        );
        assert!(
            tokens.contains("const TITLE : & 'static str = \"Site Settings\""),
            "{tokens}"
        );
        assert!(!tokens.contains("NAVIGATION_ICON"), "{tokens}");
    }

    #[test]
    fn the_cluster_takes_its_navigation_item() {
        let tokens = expand(
            quote!(
                slug = "website",
                navigation_icon = Icon::Globe,
                navigation_group = Desk::Administration,
                navigation_sort = 2,
                breadcrumb = "Site"
            ),
            quote!(
                pub struct WebsiteCluster;
            ),
        )
        .unwrap()
        .to_string();
        assert!(tokens.contains("Some (Icon :: Globe)"), "{tokens}");
        assert!(tokens.contains("Some (& Desk :: Administration)"), "{tokens}");
        assert!(tokens.contains("const NAVIGATION_SORT"), "{tokens}");
        assert!(
            tokens.contains("const BREADCRUMB : & 'static str = \"Site\""),
            "{tokens}"
        );
    }

    #[test]
    fn the_cluster_is_a_unit_struct_with_a_plain_slug() {
        let error = expand(
            quote!(),
            quote!(
                pub struct WebsiteCluster {
                    name: String,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.starts_with("`#[halogen::cluster]` goes on a unit struct"),
            "{error}"
        );
        let error = expand(
            quote!(slug = "web/site"),
            quote!(
                pub struct WebsiteCluster;
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.starts_with("a cluster's slug is one path segment"), "{error}");
        let error = expand(
            quote!(navigation_icon = "globe"),
            quote!(
                pub struct WebsiteCluster;
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("takes an `Icon`"), "{error}");
    }
}
