use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;

use super::Context;
use super::doctor::doctor;
use super::nesting::{Nesting, nesting};
use super::soft_deleting::{SoftDeleting, soft_deleting};
use crate::args::Args;

pub(crate) struct Mode {
    pub items: TokenStream,
    pub resource_items: TokenStream,
    /// The fields of `ResourceParts` that the mode fills: its action lists, managers, widgets and exposures.
    pub parts: TokenStream,
    /// The policy that the parts hold.
    pub policy: TokenStream,
    /// What the constructor gives from its `parts`.
    pub construct: TokenStream,
    /// The typed resource's type, as its impl of `TypedResource` names it.
    pub typed: TokenStream,
    /// The methods of `TypedResource` that the mode implements beside the shared ones.
    pub typed_methods: TokenStream,
    pub row_states: TokenStream,
    pub form_record_actions: TokenStream,
    pub can_view: TokenStream,
    pub authorize_view_any: TokenStream,
    pub authorize_create: TokenStream,
    pub scope: TokenStream,
    pub boot_checks: TokenStream,
    pub doctor: TokenStream,
    /// What the engine of a relation manager answers in place of a resource's.
    pub engine_methods: TokenStream,
}

pub(super) fn resource_mode(args: &Args, context: &Context, narrow: &TokenStream) -> Mode {
    let Context {
        resource,
        model,
        user,
        policy: policy_call,
        labels,
        ..
    } = *context;
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a resource's policy");
    // A method that the policy lacks resolves to its namesake in `PolicyFallback`, since the
    // policy's own methods come first, and that one's bound fails with a message that names them
    // all, rather than a list of unrelated traits that have a method of the name. The trait is in
    // scope in these paths alone, so that it never stands in for another type's function.
    // The checks share the policy's span too, so that the bound that a missing method fails is one
    // error at the policy rather than another at each check.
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
    let SoftDeleting {
        delete: delete_write,
        model_resource: trash_model_resource,
        soft_deletes_impl,
        hidden_actions,
        ..
    } = soft_deleting(args, context);
    let (restore, force_delete) = match args.soft_deletes {
        Some(_) => (required("restore", true), required("force_delete", true)),
        None => (
            quote!(::core::option::Option::None),
            quote!(::core::option::Option::None),
        ),
    };
    let reorder = if context.reorders {
        required("reorder", false)
    } else {
        quote!(::core::option::Option::None)
    };
    let [view_any, create, update, delete] = [
        ("view_any", false),
        ("create", false),
        ("update", true),
        ("delete", true),
    ]
    .map(|(method, takes_record)| required(method, takes_record));
    let [export, import, share_views] = ["export", "import", "share_views"].map(|method| optional(method, false));
    let [view, view_activity, discuss, moderate_discussion, revoke_ai_access] = [
        "view",
        "view_activity",
        "discuss",
        "moderate_discussion",
        "revoke_ai_access",
    ]
    .map(|method| optional(method, true));
    let policy_name = policy_name(policy);
    let has_trash = args.soft_deletes.is_some();
    let declares_view = quote_spanned!(policy.span()=>
        ::halogen::macro_support::OptionalMethod::<'_, #user, &ResourceModel, _>::is_declared(&#policy::view)
    );
    let delete_model_write = match context.replaced_delete {
        Some(call) => quote!(async move { #call }),
        None => delete_write,
    };
    let can_view = quote!(
        (if #policy_call.declares_view {
            allows(scope, user, record, ::halogen::RecordAbility::View)
                .await?
                .allowed()
        } else {
            update
        })
    );
    let Nesting {
        scope_items,
        urls,
        page_url,
        typed,
        typed_value,
        typed_methods: nested_methods,
        boot_checks,
    } = nesting(args, context);
    let narrow_items = narrow_items(args, user, narrow);
    let configured_urls = configured_urls(args, context);
    let delegated = super::resource_impl::delegated(&quote!(#resource), user, &quote!(&self.0), true);
    let items = quote! {
        #delegated

        impl ::halogen::ModelResource for #resource {
            type Model = #model;
            type User = #user;

            async fn check(
                user: &#user,
                record: &ResourceModel,
                ability: ::halogen::RecordAbility,
            ) -> ::laravel::Result<::laravel::auth::Access> {
                allows(::core::default::Default::default(), user, record, ability).await
            }

            async fn check_create(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                #policy_call.create(user).await
            }

            async fn check_export(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                #policy_call.resource_access(user, ::halogen::ResourceAbility::Export, false).await
            }

            #page_url

            async fn delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                delete_record(&::halogen::macro_support::bound_slug(&#labels.slug), user, ::core::clone::Clone::clone(record)).await
            }

            #trash_model_resource
        }

        #soft_deletes_impl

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

                fn restore(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn force_delete(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn reorder(_: &U) -> bool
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
            match method {
                ::halogen::macro_support::UserMethod::ViewAny => #view_any,
                ::halogen::macro_support::UserMethod::Create => #create,
                ::halogen::macro_support::UserMethod::Export => #export,
                ::halogen::macro_support::UserMethod::Import => #import,
                ::halogen::macro_support::UserMethod::Reorder => #reorder,
                ::halogen::macro_support::UserMethod::ShareViews => #share_views,
            }
        }

        /// What the policy's method that takes `record` says, or `None` where the policy has none.
        fn ask_of<'a>(
            method: ::halogen::macro_support::RecordMethod,
            user: ::core::option::Option<&'a #user>,
            record: &'a ::halogen::ErasedRecord<'a>,
        ) -> ::laravel::Result<::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>>> {
            #[allow(unused_imports)]
            use ::halogen::macro_support::OptionalMethods as _;
            let record = record.downcast_ref::<ResourceModel>()?;
            ::core::result::Result::Ok(match method {
                ::halogen::macro_support::RecordMethod::View => #view,
                ::halogen::macro_support::RecordMethod::Update => #update,
                ::halogen::macro_support::RecordMethod::Delete => #delete,
                ::halogen::macro_support::RecordMethod::Restore => #restore,
                ::halogen::macro_support::RecordMethod::ForceDelete => #force_delete,
                ::halogen::macro_support::RecordMethod::ViewActivity => #view_activity,
                ::halogen::macro_support::RecordMethod::Discuss => #discuss,
                ::halogen::macro_support::RecordMethod::ModerateDiscussion => #moderate_discussion,
                ::halogen::macro_support::RecordMethod::RevokeAiAccess => #revoke_ai_access,
            })
        }

        /// The resource's policy, which the declared resource asks.
        fn policy() -> ::halogen::macro_support::Policy<#user> {
            #[allow(unused_imports)]
            use ::halogen::macro_support::OptionalMethods as _;
            ::halogen::macro_support::Policy {
                name: #policy_name,
                resource: ::core::any::TypeId::of::<#resource>(),
                declares_view: #declares_view,
                has_trash: #has_trash,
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

        /// Runs a policy method that takes the record, such as `update`, for a user or a guest.
        fn check_record<'a, A: ::laravel::auth::Ability<#user, &'a ResourceModel, M> + 'a, M: 'a>(
            ability: A,
            user: impl ::core::convert::Into<::core::option::Option<&'a #user>>,
            record: &'a ResourceModel,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(ability.check(user.into(), record))
        }

        /// What the policy says of `ability` on `record` for `user`, or a guest.
        async fn allows<'u>(
            scope: Scope<'_>,
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            record: &ResourceModel,
            ability: ::halogen::RecordAbility,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            let _ = scope;
            let record = ::halogen::ErasedRecord::new(::core::stringify!(#resource), record);
            #policy_call.allows(user.into(), &record, ability).await
        }

        #scope_items
        #narrow_items

        async fn infolist_access(
            resource: &::halogen::macro_support::DeclaredResource<'_, #user>,
            user: &#user,
            record: &::halogen::ErasedRecord<'_>,
            infolist: &::halogen::macro_support::InfolistSpec,
        ) -> ::laravel::Result<::halogen::entries::InfolistAccess> {
            let version = current_version(resource, record.downcast_ref()?)?;
            infolist
                .access_on(user, record, &[&resource.record_actions, &resource.view_actions], version.as_ref())
                .await
        }
    };
    Mode {
        items,
        resource_items: quote!(#urls #configured_urls),
        parts: quote! {
            record_actions,
            toolbar_actions,
            index_actions,
            create_actions,
            edit_actions,
            view_actions,
            hidden_actions: #hidden_actions,
            relation_managers,
            header_widgets,
            footer_widgets,
            sub_navigation,
            mcp,
            api,
        },
        policy: quote!(::core::option::Option::Some(#policy_call)),
        construct: quote!(Self(::halogen::macro_support::DeclaredResource::new(parts, #typed_value))),
        typed,
        typed_methods: quote! {
            fn find<'a>(
                &'a self,
                slug: &'a str,
                user: &'a #user,
                key: &'a str,
                locked: bool,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let model = if locked {
                        find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?
                    } else {
                        find(::core::option::Option::Some(user), key, scope).await?
                    };
                    ::core::result::Result::Ok(::halogen::ErasedRecord::owned(slug, model))
                })
            }

            fn delete_model<'a>(
                &'a self,
                user: &'a #user,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let _ = user;
                    let record = ::core::clone::Clone::clone(record.downcast_ref::<ResourceModel>()?);
                    #delete_model_write.await?;
                    ::core::result::Result::Ok(())
                })
            }

            #nested_methods
        },
        row_states: quote! {
            let mut actions = resource.record_actions.states(user, record).await?;
            if let ::core::option::Option::Some(version) = &version {
                resource.record_actions.set_version(&mut actions, version);
            }
            row.record_actions = ::core::option::Option::Some(actions);
            row.bulk_actions = resource.toolbar_actions.allowed(user, record).await?;
        },
        form_record_actions: quote! {
            let actions = match operation {
                ::halogen::form::Operation::View => &resource.view_actions,
                _ => &resource.edit_actions,
            };
            let mut action_states = actions.states(user, read.record()).await?;
            if actions.requires_version() {
                if let ::core::option::Option::Some(version) = &current_version(resource, model)? {
                    actions.set_version(&mut action_states, version);
                }
            }
            ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                model: ::core::clone::Clone::clone(read),
                key,
                record,
                entry_urls,
                header_actions: actions.schema_for(user).await?,
                action_badges: actions.badges(user, &action_states),
                action_states,
                can_view,
                locked_form,
                infolist,
                lazy_sections,
            })
        },
        can_view,
        authorize_view_any: quote!(trace.authorize(#policy_call.view_any(user)).await?.authorize()?;),
        authorize_create: quote! {
            if !resource.facts.creates {
                return ::core::result::Result::Err(::laravel::abort(404));
            }
            trace.authorize(#policy_call.create(user)).await?.authorize()?;
        },
        scope: quote! {
            ::halogen::ModelQuery::new(untrashed(scoped_query_of(query.downcast(), user, scope)))
        },
        boot_checks,
        engine_methods: TokenStream::new(),
        doctor: doctor(args, policy_call),
    }
}

fn narrow_items(args: &Args, user: &syn::Path, narrow_hook: &TokenStream) -> TokenStream {
    match &args.configuration {
        None => quote! {
            fn narrow(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let query = tenant_scope(query);
                #narrow_hook
            }
        },
        Some(configuration) => quote! {
            fn narrow(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                scoped_query_of(query, user, ::core::default::Default::default())
            }

            fn scoped_query_of(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let query = tenant_scope(query);
                let declared: #configuration = ::core::default::Default::default();
                let configuration = scope.0.unwrap_or(&declared);
                let _ = configuration;
                #narrow_hook
            }
        },
    }
}

fn configured_urls(args: &Args, context: &Context) -> TokenStream {
    let user = context.user;
    let Some(configuration) = &args.configuration else {
        return TokenStream::new();
    };
    let page_url = if args.simple { quote!(simple_url) } else { quote!(url) };
    quote! {
        /// The URL of one of the pages of the resource's registration that `configuration`
        /// configures, in the panel `Admin`, as in
        /// `PostResource::configured_url(&Shelf::Archived, ResourcePage::Edit(&post.id))`.
        pub fn configured_url(
            configuration: &#configuration,
            page: ::halogen::ResourcePage<'_, RouteKey>,
        ) -> ::laravel::Result<::std::string::String> {
            Self::configured_url_in::<::halogen::Admin>(configuration, page)
        }

        /// The URL of one of the pages of the resource's registration that `configuration`
        /// configures, in the panel `W`.
        pub fn configured_url_in<W: ::halogen::PanelId>(
            configuration: &#configuration,
            page: ::halogen::ResourcePage<'_, RouteKey>,
        ) -> ::laravel::Result<::std::string::String> {
            page.#page_url::<#user, W>(&labels_of(configuration).slug)
        }
    }
}

pub(super) fn policy_name(policy: &syn::Path) -> String {
    policy
        .segments
        .last()
        .map_or_else(String::new, |segment| segment.ident.to_string())
}
