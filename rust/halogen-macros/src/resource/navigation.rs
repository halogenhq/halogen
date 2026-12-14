//! A resource's item in the sidebar, which a relation manager has none of, and the options of its
//! pages that `#[halogen::resource]` and a store's resource share.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Expr, LitInt};

use super::Declaration;
use crate::args::Args;

/// `is_simple` and `cluster`, for a resource that is simple or in a cluster, and the create page that
/// a simple resource hasn't. A nested resource is neither, which `Args::parse` refuses.
pub(super) fn simple_and_cluster(args: &Args) -> TokenStream {
    let is_simple = args.simple.then(|| {
        quote! {
            fn is_simple(&self) -> bool {
                true
            }

            fn has_create_page(&self) -> bool {
                false
            }
        }
    });
    let declared = args.cluster.as_ref().map(|cluster| {
        quote_spanned!(cluster.span()=>
            ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>())
        )
    });
    // A registration's configuration may file it in a cluster of the application's, in place of the
    // resource's own.
    let cluster = match (&args.configuration, declared) {
        (Some(_), declared) => {
            let declared = declared.unwrap_or_else(|| quote!(::core::option::Option::None));
            Some(quote! {
                fn cluster(&self) -> ::core::option::Option<::halogen::cluster::ClusterInfo> {
                    ::halogen::ResourceConfiguration::cluster(&self.configuration).or(#declared)
                }
            })
        }
        (None, Some(declared)) => Some(quote! {
            fn cluster(&self) -> ::core::option::Option<::halogen::cluster::ClusterInfo> {
                #declared
            }
        }),
        (None, None) => None,
    };
    quote!(#is_simple #cluster)
}

/// The `Resource` methods' bodies of the sidebar's item.
pub(super) struct Navigation {
    pub(super) icon: TokenStream,
    pub(super) group: TokenStream,
    pub(super) sort: TokenStream,
    /// The item that the resource's item nests under, a `NavigationParent`, or `None`.
    pub(super) parent: TokenStream,
    pub(super) active_icon: TokenStream,
    pub(super) should_register: bool,
    /// The badge, which may count records, so it may be `async`; the sidebar loads it after the page.
    pub(super) badge: TokenStream,
}

impl Navigation {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration {
            args,
            resource,
            manager,
            ..
        } = *declaration;
        let function = |name: &str| declaration.function(name);
        let group = match &args.navigation_group {
            Some(group) => {
                quote_spanned!(group.span()=> ::core::option::Option::Some(::halogen::HasLabel::label(&#group)))
            }
            None => quote!(::core::option::Option::None),
        };
        for name in ["badge", "is_visible"] {
            if let (Some(function), None) = (function(name), &manager) {
                return Err(syn::Error::new_spanned(
                    &function.sig.ident,
                    format!(
                        "`{name}` is a relation manager's, for its tab: a resource's item in the sidebar takes \
                         `navigation_badge`"
                    ),
                ));
            }
        }
        // The badge may count records, so it may be `async`; the sidebar loads it after the page.
        let navigation_badge = match function("navigation_badge") {
            Some(badge) if manager.is_some() => {
                return Err(syn::Error::new_spanned(
                    &badge.sig.ident,
                    "a relation manager has no item in the sidebar, so it has no badge: declare `navigation_badge` in the \
                     related model's resource",
                ));
            }
            // A nested resource's badge counts under the parent record that binds it, and shows nothing
            // while no record binds it.
            Some(badge) if args.parent.is_some() => {
                let name = &badge.sig.ident;
                let call = match badge.sig.asyncness {
                    Some(_) => quote!(#resource::#name(user, parent).await),
                    None => quote!(#resource::#name(user, parent)),
                };
                quote!({
                    let parent = self.current_scope().0;
                    ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                        match parent {
                            ::core::option::Option::Some(parent) => #call,
                            ::core::option::Option::None => ::core::result::Result::Ok(::core::option::Option::None),
                        }
                    }))
                })
            }
            Some(badge) => {
                let name = &badge.sig.ident;
                let call = match badge.sig.asyncness {
                    Some(_) => quote!(#resource::#name(user).await),
                    None => quote!(#resource::#name(user)),
                };
                quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move { #call })))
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
                quote!(::halogen::ResourceConfiguration::navigation_icon(&self.configuration).or(#declared_icon)),
                quote!(
                    ::halogen::ResourceConfiguration::navigation_group(&self.configuration)
                        .map(|group| group.text())
                        .or_else(|| #group)
                ),
                quote!(::halogen::ResourceConfiguration::navigation_sort(&self.configuration).or(#declared_sort)),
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
            badge: navigation_badge,
        })
    }
}

/// The sidebar item's `icon`, an `Icon`, or `None`.
pub(crate) fn icon(icon: Option<&Expr>) -> TokenStream {
    match icon {
        Some(icon) => quote_spanned!(icon.span()=> ::core::option::Option::Some::<::halogen::Icon>(#icon)),
        None => quote!(::core::option::Option::None),
    }
}

/// The resource or the page whose item the item nests under, as a `NavigationParent`, or `None`.
pub(crate) fn parent(parent: Option<&syn::Path>) -> TokenStream {
    match parent {
        Some(parent) => quote_spanned!(parent.span()=>
            ::core::option::Option::Some(::halogen::NavigationParent::of::<#parent>())
        ),
        None => quote!(::core::option::Option::None),
    }
}

/// The sidebar item's place among its group's, or `None`.
pub(crate) fn sort(sort: Option<&LitInt>) -> TokenStream {
    match sort {
        Some(sort) => quote!(::core::option::Option::Some(#sort)),
        None => quote!(::core::option::Option::None),
    }
}

/// The pages' `max_content_width`, a `Width`, or `None`.
pub(crate) fn max_content_width(width: Option<&Expr>) -> TokenStream {
    match width {
        Some(width) => quote_spanned!(width.span()=> ::core::option::Option::Some::<::halogen::Width>(#width)),
        None => quote!(::core::option::Option::None),
    }
}

/// The delay after which the edit page saves by itself, or `None`.
pub(crate) fn autosave(delay: Option<&Expr>) -> TokenStream {
    match delay {
        Some(delay) => {
            quote_spanned!(delay.span()=> ::core::option::Option::Some(::halogen::macro_support::milliseconds(#delay)))
        }
        None => quote!(::core::option::Option::None),
    }
}
