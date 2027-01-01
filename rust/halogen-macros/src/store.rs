use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{ImplItem, ImplItemFn, ItemImpl};

use crate::args::StoreArgs;
use crate::resource::labels::Names;
use crate::resource::{declared_user, generic_self_type, navigation};

pub(crate) fn expand(args: StoreArgs, block: ItemImpl) -> syn::Result<TokenStream> {
    let (resource, parameters) =
        generic_self_type(&block, "#[halogen::resource]", "StoreHooks", "MediaResource", true)?;
    let resource = resource.clone();
    let user = &declared_user(args.user.as_ref(), parameters.as_ref())?;
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let StoreArgs { store, policy, .. } = &args;
    let built = |name: &str, kind: TokenStream, required: bool| -> syn::Result<Option<TokenStream>> {
        match function(name) {
            Some(function) => {
                let name = &function.sig.ident;
                Ok(Some(quote!(<Self as ::halogen::StoreHooks>::#name(#kind::new()))))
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
    // A resource without a create or edit page leaves `form` out, and takes the trait's empty one.
    let form = quote!(::halogen::macro_support::FormSpec::from(
        <Self as ::halogen::StoreHooks>::form(::halogen::form::Form::new())
    ));
    built("table", quote!(::halogen::table::Table), true)?;
    let (configuration, configured) = match &args.configuration {
        Some(configuration) => (quote!(#configuration), quote!(&configuration)),
        None => (quote!(()), quote!(&())),
    };
    let table = quote!(::halogen::macro_support::TableSpec::from(
        <Self as ::halogen::StoreHooks>::configured_table(::halogen::table::Table::new(), #configured)
    ));
    let optional = |value: Option<TokenStream>| match value {
        Some(value) => quote!(::core::option::Option::Some(#value)),
        None => quote!(::core::option::Option::None),
    };
    let infolist = optional(
        built("infolist", quote!(::halogen::entries::Infolist), false)?
            .map(|infolist| quote!(::halogen::macro_support::InfolistSpec::from(#infolist))),
    );
    let record_actions = optional(built("record_actions", quote!(::halogen::action::Actions), false)?);
    let toolbar_actions = optional(built("toolbar_actions", quote!(::halogen::action::BulkActions), false)?);
    let edit_header_actions = optional(built("edit_header_actions", quote!(::halogen::action::Actions), false)?);
    let view_header_actions = optional(built("view_header_actions", quote!(::halogen::action::Actions), false)?);
    let rules = match function("rules") {
        Some(rules) => {
            let name = &rules.sig.ident;
            quote!(::core::option::Option::Some(::std::boxed::Box::new(
                |user: &#user, record: ::core::option::Option<&ResourceModel>| {
                    ::laravel::validation::Rules::from(<Self as ::halogen::StoreHooks>::#name(user, record))
                }
            )))
        }
        None => quote!(::core::option::Option::None),
    };

    let name = resource.to_string();
    let navigation_icon = navigation::icon(args.navigation_icon.as_ref());
    let navigation_group = match &args.navigation_group {
        Some(group) => {
            quote_spanned!(group.span()=>
                ::core::option::Option::Some(|| -> ::halogen::i18n::Label { ::core::convert::Into::into(#group) })
            )
        }
        None => quote!(::core::option::Option::None),
    };
    let navigation_sort = navigation::sort(args.navigation_sort.as_ref());
    let navigation_parent_item = navigation::parent(args.navigation_parent_item.as_ref());
    let navigation_active_icon = navigation::icon(args.navigation_active_icon.as_ref());
    let record_title_attribute = match &args.record_title_attribute {
        Some(field) => {
            quote_spanned!(field.span()=> ::core::option::Option::Some(field_name::<ResourceModel, _>(#field)))
        }
        None => quote!(::core::option::Option::None),
    };
    let max_content_width = navigation::max_content_width(args.max_content_width.as_ref());
    let autosave = navigation::autosave(args.autosave.as_ref());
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
    // The derived slug comes from the store's row type, which the macro can't see, so the boot checks it.
    crate::resource::labels::check_slug(args.slug.as_ref(), None)?;
    let Registration {
        labels,
        constructor,
        urls,
        registration,
    } = registration(&args, &cluster);
    if args.simple {
        for name in ["create_header_actions", "edit_header_actions"] {
            if let Some(actions) = function(name) {
                return Err(crate::resource::simple_header(actions, name));
            }
        }
    }
    let index_header_actions = optional(built(
        "index_header_actions",
        quote!(::halogen::action::Actions),
        false,
    )?);
    let create_header_actions = optional(built(
        "create_header_actions",
        quote!(::halogen::action::Actions),
        false,
    )?);
    let record_sub_navigation = optional(built("record_sub_navigation", quote!(::halogen::SubNavigation), false)?);
    let header_widgets = optional(built("header_widgets", quote!(::halogen::widgets::Widgets), false)?);
    let footer_widgets = optional(built("footer_widgets", quote!(::halogen::widgets::Widgets), false)?);
    let hooks = written_hooks(&function);
    let simple = args.simple;

    // Spanned at the policy, so that a policy that lacks a method is one error there.
    let required = |method: &str, takes_record: bool| {
        let method = format_ident!("{method}", span = policy.span());
        let (check, record) = if takes_record {
            (quote_spanned!(policy.span()=> check_record), quote!(, record))
        } else {
            (quote_spanned!(policy.span()=> check), TokenStream::new())
        };
        quote_spanned!(policy.span()=> ::core::option::Option::Some(#check({
            #[allow(unused_imports)]
            use policy_fallback::PolicyFallback as _;
            #policy::#method
        }, user #record)))
    };
    let optional = |method: &str, takes_record: bool| {
        let method = format_ident!("{method}", span = policy.span());
        let (arguments, argument) = if takes_record {
            (quote!(&ResourceModel), quote!(record))
        } else {
            (quote!(()), quote!(()))
        };
        quote_spanned!(policy.span()=>
            ::halogen::macro_support::OptionalMethod::<'_, #user, #arguments, _>::ask(#policy::#method, user, #argument)
        )
    };
    let declared_method = |method: &str, takes_record: bool| {
        let method = format_ident!("{method}", span = policy.span());
        let arguments = if takes_record {
            quote!(&ResourceModel)
        } else {
            quote!(())
        };
        quote_spanned!(policy.span()=>
            ::halogen::macro_support::OptionalMethod::<'_, #user, #arguments, _>::is_declared(&#policy::#method)
        )
    };
    let [view_any, create, update, delete] = [
        ("view_any", false),
        ("create", false),
        ("update", true),
        ("delete", true),
    ]
    .map(|(method, takes_record)| required(method, takes_record));
    let [export, import, share_views] = ["export", "import", "share_views"].map(|method| optional(method, false));
    let [view, replicate, view_activity, revoke_ai_access] =
        ["view", "replicate", "view_activity", "revoke_ai_access"].map(|method| optional(method, true));
    let declares_view = declared_method("view", true);
    let declares = [
        ("view", true),
        ("export", false),
        ("import", false),
        ("share_views", false),
        ("replicate", true),
        ("view_activity", true),
        ("revoke_ai_access", true),
    ]
    .map(|(method, takes_record)| {
        let is_declared = declared_method(method, takes_record);
        quote!(#method => #is_declared)
    });
    let policy_name = crate::resource::kind::policy_name(policy);
    let development = cfg!(feature = "dev-mcp").then(|| crate::resource::development::store_methods(user));
    let store_spanned = quote_spanned!(store.span()=> <#store as ::halogen::table::TableSource<#user>>::Row);

    let declared = quote! {
        pub struct #resource {
            parts: ::halogen::macro_support::StoreParts<#resource>,
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }
    };
    let items = quote! {
        // A generic resource gives the alias its user, whose bounds an alias states without effect.
        #[allow(type_alias_bounds)]
        type ResourceModel = #store_spanned;

        impl #resource {
            /// Builds the form, the table and the action lists, and notes what keeps the resource
            /// from booting, which the panel reports: a page or an action that its store can't
            /// serve, and a table that sorts, searches or filters as the store doesn't.
            #constructor {
                Self {
                    parts: ::halogen::macro_support::StoreParts::with(::halogen::macro_support::StoreDeclaration {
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
                        navigation_parent_item: #navigation_parent_item,
                        navigation_active_icon: #navigation_active_icon,
                        navigation: #navigation,
                        record_title_attribute: #record_title_attribute,
                        max_content_width: #max_content_width,
                        form_actions_are_sticky: #form_actions_are_sticky,
                        autosave: #autosave,
                        version_check: #version_check,
                        activity_log: #activity_log,
                        requires_tenant_subscription: #requires_tenant_subscription,
                        cluster: #cluster,
                        pages: ::halogen::macro_support::StorePages {
                            create: #create_page,
                            edit: #edit_page,
                            view: #view_page,
                        },
                        ai: <::halogen::macro_support::Exposure as ::core::convert::From<::halogen::ai::AiAccess<Self>>>::from(
                            <Self as ::halogen::StoreHooks>::ai(),
                        ),
                        api: <::halogen::macro_support::Exposure as ::core::convert::From<::halogen::api::ApiAccess<Self>>>::from(
                            <Self as ::halogen::StoreHooks>::api(),
                        ),
                    }, ::halogen::macro_support::StoreAdditions {
                        index_header_actions: #index_header_actions,
                        create_header_actions: #create_header_actions,
                        record_sub_navigation: #record_sub_navigation,
                        header_widgets: #header_widgets,
                        footer_widgets: #footer_widgets,
                        registration: #registration,
                    }),
                }
            }

            /// The URL of one of the resource's pages in the panel `Admin`, as in
            /// `MediaResource::url(ResourcePage::Edit("cover.png"))`, a record's by its key.
            pub fn url(page: ::halogen::ResourcePage<'_, str>) -> ::laravel::Result<::std::string::String> {
                ::halogen::macro_support::store_url::<Self, ::halogen::Admin>(page)
            }

            /// The URL of one of the resource's pages in the panel `W`, as in
            /// `MediaResource::url_in::<Write>(ResourcePage::Index)`.
            pub fn url_in<W: ::halogen::PanelId>(
                page: ::halogen::ResourcePage<'_, str>,
            ) -> ::laravel::Result<::std::string::String> {
                ::halogen::macro_support::store_url::<Self, W>(page)
            }

            #urls
        }

        impl ::halogen::ModelResource for #resource {
            type Model = ResourceModel;
            type User = #user;

            async fn check(
                user: &#user,
                record: &ResourceModel,
                ability: ::halogen::RecordAbility,
            ) -> ::laravel::Result<::laravel::auth::Access> {
                let record = ::halogen::ErasedRecord::new(::core::stringify!(#resource), record);
                policy().allows(::core::option::Option::Some(user), &record, ability).await
            }

            async fn check_create(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                policy().create(user).await
            }

            async fn check_replicate(
                user: &#user,
                record: &ResourceModel,
            ) -> ::laravel::Result<::laravel::auth::Access> {
                let record = ::halogen::ErasedRecord::new(::core::stringify!(#resource), record);
                policy().replicate(user, &record).await
            }

            fn page_url(page: ::halogen::ResourcePage<'_, ResourceModel>) -> ::laravel::Result<::std::string::String> {
                ::halogen::macro_support::store_page_url::<Self>(page)
            }

            async fn delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                ::halogen::macro_support::delete_store_record::<Self>(user, ::core::clone::Clone::clone(record), ::core::option::Option::None).await
            }
        }

        impl ::halogen::macro_support::StoreResource for #resource {
            type Store = #store;
            type Configuration = #configuration;

            const SIMPLE: bool = #simple;

            fn title_attribute() -> ::core::option::Option<&'static str> {
                #record_title_attribute
            }

            // A block that writes every hook leaves the default nothing to fill.
            #[allow(clippy::needless_update)]
            fn hooks() -> ::halogen::macro_support::WrittenHooks<Self> {
                ::halogen::macro_support::WrittenHooks {
                    #(#hooks)*
                    ..::core::default::Default::default()
                }
            }

            fn labels() -> ::halogen::macro_support::Labels {
                #labels
            }

            fn parts(&self) -> &::halogen::macro_support::StoreParts<Self> {
                &self.parts
            }

            fn policy() -> ::halogen::macro_support::Policy<#user> {
                policy()
            }

            fn form() -> ::halogen::macro_support::FormSpec {
                #form
            }

            #development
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

        /// What the policy's method that takes no record says, or `None` where the policy has none.
        fn ask<'a>(
            method: ::halogen::macro_support::UserMethod,
            user: ::core::option::Option<&'a #user>,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>> {
            #[allow(unused_imports)]
            use ::halogen::macro_support::OptionalMethods as _;
            // A store reads its records for a user, so a guest reaches none of them.
            if user.is_none() {
                return ::core::option::Option::Some(::std::boxed::Box::pin(async {
                    ::core::result::Result::Ok(::laravel::auth::Access::from(false))
                }));
            }
            match method {
                ::halogen::macro_support::UserMethod::ViewAny => #view_any,
                ::halogen::macro_support::UserMethod::Create => #create,
                ::halogen::macro_support::UserMethod::Export => #export,
                ::halogen::macro_support::UserMethod::Import => #import,
                // A store's table can't be reorderable, which its boot refuses.
                ::halogen::macro_support::UserMethod::Reorder => ::core::option::Option::None,
                ::halogen::macro_support::UserMethod::ShareViews => #share_views,
            }
        }

        /// What the policy's method that takes `record` says, or `None` where the policy has none. A store deletes its
        /// records for good, and keeps no discussion of them.
        fn ask_of<'a>(
            method: ::halogen::macro_support::RecordMethod,
            user: ::core::option::Option<&'a #user>,
            record: &'a ::halogen::ErasedRecord<'a>,
        ) -> ::laravel::Result<::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>>> {
            #[allow(unused_imports)]
            use ::halogen::macro_support::OptionalMethods as _;
            if user.is_none() {
                return ::core::result::Result::Ok(::core::option::Option::Some(::std::boxed::Box::pin(async {
                    ::core::result::Result::Ok(::laravel::auth::Access::from(false))
                })));
            }
            let record = record.downcast_ref::<ResourceModel>()?;
            ::core::result::Result::Ok(match method {
                ::halogen::macro_support::RecordMethod::View => #view,
                ::halogen::macro_support::RecordMethod::Update => #update,
                ::halogen::macro_support::RecordMethod::Delete => #delete,
                ::halogen::macro_support::RecordMethod::Replicate => #replicate,
                ::halogen::macro_support::RecordMethod::ViewActivity => #view_activity,
                ::halogen::macro_support::RecordMethod::RevokeAiAccess => #revoke_ai_access,
                ::halogen::macro_support::RecordMethod::Restore
                | ::halogen::macro_support::RecordMethod::ForceDelete
                | ::halogen::macro_support::RecordMethod::Discuss
                | ::halogen::macro_support::RecordMethod::ModerateDiscussion => ::core::option::Option::None,
            })
        }

        /// The resource's policy, which the declared resource asks.
        fn policy() -> ::halogen::macro_support::Policy<#user> {
            ::halogen::macro_support::Policy {
                name: #policy_name,
                resource: ::core::any::TypeId::of::<#resource>(),
                policy: ::core::any::TypeId::of::<#policy>(),
                declares_view: {
                    #[allow(unused_imports)]
                    use ::halogen::macro_support::OptionalMethods as _;
                    #declares_view
                },
                declares: |method| {
                    #[allow(unused_imports)]
                    use ::halogen::macro_support::OptionalMethods as _;
                    match method {
                        #(#declares,)*
                        _ => false,
                    }
                },
                has_trash: false,
                ask,
                ask_of,
            }
        }

        /// Runs a policy method that takes no record, such as `create`, for a user or, with `None`, a
        /// guest, whom a method that takes `&User` denies without running.
        fn check<'a, A: ::laravel::auth::Ability<#user, (), M> + 'a, M: 'a>(
            ability: A,
            user: impl ::core::convert::Into<::core::option::Option<&'a #user>>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(ability.check(user.into(), ()))
        }

        /// Runs a policy method that takes the record, such as `update`.
        fn check_record<'a, A: ::laravel::auth::Ability<#user, &'a ResourceModel, M> + 'a, M: 'a>(
            ability: A,
            user: impl ::core::convert::Into<::core::option::Option<&'a #user>>,
            record: &'a ResourceModel,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(ability.check(user.into(), record))
        }

    };
    let (declared, items) = match &parameters {
        None => (declared, items),
        Some(user) => (
            user.declared_names(user.forward(&[&resource], declared)?),
            user.forward(&[&resource], items)?,
        ),
    };
    Ok(quote! {
        #block

        #declared

        const _: () = {
            #items
        };
    })
}

// What the registration's configuration decides, beside the resource's own labels, constructor and URLs.
struct Registration {
    labels: TokenStream,
    constructor: TokenStream,
    urls: TokenStream,
    registration: TokenStream,
}

fn registration(args: &StoreArgs, cluster: &TokenStream) -> Registration {
    let Some(configuration) = &args.configuration else {
        return Registration {
            labels: labels(args, args.cluster.as_ref()),
            constructor: quote!(pub fn new() -> Self),
            urls: TokenStream::new(),
            registration: quote!(::core::option::Option::None),
        };
    };
    let declared = labels(args, None);
    let labels_of = |configuration: TokenStream| {
        quote_spanned!(configuration.span()=>
            ::halogen::macro_support::configured_labels(#declared, #configuration, #cluster)
        )
    };
    let [declared_labels, built_labels, linked_labels] = [
        quote_spanned!(configuration.span()=> &<#configuration as ::core::default::Default>::default()),
        quote!(&configuration),
        quote!(configuration),
    ]
    .map(labels_of);
    Registration {
        labels: declared_labels,
        constructor: quote! {
            pub fn new() -> Self {
                Self::with_configuration(::core::default::Default::default())
            }

            /// The resource as `configuration` configures this registration of it, which
            /// `Panel::configured_resource` adds.
            pub fn with_configuration(configuration: #configuration) -> Self
        },
        urls: quote! {
            /// The URL of one of the pages of the resource's registration that `configuration`
            /// configures, in the panel `Admin`.
            pub fn configured_url(
                configuration: &#configuration,
                page: ::halogen::ResourcePage<'_, str>,
            ) -> ::laravel::Result<::std::string::String> {
                Self::configured_url_in::<::halogen::Admin>(configuration, page)
            }

            /// The URL of one of the pages of the resource's registration that `configuration`
            /// configures, in the panel `W`.
            pub fn configured_url_in<W: ::halogen::PanelId>(
                configuration: &#configuration,
                page: ::halogen::ResourcePage<'_, str>,
            ) -> ::laravel::Result<::std::string::String> {
                ::halogen::macro_support::url_at::<Self, W>(page, &#linked_labels.slug)
            }
        },
        registration: quote!(::core::option::Option::Some(::halogen::macro_support::StoreRegistration::new(
            &configuration,
            #built_labels,
            <Self as ::halogen::macro_support::StoreResource>::labels().slug,
        ))),
    }
}

// The hooks that the block writes, each as the field of `WrittenHooks` that it's named after.
fn written_hooks<'a>(function: &impl Fn(&str) -> Option<&'a ImplItemFn>) -> Vec<TokenStream> {
    let hook = |name: &str, parameters: &[&str], call: &dyn Fn(TokenStream) -> TokenStream| {
        let name = &function(name)?.sig.ident;
        let parameters: Vec<_> = parameters
            .iter()
            .map(|parameter| format_ident!("{parameter}"))
            .collect();
        let call = call(quote!(<Self as ::halogen::StoreHooks>::#name(#(#parameters),*)));
        Some(quote!(#name: ::core::option::Option::Some(|#(#parameters),*| #call),))
    };
    let runs = |name: &str, parameters: &[&str]| hook(name, parameters, &|call| quote!(::std::boxed::Box::pin(#call)));
    let gives = |name: &str| hook(name, &["record"], &|call| call);
    [
        runs("navigation_badge", &["user"]),
        runs("page_heading", &["page", "user"]),
        runs("record_heading", &["operation", "record", "user"]),
        gives("record_title"),
        hook(
            "form_locked",
            &["record", "user"],
            &|call| quote!(::std::boxed::Box::pin(async move { ::core::result::Result::Ok(#call.await) })),
        ),
        runs("mutate_before_fill", &["data", "record", "user"]),
        runs("mutate_before_create", &["data", "user"]),
        runs("mutate_before_save", &["data", "record", "user"]),
        runs("before_create", &["user"]),
        runs("after_create", &["record", "user"]),
        runs("before_save", &["record", "user"]),
        runs("after_save", &["record", "user"]),
        runs("before_delete", &["record", "user"]),
        runs("after_delete", &["record", "user"]),
        gives("create_page_redirect"),
        gives("edit_page_redirect"),
        gives("created_notification"),
        gives("saved_notification"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn labels(args: &StoreArgs, cluster: Option<&syn::Path>) -> TokenStream {
    let names = Names {
        model_label: &args.model_label,
        plural_model_label: &args.plural_model_label,
        navigation_label: &args.navigation_label,
        slug: Some(&args.slug),
    };
    let base = quote!(::halogen::macro_support::row_labels::<ResourceModel>());
    crate::resource::labels::labels(base, names, cluster)
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    fn error(args: TokenStream, hooks: TokenStream) -> String {
        crate::resource::expand(
            quote!(store = MediaStore, policy = MediaPolicy, #args),
            quote!(
                impl halogen::StoreHooks for MediaResource {
                    fn form(form: Form<Media>) -> Form<Media> {
                        form
                    }

                    fn table(table: Table<Media>) -> Table<Media> {
                        table
                    }

                    #hooks
                }
            ),
        )
        .expect_err("refused")
        .to_string()
    }

    #[test]
    fn a_store_resource_words_its_record_less_pages_and_its_records_pages_with_a_hook_each() {
        let expanded = crate::resource::expand(
            quote!(store = MediaStore, policy = MediaPolicy),
            quote!(
                impl halogen::StoreHooks for MediaResource {
                    fn form(form: Form<Media>) -> Form<Media> {
                        form
                    }

                    fn table(table: Table<Media>) -> Table<Media> {
                        table
                    }

                    async fn page_heading(page: RecordLessPage, user: &User) -> laravel::Result<PageHeading> {
                        Ok(PageHeading::default())
                    }

                    async fn record_heading(
                        operation: Operation,
                        media: &Media,
                        user: &User,
                    ) -> laravel::Result<PageHeading> {
                        Ok(PageHeading::default())
                    }
                }
            ),
        )
        .expect("both hooks")
        .to_string()
        .replace(' ', "");
        for hook in ["page_heading:", "record_heading:"] {
            assert!(expanded.contains(hook), "{hook}");
        }
    }

    #[test]
    fn a_store_resource_takes_a_parameter_after_the_user_through_what_reads_its_store() {
        let expanded = crate::resource::expand(
            quote!(store = Folder<F>, policy = MediaPolicy),
            quote!(
                impl<U: MediaUser, F: Files> halogen::StoreHooks for FolderResource<U, F> {
                    fn form(form: Form<Media>) -> Form<Media> {
                        form
                    }

                    fn table(table: Table<Media>) -> Table<Media> {
                        table
                    }
                }
            ),
        )
        .expect("two parameters")
        .to_string()
        .replace(' ', "");
        for generated in [
            "pubstructFolderResource<U:MediaUser,F:Files>",
            "typeResourceModel<HalogenU,HalogenF>=<Folder<HalogenF>as::halogen::table::TableSource<HalogenU>>::Row;",
            "typeStore=Folder<HalogenF>;",
            "policy::<HalogenU,HalogenF>()",
        ] {
            assert!(expanded.contains(generated), "{generated} in {expanded}");
        }
    }

    #[test]
    fn a_simple_store_resource_refuses_the_headers_of_the_pages_that_it_lacks() {
        for hook in ["create_header_actions", "edit_header_actions"] {
            let name = format_ident!("{hook}");
            let header = error(
                quote!(simple),
                quote!(fn #name(actions: Actions<Self>) -> Actions<Self> { actions }),
            );
            assert!(header.contains(&format!("it has no `{hook}`")), "{header}");
        }
    }
}
