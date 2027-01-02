use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Ident;
use syn::spanned::Spanned;

use super::Context;
use crate::args::Args;

pub(super) struct Nesting {
    pub(super) scope_items: TokenStream,
    pub(super) urls: TokenStream,
    pub(super) page_url: TokenStream,
    /// The typed resource's type.
    pub(super) typed: TokenStream,
    /// The typed resource of the constructor.
    pub(super) typed_value: TokenStream,
    pub(super) typed_methods: TokenStream,
    pub(super) boot_checks: TokenStream,
}

/// The records of a nested resource outside a request that binds its parent: those under a record of `parent`, the
/// parent resource, whose policy lets `user` `view` it.
pub(crate) struct UnderParents {
    /// The query, which keeps to the parent resource's scope.
    pub(crate) records: TokenStream,
    /// The call that loads the parents.
    pub(crate) load: TokenStream,
    /// Passes over `model` in a loop when the policy refuses its parent, `owner`.
    pub(crate) check: TokenStream,
}

pub(crate) fn under_parents(relation: &Ident) -> UnderParents {
    UnderParents {
        records: quote! {
            narrow(ResourceModel::query(), ::core::option::Option::Some(user)).filter(
                ::laravel::model::Relation::exists_where(
                    ResourceModel::#relation,
                    is_reached(::core::option::Option::Some(user), parent),
                ),
            )
        },
        load: quote!(with(ResourceModel::#relation)),
        // `Into` reads the parent of a `BelongsTo<Parent>` and of a `BelongsTo<Option<Parent>>` alike.
        check: quote! {
            let ::core::option::Option::Some(owner) = model
                .#relation
                .try_loaded()
                .and_then(::core::convert::Into::<::core::option::Option<&ParentModel>>::into)
            else {
                continue;
            };
            let erased = ::halogen::ErasedRecord::new(parent.identity().slug(), owner);
            if !parent.authorization().access(user, &erased, ::halogen::RecordAbility::View).await?.allowed() {
                continue;
            }
        },
    }
}

pub(super) fn nesting(args: &Args, context: &Context) -> Nesting {
    let Context {
        resource,
        model,
        user,
        labels,
        navigation_icon,
        ..
    } = *context;
    let (model_field, model_value) = &context.model_marker;
    // A resource over a model that is one of the host's parameters holds its type.
    let (typed_unit, typed_unit_value) = match model_field {
        Some(field) => (quote!(struct Typed { #field }), quote!(Typed { #model_value })),
        None => (
            quote!(
                struct Typed;
            ),
            quote!(Typed),
        ),
    };
    let (Some(parent), Some(relation)) = (&args.parent, &args.parent_relationship) else {
        // A simple resource's list opens its create and edit modals.
        let (page_url, simple) = if args.simple {
            (quote!(simple_url), quote!(true))
        } else {
            (quote!(url), quote!(false))
        };
        // A built-in action's URL names the registration that the request reaches the resource through.
        let registration_slug = match &args.configuration {
            Some(_) => quote!(&::halogen::macro_support::registration_slug(&#labels.slug)),
            None => quote!(&#labels.slug),
        };
        let scope_items = match &args.configuration {
            None => quote! {
                /// A resource reaches its records through its `query` alone.
                #[derive(Clone, Copy, Default)]
                struct Scope<'a>(::core::marker::PhantomData<&'a ()>);

                #typed_unit

                impl Typed {
                    fn current_scope(&self) -> Scope<'_> {
                        Scope(::core::marker::PhantomData)
                    }
                }

                /// The records that the user, or a guest with `None`, may reach through the resource.
                fn scoped<'u>(
                    user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                    scope: Scope<'_>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    scoped_query_of(ResourceModel::query(), user.into(), scope)
                }

                fn scoped_query_of(
                    query: ::laravel::db::Builder<ResourceModel>,
                    user: ::core::option::Option<&#user>,
                    _: Scope<'_>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    narrow(query, user)
                }
            },
            Some(configuration) => quote! {
                /// A configurable resource reaches its records through its `query` with the configuration
                /// of its registration, and with the configuration's `Default` where no registration
                /// is at hand.
                #[derive(Clone, Copy, Default)]
                struct Scope<'a>(::core::option::Option<&'a #configuration>);

                struct Typed {
                    configuration: #configuration,
                    #model_field
                }

                impl Typed {
                    fn current_scope(&self) -> Scope<'_> {
                        Scope(::core::option::Option::Some(&self.configuration))
                    }
                }

                /// The records that the user, or a guest with `None`, may reach through the resource.
                fn scoped<'u>(
                    user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                    scope: Scope<'_>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    scoped_query_of(ResourceModel::query(), user.into(), scope)
                }
            },
        };
        return Nesting {
            scope_items,
            urls: quote! {
                /// The URL of one of the resource's pages in the panel `Admin`, as in
                /// `PostResource::url(ResourcePage::Edit(&post.id))`.
                pub fn url(page: ::halogen::ResourcePage<'_, RouteKey>) -> ::laravel::Result<::std::string::String> {
                    Self::url_in::<::halogen::Admin>(page)
                }

                /// The URL of one of the resource's pages in the panel `W`, as in
                /// `PostResource::url_in::<Write>(ResourcePage::Edit(&post.id))`.
                pub fn url_in<W: ::halogen::PanelId>(
                    page: ::halogen::ResourcePage<'_, RouteKey>,
                ) -> ::laravel::Result<::std::string::String> {
                    page.#page_url::<#user, W>(&#labels.slug)
                }

                /// The URL of the page that lists the relation of the manager `M` for the record whose route
                /// key is `key`, in the panel `Admin`, as in
                /// `CustomerResource::relation_url::<OrdersRelationManager>(&customer.id)`. The resource's
                /// `record_sub_navigation` adds the page.
                pub fn relation_url<M: ::halogen::relation_manager::OwnedBy<#model>>(
                    key: &RouteKey,
                ) -> ::laravel::Result<::std::string::String> {
                    Self::relation_url_in::<::halogen::Admin, M>(key)
                }

                /// The URL of that page in the panel `W`, as in
                /// `CustomerResource::relation_url_in::<Support, OrdersRelationManager>(&customer.id)`.
                pub fn relation_url_in<W: ::halogen::PanelId, M: ::halogen::relation_manager::OwnedBy<#model>>(
                    key: &RouteKey,
                ) -> ::laravel::Result<::std::string::String> {
                    let view = Self::url_in::<W>(::halogen::ResourcePage::View(key))?;
                    ::core::result::Result::Ok(::halogen::macro_support::relation_url(&view, M::RELATIONSHIP))
                }

                /// The URL of the create page, starting the fields that `fill` sets with its values, as in
                /// `CommentResource::create_url_with(|data| data.insert(Comment::post_id, post.id))`. The page
                /// leaves out a value for a field that the user may not see or change.
                pub fn create_url_with(
                    fill: impl ::core::ops::FnOnce(&mut ::halogen::form::FormData<#model>),
                ) -> ::laravel::Result<::std::string::String> {
                    let mut data = ::halogen::form::FormData::new();
                    fill(&mut data);
                    ::core::result::Result::Ok(::halogen::macro_support::fill_url(
                        ::halogen::ResourcePage::<RouteKey>::Create.url::<#user, ::halogen::Admin>(&#labels.slug)?,
                        data,
                    ))
                }

                /// The URL of the list that opens the modal of the record action `A` on the record whose
                /// route key is `key`, as in `PostResource::action_url::<Publish>(&post.id)`: the list
                /// opens it once the server authorizes it as it would the run, and opens nothing for an
                /// action without a modal, so that a link never runs one.
                pub fn action_url<A>(key: &RouteKey) -> ::laravel::Result<::std::string::String>
                where
                    A: ::halogen::action::ActionOf<
                            Self,
                            Model = <Self as ::halogen::ModelResource>::Model,
                            User = <Self as ::halogen::ModelResource>::User,
                        >,
                {
                    ::core::result::Result::Ok(::halogen::macro_support::action_url(
                        ::halogen::ResourcePage::<RouteKey>::Index.url::<#user, ::halogen::Admin>(&#labels.slug)?,
                        A::NAME,
                        key,
                    ))
                }
            },
            page_url: quote! {
                fn page_url(page: ::halogen::ResourcePage<'_, ResourceModel>) -> ::laravel::Result<::std::string::String> {
                    ::halogen::macro_support::page_url::<#user, ResourceModel>(
                        page,
                        #registration_slug,
                        #simple,
                        route_key_of,
                    )
                }
            },
            typed: quote!(Typed),
            typed_value: match &args.configuration {
                Some(_) => quote!(Typed {
                    configuration,
                    #model_value
                }),
                None => typed_unit_value,
            },
            typed_methods: TokenStream::new(),
            boot_checks: TokenStream::new(),
        };
    };
    let parent_model = quote_spanned!(parent.span()=> <#parent as ::halogen::ModelResource>::Model);
    // A nested resource joins no cluster and takes no configuration, so its slug is the one it declares.
    Nesting {
        scope_items: quote! {
            type ParentModel = #parent_model;
            type ParentKey = <ParentModel as ::laravel::routing::RouteModel>::Key;

            impl ::halogen::NestedResource for #resource {
                type Parent = #parent;

                fn relation() -> &'static str {
                    static RELATION: ::std::sync::LazyLock<::std::string::String> =
                        ::std::sync::LazyLock::new(|| (#labels).slug.replace('-', "_"));
                    &RELATION
                }

                fn tab_label() -> ::halogen::i18n::Label {
                    (#labels).navigation_label
                }

                fn tab_icon() -> ::core::option::Option<::halogen::Icon> {
                    #navigation_icon
                }
            }

            /// A nested resource reaches the records of its `query` that belong to the parent record
            /// that binds it, or to any that the user reaches through the parent resource, and none
            /// with neither.
            #[derive(Clone, Copy, Default)]
            struct Scope<'a>(
                ::core::option::Option<&'a ParentModel>,
                ::core::option::Option<&'a dyn ::halogen::Resource<#user>>,
            );

            /// The resource's typed code, under the parent record or the parent resource that binds it.
            struct Typed {
                parent: ::core::option::Option<ParentModel>,
                parents: ::core::option::Option<::std::sync::Arc<dyn ::halogen::Resource<#user>>>,
            }

            impl Typed {
                fn current_scope(&self) -> Scope<'_> {
                    Scope(self.parent.as_ref(), self.parents.as_deref())
                }
            }

            /// Whether the user, or a guest with `None`, reaches a parent record through `parents`.
            fn is_reached(
                user: ::core::option::Option<&#user>,
                parents: &dyn ::halogen::Resource<#user>,
            ) -> ::laravel::db::Condition {
                let key = <ParentModel as ::laravel::model::Model>::META.key;
                let reached: ::laravel::db::Builder<ParentModel> = parents
                    .authorization()
                    .scope(user, ::halogen::ModelQuery::new(<ParentModel>::query()))
                    .downcast();
                key.is_in(reached.select_column(key))
            }

            /// The records that the user, or a guest with `None`, may reach through the resource.
            fn scoped<'u>(
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                scoped_query_of(ResourceModel::query(), user.into(), scope)
            }

            fn scoped_query_of(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let query = narrow(query, user);
                let of_parent = match scope {
                    Scope(::core::option::Option::Some(parent), _) => {
                        let key = <ParentModel as ::laravel::model::Model>::META.key;
                        key.eq(::core::clone::Clone::clone(key.get(parent)))
                    }
                    Scope(_, ::core::option::Option::Some(parents)) => is_reached(user, parents),
                    Scope(::core::option::Option::None, ::core::option::Option::None) => {
                        return ::halogen::reaches_nothing(query);
                    }
                };
                query.filter(::laravel::model::Relation::exists_where(ResourceModel::#relation, of_parent))
            }

            /// The URL of `page` under the parent record whose route key is `parent`.
            fn nested_page_url(
                page: ::halogen::ResourcePage<'_, ResourceModel>,
                parent: &str,
            ) -> ::laravel::Result<::std::string::String> {
                let labels = #labels;
                let index = <#parent as ::halogen::ModelResource>::page_url(::halogen::ResourcePage::Index)?;
                let mut key = ::std::string::String::new();
                let page = ::halogen::macro_support::by_route_key(page, &mut key, route_key_of)?;
                ::core::result::Result::Ok(page.nested_url(&index, parent, &labels.slug))
            }
        },
        urls: quote! {
            /// The URL of one of the resource's pages under the parent record whose route key is
            /// `parent`, as in `AgendaItemResource::url(&meetup.id, ResourcePage::Edit(&item.id))`.
            pub fn url(
                parent: &ParentKey,
                page: ::halogen::ResourcePage<'_, RouteKey>,
            ) -> ::laravel::Result<::std::string::String> {
                let index = <#parent as ::halogen::ModelResource>::page_url(::halogen::ResourcePage::Index)?;
                ::core::result::Result::Ok(page.nested_url(&index, parent, &#labels.slug))
            }

            /// The URL of the page that lists the relation of the manager `M` for the record whose route
            /// key is `key`, under the parent record whose route key is `parent`. The resource's
            /// `record_sub_navigation` adds the page.
            pub fn relation_url<M: ::halogen::relation_manager::OwnedBy<#model>>(
                parent: &ParentKey,
                key: &RouteKey,
            ) -> ::laravel::Result<::std::string::String> {
                let view = Self::url(parent, ::halogen::ResourcePage::View(key))?;
                ::core::result::Result::Ok(::halogen::macro_support::relation_url(&view, M::RELATIONSHIP))
            }
        },
        page_url: quote! {
            /// The page under the parent record that binds the resource in the current request.
            fn page_url(page: ::halogen::ResourcePage<'_, ResourceModel>) -> ::laravel::Result<::std::string::String> {
                let parent = ::halogen::macro_support::nested_parent(&(#labels).slug)?;
                nested_page_url(page, parent.as_str())
            }
        },
        typed: quote!(Typed),
        typed_value: quote!(Typed {
            parent: ::core::option::Option::None,
            parents: ::core::option::Option::None
        }),
        typed_methods: quote! {
            fn nest(
                &self,
                parent: ::halogen::ErasedRecord<'static>,
            ) -> ::laravel::Result<::std::sync::Arc<dyn ::halogen::macro_support::TypedResource<#user>>> {
                ::core::result::Result::Ok(::std::sync::Arc::new(Typed {
                    parent: ::core::option::Option::Some(parent.downcast()?),
                    parents: ::core::option::Option::None,
                }))
            }

            fn under_any(
                &self,
                parents: &::std::sync::Arc<dyn ::halogen::Resource<#user>>,
            ) -> ::core::option::Option<::std::sync::Arc<dyn ::halogen::macro_support::TypedResource<#user>>> {
                ::core::option::Option::Some(::std::sync::Arc::new(Typed {
                    parent: ::core::option::Option::None,
                    parents: ::core::option::Option::Some(::std::sync::Arc::clone(parents)),
                }))
            }

            fn scope_under(
                &self,
                user: ::core::option::Option<&#user>,
                query: ::halogen::ModelQuery,
                parent: &dyn ::halogen::Resource<#user>,
                owner: &::halogen::ErasedRecord<'_>,
            ) -> ::halogen::ModelQuery {
                let mut reached = is_reached(user, parent);
                // The user is on the owner's page, which the parents' scope leaves out while it is in the trash.
                if let ::core::result::Result::Ok(owner) = owner.downcast_ref::<ParentModel>() {
                    let key = <ParentModel as ::laravel::model::Model>::META.key;
                    reached |= key.eq(::core::clone::Clone::clone(key.get(owner)));
                }
                let under_parents = ::laravel::model::Relation::exists_where(ResourceModel::#relation, reached);
                ::halogen::ModelQuery::new(untrashed(narrow(query.downcast(), user)).filter(under_parents))
            }
        },
        boot_checks: quote! {
            problems.extend(::halogen::macro_support::nested_problems(
                ::core::stringify!(#resource),
                &(#labels).slug,
            ));
            // The panel binds a parent from a resource of its own, so a nested resource nests one level deep.
            let parent = <#parent as ::core::default::Default>::default();
            if ::halogen::Resource::<#user>::identity(&parent).parent_model().is_some() {
                problems.push(::std::format!(
                    "{} nests under {}, which is nested itself: nest it under a resource of its own",
                    ::core::stringify!(#resource),
                    ::core::stringify!(#parent),
                ));
            }
        },
    }
}
