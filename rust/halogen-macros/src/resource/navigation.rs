use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Expr, LitInt};

use super::Declaration;
use crate::args::Args;

/// The resource's cluster, which its registration's configuration may set in place of the resource's own.
pub(super) fn cluster(args: &Args) -> TokenStream {
    let declared = match &args.cluster {
        Some(cluster) => quote_spanned!(cluster.span()=>
            ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>())
        ),
        None => quote!(::core::option::Option::None),
    };
    match &args.configuration {
        Some(_) => quote!(::halogen::ResourceConfiguration::cluster(&configuration).or(#declared)),
        None => declared,
    }
}

pub(super) struct Navigation {
    pub(super) icon: TokenStream,
    pub(super) group: TokenStream,
    pub(super) sort: TokenStream,
    pub(super) parent: TokenStream,
    pub(super) active_icon: TokenStream,
    pub(super) should_register: bool,
    pub(super) has_badge: bool,
    // It may count records, so it may be `async` and the sidebar loads it after the page.
    pub(super) badge: TokenStream,
}

impl Navigation {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration { args, manager, .. } = *declaration;
        let group = match &args.navigation_group {
            Some(group) => {
                quote_spanned!(group.span()=> ::core::option::Option::Some(::core::convert::Into::into(#group)))
            }
            None => quote!(::core::option::Option::None),
        };
        // The badge may count records; the sidebar loads it after the page. A relation manager has no
        // item in the sidebar, and its trait no `navigation_badge`.
        let declared_badge = declaration.function("navigation_badge").filter(|_| manager.is_none());
        let has_badge = declared_badge.is_some();
        let navigation_badge = match declared_badge {
            // A nested resource's badge counts under the parent record that binds it, and shows nothing
            // while no record binds it.
            Some(badge) if args.parent.is_some() => {
                let call = declaration.call(badge);
                quote!({
                    let parent = self.current_scope().0;
                    ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                        match parent {
                            ::core::option::Option::Some(parent) => #call(user, parent).await,
                            ::core::option::Option::None => ::core::result::Result::Ok(::core::option::Option::None),
                        }
                    }))
                })
            }
            Some(badge) => {
                let call = declaration.call(badge);
                quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move { #call(user, &()).await })))
            }
            None => quote!({
                let _ = user;
                ::core::option::Option::None
            }),
        };
        let (declared_icon, declared_sort) = (icon(args.navigation_icon.as_ref()), sort(args.navigation_sort.as_ref()));
        // A registration's configuration may set the item's group, icon and place, in place of the
        // resource's own.
        let (item_icon, group, item_sort) = match &args.configuration {
            Some(_) => (
                quote!(::halogen::ResourceConfiguration::navigation_icon(&configuration).or(#declared_icon)),
                quote!(
                    ::halogen::ResourceConfiguration::navigation_group(&configuration).or_else(|| #group)
                ),
                quote!(::halogen::ResourceConfiguration::navigation_sort(&configuration).or(#declared_sort)),
            ),
            None => (declared_icon, group, declared_sort),
        };
        Ok(Self {
            icon: item_icon,
            group,
            sort: item_sort,
            parent: parent(args.navigation_parent_item.as_ref()),
            active_icon: icon(args.navigation_active_icon.as_ref()),
            should_register: args.navigation,
            has_badge,
            badge: navigation_badge,
        })
    }
}

pub(crate) fn icon(icon: Option<&Expr>) -> TokenStream {
    match icon {
        Some(icon) => quote_spanned!(icon.span()=> ::core::option::Option::Some::<::halogen::Icon>(#icon)),
        None => quote!(::core::option::Option::None),
    }
}

pub(crate) fn parent(parent: Option<&syn::Type>) -> TokenStream {
    match parent {
        Some(parent) => quote_spanned!(parent.span()=>
            ::core::option::Option::Some(::halogen::NavigationParent::of::<#parent>())
        ),
        None => quote!(::core::option::Option::None),
    }
}

pub(crate) fn sort(sort: Option<&LitInt>) -> TokenStream {
    match sort {
        Some(sort) => quote!(::core::option::Option::Some(#sort)),
        None => quote!(::core::option::Option::None),
    }
}

pub(crate) fn max_content_width(width: Option<&Expr>) -> TokenStream {
    match width {
        Some(width) => quote_spanned!(width.span()=> ::core::option::Option::Some::<::halogen::Width>(#width)),
        None => quote!(::core::option::Option::None),
    }
}

pub(crate) fn autosave(delay: Option<&Expr>) -> TokenStream {
    match delay {
        Some(delay) => {
            quote_spanned!(delay.span()=> ::core::option::Option::Some(::halogen::macro_support::milliseconds(#delay)))
        }
        None => quote!(::core::option::Option::None),
    }
}
