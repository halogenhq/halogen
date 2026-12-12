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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_takes_its_sidebar_item_from_its_arguments_and_its_badge() {
        let badge = quote!(
            impl PostResource {
                async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
                    Ok(None)
                }
            }
        );
        let args = quote!(
            model = Post,
            policy = PostPolicy,
            navigation_icon = Icon::Newspaper,
            navigation_sort = 3
        );
        declared(args, badge, |declaration| {
            let navigation = Navigation::of(declaration).unwrap();
            assert!(navigation.icon.to_string().contains("Icon :: Newspaper"));
            assert_eq!(navigation.sort.to_string(), ":: core :: option :: Option :: Some (3)");
            assert!(
                navigation
                    .badge
                    .to_string()
                    .contains("PostResource :: navigation_badge (user) . await")
            );
            assert!(navigation.should_register);
        });
    }

    #[test]
    fn a_resource_nests_its_item_under_its_parent_with_an_icon_of_its_own_while_active() {
        let args = quote!(
            model = Category,
            policy = CategoryPolicy,
            navigation_parent_item = PostResource,
            navigation_active_icon = Icon::FolderOpen
        );
        declared(args, quote!(impl CategoryResource {}), |declaration| {
            let navigation = Navigation::of(declaration).unwrap();
            assert_eq!(
                navigation.parent.to_string(),
                ":: core :: option :: Option :: Some (:: halogen :: NavigationParent :: of :: < PostResource > ())"
            );
            assert!(navigation.active_icon.to_string().contains("Icon :: FolderOpen"));
        });
        declared(
            quote!(model = Category, policy = CategoryPolicy),
            quote!(impl CategoryResource {}),
            |declaration| {
                let navigation = Navigation::of(declaration).unwrap();
                assert_eq!(navigation.parent.to_string(), ":: core :: option :: Option :: None");
                assert_eq!(
                    navigation.active_icon.to_string(),
                    ":: core :: option :: Option :: None"
                );
            },
        );
    }

    #[test]
    fn a_nested_resources_badge_counts_under_the_parent_record_that_binds_it() {
        let badge = quote!(
            impl AgendaItemResource {
                fn navigation_badge(user: &User, meetup: &Meetup) -> laravel::Result<Option<Badge>> {
                    Ok(None)
                }
            }
        );
        let args = quote!(
            model = AgendaItem,
            policy = AgendaItemPolicy,
            parent = MeetupResource,
            parent_relationship = AgendaItem::meetup
        );
        declared(args, badge, |declaration| {
            let badge = Navigation::of(declaration).unwrap().badge.to_string();
            assert!(badge.contains("self . current_scope () . 0"), "{badge}");
            assert!(
                badge.contains("AgendaItemResource :: navigation_badge (user , parent)"),
                "{badge}"
            );
        });
    }

    #[test]
    fn a_resources_sidebar_item_has_no_tab_badge() {
        let badge = quote!(
            impl PostResource {
                fn badge(user: &User) -> Option<Badge> {
                    None
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), badge, |declaration| {
            let error = Navigation::of(declaration).err().unwrap().to_string();
            assert!(
                error.starts_with("`badge` is a relation manager's, for its tab"),
                "{error}"
            );
        });
    }

    #[test]
    fn the_options_of_the_pages_are_none_unless_given() {
        assert_eq!(
            max_content_width(None).to_string(),
            ":: core :: option :: Option :: None"
        );
        let delay: Expr = syn::parse_quote!(Duration::from_secs(2));
        assert!(
            autosave(Some(&delay))
                .to_string()
                .contains("milliseconds (Duration :: from_secs (2))")
        );
    }

    #[test]
    fn a_configured_registration_takes_its_cluster_and_its_item_from_its_configuration() {
        let args = Args::parse(quote!(
            model = Redirect,
            policy = RedirectPolicy,
            configuration = Placement
        ))
        .unwrap();
        let code = simple_and_cluster(&args).to_string();
        assert!(
            code.contains(
                ":: halogen :: ResourceConfiguration :: cluster (& self . configuration) . or (:: core :: option :: \
                 Option :: None)"
            ),
            "{code}"
        );
        let args = quote!(
            model = Redirect,
            policy = RedirectPolicy,
            configuration = Placement,
            navigation_icon = Icon::ArrowRightLeft
        );
        declared(args, quote!(impl RedirectResource {}), |declaration| {
            let navigation = Navigation::of(declaration).unwrap();
            let icon = navigation.icon.to_string();
            assert!(
                icon.starts_with(
                    ":: halogen :: ResourceConfiguration :: navigation_icon (& self . configuration) . or"
                ),
                "{icon}"
            );
            assert!(icon.contains("Icon :: ArrowRightLeft"), "{icon}");
            assert!(
                navigation
                    .group
                    .to_string()
                    .contains("navigation_group (& self . configuration) . map (| group | group . text ())"),
            );
            assert!(
                navigation
                    .sort
                    .to_string()
                    .contains("navigation_sort (& self . configuration)")
            );
        });
    }

    #[test]
    fn a_simple_resource_in_a_cluster_says_so() {
        let args = Args::parse(quote!(model = Post, policy = PostPolicy, simple, cluster = Settings)).unwrap();
        let code = simple_and_cluster(&args).to_string();
        assert!(code.contains("fn is_simple (& self) -> bool { true }"), "{code}");
        assert!(code.contains("ClusterInfo :: of :: < Settings > ()"), "{code}");
        let args = Args::parse(quote!(model = Post, policy = PostPolicy)).unwrap();
        assert!(simple_and_cluster(&args).is_empty());
    }
}
