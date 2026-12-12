//! A nested resource, whose pages live under a record of its parent resource.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::{Context, Declaration};
use crate::args::Args;

/// What differs between a resource and a nested resource (`parent = ..`): how it reaches its records
/// (`Scope`, `scoped`), its URLs, and for a nested resource, the resource bound to a parent record,
/// `Nested`, which implements `Resource` beside the resource itself.
pub(super) struct Nesting {
    /// `Scope`, the `current_scope` of the resource, `scoped`, and a nested resource's `Nested`.
    pub(super) scope_items: TokenStream,
    /// The resource's typed URL helpers.
    pub(super) urls: TokenStream,
    /// `ModelResource`'s `index_url` and `record_url`.
    pub(super) record_urls: TokenStream,
    /// The methods of the resource's own `impl Resource` that only a nested resource has.
    pub(super) resource_methods: TokenStream,
    /// The checks that `new` runs on a nested resource.
    pub(super) boot_checks: TokenStream,
    /// The `impl Resource` of the resource bound to a parent record.
    pub(super) bound: Option<NestedImpl>,
}

/// The `impl Resource` of a nested resource bound to its parent record, `Nested`.
pub(crate) struct NestedImpl {
    pub target: TokenStream,
    pub slug: TokenStream,
    pub schema: TokenStream,
    pub write_target: TokenStream,
    /// The methods of its `impl Resource` that the resource's own has too, as `parent_model`.
    pub methods: TokenStream,
}

