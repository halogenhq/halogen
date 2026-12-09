//! `#[halogen::resource(store = MediaStore, policy = MediaPolicy)]`: a resource over a record store
//! rather than a model. The expansion declares the resource's struct, builds its
//! `halogen::store::StoreDeclaration` from the `impl`'s functions and the arguments, and implements
//! `halogen::ModelResource` and `halogen::store::StoreResource` for it, whose `Model` is the store's
//! record and whose checks are the policy's. `halogen` implements `halogen::Resource` for every
//! `StoreResource`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{ImplItem, ItemImpl};

use crate::args::StoreArgs;
use crate::resource::{HOOKS, edit_distance, self_type};

/// The functions of the `impl` that a store-backed resource reads by name.
const STORE_HOOKS: [&str; 8] = [
    "form",
    "table",
    "infolist",
    "rules",
    "record_actions",
    "toolbar_actions",
    "edit_header_actions",
    "view_header_actions",
];

pub fn expand(args: TokenStream, block: ItemImpl) -> syn::Result<TokenStream> {
    let args = StoreArgs::parse(args)?;
    let resource = self_type(&block, "#[halogen::resource]", "MediaResource")?.clone();
    check_functions(&block)?;
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let StoreArgs {
        store, policy, user, ..
    } = &args;
    let built = |name: &str, kind: TokenStream, required: bool| -> syn::Result<Option<TokenStream>> {
        match function(name) {
            Some(function) if function.sig.asyncness.is_some() => Err(syn::Error::new_spanned(
                function.sig.asyncness,
                format!("`{name}` lays out the resource rather than reading records, so it isn't `async`"),
            )),
            Some(function) => {
                let name = &function.sig.ident;
                Ok(Some(quote!(Self::#name(#kind::new()))))
            }
            None if required => Err(syn::Error::new_spanned(
                &resource,
                format!(
                    "`#[halogen::resource]` needs `fn {name}({name}: {kind}<Record>) -> {kind}<Record>` in this \
                     `impl`, typed by the store's record",
                    kind = kind.to_string().rsplit("::").next().unwrap_or_default().trim(),
                ),
            )),
            None => Ok(None),
        }
    };
    let form = built("form", quote!(::halogen::form::Form), true)?.expect("`form` is required");
    let table = built("table", quote!(::halogen::table::Table), true)?.expect("`table` is required");
    let optional = |value: Option<TokenStream>| match value {
        Some(value) => quote!(::core::option::Option::Some(#value)),
        None => quote!(::core::option::Option::None),
    };
    let infolist = optional(built("infolist", quote!(::halogen::entries::Infolist), false)?);
    let record_actions = optional(built("record_actions", quote!(::halogen::action::Actions), false)?);
    let toolbar_actions = optional(built("toolbar_actions", quote!(::halogen::action::BulkActions), false)?);
    let edit_header_actions = optional(built("edit_header_actions", quote!(::halogen::action::Actions), false)?);
    let view_header_actions = optional(built("view_header_actions", quote!(::halogen::action::Actions), false)?);
    let rules = match function("rules") {
        Some(rules) => {
            let name = &rules.sig.ident;
            quote!(::core::option::Option::Some(::std::boxed::Box::new(
                |user: &#user, record: ::core::option::Option<&ResourceModel>| {
                    ::laravel::validation::Rules::from(Self::#name(user, record))
                }
            )))
        }
        None => quote!(::core::option::Option::None),
    };

    let name = resource.to_string();
    let navigation_icon = match &args.navigation_icon {
        Some(icon) => quote_spanned!(icon.span()=> ::core::option::Option::Some::<::halogen::Icon>(#icon)),
        None => quote!(::core::option::Option::None),
    };
    let navigation_group = match &args.navigation_group {
        Some(group) => {
            quote_spanned!(group.span()=> ::core::option::Option::Some(|| ::halogen::HasLabel::label(&#group)))
        }
        None => quote!(::core::option::Option::None),
    };
    let navigation_sort = match &args.navigation_sort {
        Some(sort) => quote!(::core::option::Option::Some(#sort)),
        None => quote!(::core::option::Option::None),
    };
    let record_title_attribute = match &args.record_title_attribute {
        Some(field) => {
            quote_spanned!(field.span()=> ::core::option::Option::Some(field_name::<ResourceModel, _>(#field)))
        }
        None => quote!(::core::option::Option::None),
    };
    let max_content_width = match &args.max_content_width {
        Some(width) => quote_spanned!(width.span()=> ::core::option::Option::Some::<::halogen::Width>(#width)),
        None => quote!(::core::option::Option::None),
    };
    let autosave = match &args.autosave {
        Some(delay) => {
            quote_spanned!(delay.span()=> ::core::option::Option::Some(::halogen::macro_support::milliseconds(#delay)))
        }
        None => quote!(::core::option::Option::None),
    };
    let cluster = match &args.cluster {
        Some(cluster) => {
            quote_spanned!(cluster.span()=> ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>()))
        }
        None => quote!(::core::option::Option::None),
    };
    let navigation = args.navigation;
    let form_actions_are_sticky = !args.without_sticky_form_actions;
    let version_check = !args.without_version_check;
    let activity_log = !args.without_activity_log;
    let requires_tenant_subscription = match args.requires_tenant_subscription {
        Some(required) => quote!(::core::option::Option::Some(#required)),
        None => quote!(::core::option::Option::None),
    };
    let (create_page, edit_page, view_page) = (
        !args.without_create_page,
        !args.without_edit_page,
        !args.without_view_page,
    );
    let labels = labels(&args);

    // Spanned at the policy, so that a policy that lacks a method is one error there.
    let policy_check = |method: &str, takes_record: bool| {
        let method = format_ident!("{method}", span = policy.span());
        let check = match takes_record {
            true => quote_spanned!(policy.span()=> check_record),
            false => quote_spanned!(policy.span()=> check),
        };
        let record = takes_record.then(|| quote!(, record));
        quote_spanned!(policy.span()=> #check({
            #[allow(unused_imports)]
            use policy_fallback::PolicyFallback as _;
            #policy::#method
        }, user #record))
    };
    let [view_any, create, update, delete] = [
        ("view_any", false),
        ("create", false),
        ("update", true),
        ("delete", true),
    ]
    .map(|(method, takes_record)| policy_check(method, takes_record));
    let view = match args.view {
        true => policy_check("view", true),
        false => update.clone(),
    };
    let store_spanned = quote_spanned!(store.span()=> <#store as ::halogen::table::TableSource<#user>>::Row);

    Ok(quote! {
        #block

        pub struct #resource {
            parts: ::halogen::store::StoreParts<#resource>,
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }

        const _: () = {
            type ResourceModel = #store_spanned;

            impl #resource {
                /// Builds the form, the table and the action lists, and notes what keeps the resource
                /// from booting, which the panel reports: a page or an action that its store can't
                /// serve, and a table that sorts, searches or filters as the store doesn't.
                pub fn new() -> Self {
                    Self {
                        parts: ::halogen::store::StoreParts::new(::halogen::store::StoreDeclaration {
                            name: #name,
                            form: #form,
                            table: #table,
                            infolist: #infolist,
                            record_actions: #record_actions,
                            toolbar_actions: #toolbar_actions,
                            edit_header_actions: #edit_header_actions,
                            view_header_actions: #view_header_actions,
                            rules: #rules,
                            navigation_icon: #navigation_icon,
                            navigation_group: #navigation_group,
                            navigation_sort: #navigation_sort,
                            navigation: #navigation,
                            record_title_attribute: #record_title_attribute,
                            max_content_width: #max_content_width,
                            form_actions_are_sticky: #form_actions_are_sticky,
                            autosave: #autosave,
                            version_check: #version_check,
                            activity_log: #activity_log,
                            requires_tenant_subscription: #requires_tenant_subscription,
                            cluster: #cluster,
                            pages: ::halogen::store::StorePages {
                                create: #create_page,
                                edit: #edit_page,
                                view: #view_page,
                            },
                        }),
                    }
                }

                /// The URL of one of the resource's pages in the panel `Admin`, as in
                /// `MediaResource::url(ResourcePage::Edit("cover.png"))`, a record's by its key.
                pub fn url(page: ::halogen::ResourcePage<'_, str>) -> ::laravel::Result<::std::string::String> {
                    ::halogen::store::url::<Self, ::halogen::Admin>(page)
                }

                /// The URL of one of the resource's pages in the panel `W`, as in
                /// `MediaResource::url_in::<Write>(ResourcePage::Index)`.
                pub fn url_in<W: ::halogen::PanelId>(
                    page: ::halogen::ResourcePage<'_, str>,
                ) -> ::laravel::Result<::std::string::String> {
                    ::halogen::store::url::<Self, W>(page)
                }
            }

            impl ::halogen::ModelResource for #resource {
                type Model = ResourceModel;
                type User = #user;

                async fn check(
                    user: &#user,
                    record: &ResourceModel,
                    ability: ::halogen::RecordAbility,
                ) -> ::laravel::Result<::laravel::auth::Access> {
                    match ability {
                        ::halogen::RecordAbility::View => #view.await,
                        ::halogen::RecordAbility::Update => #update.await,
                        ::halogen::RecordAbility::Delete => #delete.await,
                        // A store deletes its records for good.
                        ::halogen::RecordAbility::Restore | ::halogen::RecordAbility::ForceDelete => {
                            ::core::result::Result::Ok(::laravel::auth::Access::deny_as_not_found())
                        }
                    }
                }

                async fn check_create(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                    #create.await
                }

                fn index_url() -> ::laravel::Result<::std::string::String> {
                    ::halogen::store::current_url::<Self>(::halogen::ResourcePage::Index)
                }

                fn record_url(
                    record: &ResourceModel,
                    page: ::halogen::macro_support::RecordPage,
                ) -> ::laravel::Result<::std::string::String> {
                    ::halogen::store::record_url::<Self>(record, page)
                }

                async fn delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    ::halogen::store::delete_record::<Self>(user, ::core::clone::Clone::clone(record), ::core::option::Option::None).await
                }
            }

            impl ::halogen::store::StoreResource for #resource {
                type Store = #store;

                fn labels() -> ::halogen::macro_support::Labels {
                    #labels
                }

                fn parts(&self) -> &::halogen::store::StoreParts<Self> {
                    &self.parts
                }

                async fn check_view_any(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                    #view_any.await
                }
            }

            /// The name of the record's field `field`, which a column of another type doesn't compile as.
            fn field_name<M, C: ::halogen::ModelColumn<M>>(field: C) -> &'static str {
                field.name()
            }

            // A method that the policy lacks resolves to its namesake here, whose bound fails with a
            // message that names the policy's methods, rather than a list of unrelated traits.
            mod policy_fallback {
                #[allow(dead_code)]
                pub trait PolicyFallback<U, R> {
                    fn view_any(_: &U) -> bool
                    where
                        Self: ::halogen::macro_support::ResourcePolicy,
                    {
                        false
                    }

                    fn create(_: &U) -> bool
                    where
                        Self: ::halogen::macro_support::ResourcePolicy,
                    {
                        false
                    }

                    fn view(_: &U, _: &R) -> bool
                    where
                        Self: ::halogen::macro_support::ResourcePolicy,
                    {
                        false
                    }

                    fn update(_: &U, _: &R) -> bool
                    where
                        Self: ::halogen::macro_support::ResourcePolicy,
                    {
                        false
                    }

                    fn delete(_: &U, _: &R) -> bool
                    where
                        Self: ::halogen::macro_support::ResourcePolicy,
                    {
                        false
                    }
                }
            }

            impl<U, R> policy_fallback::PolicyFallback<U, R> for #policy {}

            /// Runs a policy method that takes no record, such as `create`.
            fn check<'a, A: ::laravel::auth::Ability<#user, (), M> + 'a, M: 'a>(
                ability: A,
                user: &'a #user,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                ::std::boxed::Box::pin(ability.check(::core::option::Option::Some(user), ()))
            }

            /// Runs a policy method that takes the record, such as `update`.
            fn check_record<'a, A: ::laravel::auth::Ability<#user, &'a ResourceModel, M> + 'a, M: 'a>(
                ability: A,
                user: &'a #user,
                record: &'a ResourceModel,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                ::std::boxed::Box::pin(ability.check(::core::option::Option::Some(user), record))
            }
        };
    })
}

/// Rejects a function that only a model's resource reads, such as `query`, and a typo of one that a
/// store-backed resource reads, such as `fn rule`, which the macro would otherwise leave uncalled.
fn check_functions(block: &ItemImpl) -> syn::Result<()> {
    for item in &block.items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let ident = &function.sig.ident;
        let name = ident.unraw().to_string();
        if STORE_HOOKS.contains(&name.as_str()) {
            continue;
        }
        if HOOKS.contains(&name.as_str()) {
            return Err(syn::Error::new_spanned(
                ident,
                format!(
                    "`{name}` is a hook of a resource over a model, which a store-backed resource doesn't read: its \
                     store lists, finds and writes the records"
                ),
            ));
        }
        if function.attrs.iter().any(|attr| {
            ["filter", "search", "sort", "tab", "ternary"]
                .iter()
                .any(|marker| attr.path().is_ident(marker))
        }) {
            return Err(syn::Error::new_spanned(
                ident,
                "a store-backed resource's store filters, searches and sorts its records itself, from the list's \
                 query: remove this method's attribute",
            ));
        }
        let closest = STORE_HOOKS
            .iter()
            .map(|hook| (edit_distance(&name, hook), hook))
            .filter(|(distance, hook)| *distance <= if hook.len() <= 5 { 1 } else { 2 })
            .min_by_key(|(distance, _)| *distance);
        if let Some((_, hook)) = closest {
            return Err(syn::Error::new_spanned(
                ident,
                format!("`{name}` isn't a function that the resource reads: did you mean `{hook}`?"),
            ));
        }
    }
    Ok(())
}

/// The resource's names: derived from the record's type unless given, under its cluster's slug when
/// it joins one.
fn labels(args: &StoreArgs) -> TokenStream {
    let overrides = [
        ("model_label", &args.model_label),
        ("plural_model_label", &args.plural_model_label),
        ("navigation_label", &args.navigation_label),
        ("slug", &args.slug),
    ]
    .into_iter()
    .filter_map(|(method, value)| {
        let method = format_ident!("{method}");
        value.as_ref().map(|value| quote!(.#method(#value)))
    });
    let labels = quote!(::halogen::store::row_labels::<ResourceModel>() #(#overrides)*);
    match &args.cluster {
        Some(cluster) => quote_spanned!(cluster.span()=> {
            let labels = #labels;
            let slug = ::std::format!("{}/{}", <#cluster as ::halogen::Cluster>::SLUG, labels.slug);
            labels.slug(&slug)
        }),
        None => labels,
    }
}