/// The check that a nested resource's `navigation_badge` counts under one parent record: its badge
/// shows on the item of its list in the parent record's sub-navigation, so it takes the user and the
/// parent record, as `fn navigation_badge(user: &User, meetup: &Meetup) -> Option<Badge>`.
pub(super) fn check_nested_hooks(declaration: &Declaration) -> syn::Result<()> {
    let (Some(parent), Some(badge)) = (&declaration.args.parent, declaration.function("navigation_badge")) else {
        return Ok(());
    };
    if badge.sig.inputs.len() == 2 {
        return Ok(());
    }
    let parent = quote!(#parent).to_string().replace(' ', "");
    Err(syn::Error::new_spanned(
        &badge.sig.ident,
        format!(
            "a nested resource's badge shows on its parent record's sub-navigation, so its `navigation_badge` takes \
             the parent record too: `fn navigation_badge(user: &{}, parent: &<{parent} as ModelResource>::Model) -> \
             Option<Badge>`",
            declaration.user_name,
        ),
    ))
}

pub(super) fn nesting(args: &Args, context: &Context) -> Nesting {
    let Context {
        resource,
        model,
        user,
        labels,
        ..
    } = *context;
    let (Some(parent), Some(relation)) = (&args.parent, &args.parent_relationship) else {
        // A simple resource's list opens its create and edit modals.
        let (page_url, simple) = match args.simple {
            true => (quote!(simple_url), quote!(true)),
            false => (quote!(url), quote!(false)),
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

                impl #resource {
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

                impl #resource {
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

                /// The URL of the create page, starting the fields that `fill` sets with its values, as in
                /// `CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))`. The page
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
                pub fn action_url<A: ::halogen::Action<Self>>(key: &RouteKey) -> ::laravel::Result<::std::string::String> {
                    ::core::result::Result::Ok(::halogen::macro_support::action_url(
                        ::halogen::ResourcePage::<RouteKey>::Index.url::<#user, ::halogen::Admin>(&#labels.slug)?,
                        A::NAME,
                        key,
                    ))
                }
            },
            record_urls: quote! {
                fn index_url() -> ::laravel::Result<::std::string::String> {
                    ::halogen::macro_support::current_url::<#user, RouteKey>(
                        ::halogen::ResourcePage::Index,
                        #registration_slug,
                        #simple,
                    )
                }

                fn record_url(
                    record: &ResourceModel,
                    page: ::halogen::macro_support::RecordPage,
                ) -> ::laravel::Result<::std::string::String> {
                    let key = ::halogen::macro_support::parse_key::<RouteKey>(&route_key(&to_json(record)?)?)?;
                    let page = match page {
                        ::halogen::macro_support::RecordPage::Edit => ::halogen::ResourcePage::Edit(&key),
                        ::halogen::macro_support::RecordPage::View => ::halogen::ResourcePage::View(&key),
                    };
                    ::halogen::macro_support::current_url::<#user, RouteKey>(page, #registration_slug, #simple)
                }
            },
            resource_methods: TokenStream::new(),
            boot_checks: TokenStream::new(),
            bound: None,
        };
    };
    let parent_model = quote_spanned!(parent.span()=> <#parent as ::halogen::ModelResource>::Model);
    let parent_model_method = quote! {
        fn parent_model(&self) -> ::core::option::Option<::core::any::TypeId> {
            ::core::option::Option::Some(::core::any::TypeId::of::<ParentModel>())
        }
    };
    Nesting {
        scope_items: quote! {
            type ParentModel = #parent_model;
            type ParentKey = <ParentModel as ::laravel::routing::RouteModel>::Key;

            impl ::halogen::NestedResource for #resource {
                type Parent = #parent;
            }

            /// A nested resource reaches the records of its `query` that belong to the parent record
            /// that binds it, and none while no record binds it.
            #[derive(Clone, Copy, Default)]
            struct Scope<'a>(::core::option::Option<&'a ParentModel>);

            impl #resource {
                fn current_scope(&self) -> Scope<'_> {
                    Scope(::core::option::Option::None)
                }
            }

            /// The resource bound to a record of its parent's, whose records it reaches, under the
            /// parent record's path.
            struct Nested {
                resource: ::std::sync::Arc<#resource>,
                parent: ParentModel,
                slug: ::std::string::String,
                breadcrumbs: ::std::vec::Vec<::halogen::schema::Breadcrumb>,
            }

            impl ::core::ops::Deref for Nested {
                type Target = #resource;

                fn deref(&self) -> &#resource {
                    &self.resource
                }
            }

            impl Nested {
                fn current_scope(&self) -> Scope<'_> {
                    Scope(::core::option::Option::Some(&self.parent))
                }
            }

            /// The records that the user, or a guest with `None`, may reach through the resource, under
            /// its parent record.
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
                match scope.0 {
                    ::core::option::Option::Some(parent) => {
                        let key = <ParentModel as ::laravel::model::Model>::META.key;
                        query.filter(::laravel::model::Relation::exists_where(
                            ResourceModel::#relation,
                            key.eq(::core::clone::Clone::clone(key.get(parent))),
                        ))
                    }
                    ::core::option::Option::None => reaches_nothing(query),
                }
            }

            /// The URL of `page` of `record` under the parent record whose route key is `parent`.
            fn nested_record_url(
                record: &ResourceModel,
                parent: &str,
                page: ::halogen::macro_support::RecordPage,
            ) -> ::laravel::Result<::std::string::String> {
                let labels = #labels;
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                let key = route_key(&to_json(record)?)?;
                let page = match page {
                    ::halogen::macro_support::RecordPage::Edit => ::halogen::ResourcePage::Edit(key.as_str()),
                    ::halogen::macro_support::RecordPage::View => ::halogen::ResourcePage::View(key.as_str()),
                };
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
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                ::core::result::Result::Ok(page.nested_url(&index, parent, &#labels.slug))
            }
        },
        record_urls: quote! {
            /// The list under the parent record that binds the resource in the current request.
            fn index_url() -> ::laravel::Result<::std::string::String> {
                let labels = #labels;
                let parent = ::halogen::macro_support::nested_parent(&labels.slug)?;
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                ::core::result::Result::Ok(
                    ::halogen::ResourcePage::<RouteKey>::Index.nested_url(&index, parent.as_str(), &labels.slug),
                )
            }

            /// The record's page under the parent record that binds the resource in the current request.
            fn record_url(
                record: &ResourceModel,
                page: ::halogen::macro_support::RecordPage,
            ) -> ::laravel::Result<::std::string::String> {
                let parent = ::halogen::macro_support::nested_parent(&(#labels).slug)?;
                nested_record_url(record, parent.as_str(), page)
            }
        },
        resource_methods: quote! {
            #parent_model_method

            fn nest(
                self: ::std::sync::Arc<Self>,
                parent: ::halogen::ParentRecord,
            ) -> ::laravel::Result<::std::sync::Arc<dyn ::halogen::Resource<#user>>> {
                let slug = ::std::format!("{}/{}", parent.path, self.labels.slug);
                ::core::result::Result::Ok(::std::sync::Arc::new(Nested {
                    parent: parent.record.downcast()?,
                    resource: self,
                    slug,
                    breadcrumbs: parent.breadcrumbs,
                }))
            }
        },
        boot_checks: quote! {
            problems.extend(::halogen::macro_support::nested_problems(
                ::core::stringify!(#resource),
                &(#labels).slug,
            ));
            // The panel binds a parent from a resource of its own, so a nested resource nests one level deep.
            let parent = <#parent as ::core::default::Default>::default();
            if ::halogen::ResourceIdentity::<#user>::parent_model(&parent).is_some() {
                problems.push(::std::format!(
                    "{} nests under {}, which is nested itself: nest it under a resource of its own",
                    ::core::stringify!(#resource),
                    ::core::stringify!(#parent),
                ));
            }
        },
        bound: Some(NestedImpl {
            target: quote!(Nested),
            slug: quote!(&self.slug),
            schema: quote!({
                let mut schema = resource_schema(self);
                schema.slug = ::core::clone::Clone::clone(&self.slug);
                schema.breadcrumbs = ::core::clone::Clone::clone(&self.breadcrumbs);
                schema
            }),
            write_target: quote!(Nested),
            methods: parent_model_method,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    fn agenda_item(extra: TokenStream, test: impl FnOnce(&Declaration)) {
        declared(
            quote!(
                model = AgendaItem,
                policy = AgendaItemPolicy,
                parent = MeetupResource,
                parent_relationship = AgendaItem::meetup
            ),
            quote!(impl AgendaItemResource { #extra }),
            test,
        );
    }

    #[test]
    fn a_nested_resource_takes_every_hook() {
        let hooks = quote!(
            fn export(export: ExportAction<AgendaItem>) -> ExportAction<AgendaItem> {
                export
            }

            fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
                actions
            }

            fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
                widgets
            }

            fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
                pages
            }
        );
        agenda_item(hooks, |declaration| assert!(check_nested_hooks(declaration).is_ok()));
    }

    #[test]
    fn a_nested_resources_badge_takes_its_parent_record() {
        let two = quote!(
            async fn navigation_badge(user: &User, meetup: &Meetup) -> laravel::Result<Option<Badge>> {
                Ok(None)
            }
        );
        agenda_item(two, |declaration| assert!(check_nested_hooks(declaration).is_ok()));
        let one = quote!(
            fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
                Ok(None)
            }
        );
        agenda_item(one, |declaration| {
            let error = check_nested_hooks(declaration).unwrap_err().to_string();
            assert!(
                error.ends_with(
                    "`fn navigation_badge(user: &User, parent: &<MeetupResource as ModelResource>::Model) -> \
                     Option<Badge>`"
                ),
                "{error}"
            );
        });
    }

    #[test]
    fn a_nested_resource_refuses_a_parent_that_is_nested_itself() {
        let expanded = crate::resource::expand(
            quote!(
                model = AgendaItem,
                policy = AgendaItemPolicy,
                parent = MeetupResource,
                parent_relationship = AgendaItem::meetup
            ),
            quote!(
                impl AgendaItemResource {
                    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
                        form
                    }

                    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
                        table
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(expanded.contains("which is nested itself"), "{expanded}");
    }
}
