//! What a resource's own pages show beside its records: the widgets, the record's sub-navigation and
//! title, the pages' headings, and the modals, uploads and runs of the actions in the pages' headers
//! and the list's rows. A relation manager's tab has no pages of its own, so it opens its rows'
//! modals alone.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

/// `own_title`, the title that the resource's `record_title` gives a record, which none gives
/// without one, and `record_states`, what a list's row carries beside the record's attributes: the
/// values of the table's computed columns, and the record's own title under `RECORD_TITLE`. The hook
/// reads the record as it is, so it is neither `async` nor a relation manager's, whose records are the
/// related model's resource's.
pub(super) fn record_titles(declaration: &Declaration) -> syn::Result<TokenStream> {
    let Declaration {
        resource,
        model_name,
        manager,
        ..
    } = *declaration;
    let own_title = match declaration.function("record_title") {
        Some(hook) if manager.is_some() => {
            return Err(syn::Error::new_spanned(
                &hook.sig.ident,
                "a relation manager's records take their titles from the related model's resource: declare \
                 `record_title` there",
            ));
        }
        Some(hook) if hook.sig.asyncness.is_some() => {
            return Err(syn::Error::new_spanned(
                hook.sig.asyncness,
                format!(
                    "`record_title` names the record from what it holds, so it isn't `async`: \
                     `fn record_title(record: &{model_name}) -> String`"
                ),
            ));
        }
        Some(hook) => {
            let name = &hook.sig.ident;
            quote!(::core::option::Option::Some(#resource::#name(record)))
        }
        None => quote!({
            let _ = record;
            ::core::option::Option::None
        }),
    };
    Ok(quote! {
        /// The title that the resource's `record_title` gives `record`, which its pages' records carry.
        fn own_title(record: &ResourceModel) -> ::core::option::Option<::std::string::String> {
            #own_title
        }

        /// What the list's row of `model` carries beside its attributes: the values of the table's
        /// computed columns, as `lazy` says, and the record's own title.
        fn record_states(
            table: &::halogen::table::Table<ResourceModel>,
            model: &ResourceModel,
            lazy: ::halogen::table::LazyStates,
        ) -> Map<::std::string::String, Value> {
            let mut states = table.computed_states(model, lazy);
            if let ::core::option::Option::Some(title) = own_title(model) {
                states.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
            }
            states
        }
    })
}

/// The `page_heading` and `has_record_headings` of a resource with a `page_heading` hook, which takes
/// the page, with the record of the edit and View pages, and the user, and the registration's
/// configuration third when the resource has one. The hook may be `async`, to query the database.
/// A hook that takes a `RecordLessPage` words the list and the create page alone, so the edit and
/// View pages keep their default heading and load no record for it.
fn page_heading(declaration: &Declaration) -> syn::Result<TokenStream> {
    let Declaration {
        args,
        resource,
        model_name,
        manager,
        ..
    } = *declaration;
    let Some(hook) = declaration.function("page_heading") else {
        return Ok(TokenStream::new());
    };
    if manager.is_some() {
        return Err(syn::Error::new_spanned(
            &hook.sig.ident,
            "a relation manager has no pages of its own, so it has no `page_heading`: declare it in the related \
             model's resource",
        ));
    }
    let configuration = match (hook.sig.inputs.len(), &args.configuration) {
        (3, Some(_)) => quote!(, &self.configuration),
        (3, None) => {
            return Err(syn::Error::new_spanned(
                &hook.sig.inputs,
                format!(
                    "`page_heading` takes the resource's configuration third, which needs \
                     `#[halogen::resource(.., configuration = Shelf)]`: \
                     `fn page_heading(page: HeadingPage<'_, {model_name}>, user: &User, shelf: &Shelf) -> \
                     laravel::Result<PageHeading>`"
                ),
            ));
        }
        _ => TokenStream::new(),
    };
    let name = &hook.sig.ident;
    let call = quote!(#resource::#name(page, user #configuration));
    let call = match hook.sig.asyncness {
        Some(_) => quote!(#call.await),
        None => call,
    };
    let user = declaration.user;
    if takes_record_less_page(hook) {
        return Ok(quote! {
            fn page_heading<'a>(
                &'a self,
                user: &'a #user,
                page: ::halogen::HeadingPage<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading> {
                ::std::boxed::Box::pin(async move {
                    let page = match page {
                        ::halogen::HeadingPage::Index => ::halogen::RecordLessPage::Index,
                        ::halogen::HeadingPage::Create => ::halogen::RecordLessPage::Create,
                        ::halogen::HeadingPage::Edit(_) | ::halogen::HeadingPage::View(_) => {
                            return ::core::result::Result::Ok(::core::default::Default::default());
                        }
                    };
                    #call
                })
            }
        });
    }
    Ok(quote! {
        fn page_heading<'a>(
            &'a self,
            user: &'a #user,
            page: ::halogen::HeadingPage<'a>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading> {
            ::std::boxed::Box::pin(async move {
                let downcast = |record: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync)| {
                    record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))
                };
                let page: ::halogen::HeadingPage<'a, ResourceModel> = match page {
                    ::halogen::HeadingPage::Index => ::halogen::HeadingPage::Index,
                    ::halogen::HeadingPage::Create => ::halogen::HeadingPage::Create,
                    ::halogen::HeadingPage::Edit(record) => ::halogen::HeadingPage::Edit(downcast(record)?),
                    ::halogen::HeadingPage::View(record) => ::halogen::HeadingPage::View(downcast(record)?),
                };
                #call
            })
        }

        fn has_record_headings(&self) -> bool {
            true
        }
    })
}

/// Whether `hook`'s first argument is a `RecordLessPage`, the list or the create page alone.
fn takes_record_less_page(hook: &syn::ImplItemFn) -> bool {
    let Some(syn::FnArg::Typed(page)) = hook.sig.inputs.first() else {
        return false;
    };
    match &*page.ty {
        syn::Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "RecordLessPage"),
        _ => false,
    }
}

/// The `Resource` methods of the pages' parts, with `title_column` the column of the record's title.
pub(super) fn page_methods(declaration: &Declaration, title_column: &TokenStream) -> syn::Result<TokenStream> {
    let user = declaration.user;
    let page_heading = page_heading(declaration)?;
    Ok(match declaration.manager {
        None => quote! {
            #page_heading

            fn header_widgets(&self) -> &[::halogen::widgets::WidgetConfiguration<#user>] {
                &self.header_widgets
            }

            fn footer_widgets(&self) -> &[::halogen::widgets::WidgetConfiguration<#user>] {
                &self.footer_widgets
            }

            fn sub_navigation(&self) -> &[::halogen::SubNavigationPage<#user>] {
                &self.sub_navigation
            }

            fn record_title(
                &self,
                record: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ) -> ::laravel::Result<::std::string::String> {
                let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
                if let ::core::option::Option::Some(title) = own_title(record) {
                    return ::core::result::Result::Ok(title);
                }
                let record = to_json(record)?;
                let title = #title_column.unwrap_or(<ResourceModel as ::laravel::model::Model>::META.route_key);
                ::core::result::Result::Ok(::halogen::macro_support::option_text(&record[title]).unwrap_or_default())
            }

            fn record_key(
                &self,
                record: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ) -> ::laravel::Result<Value> {
                let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                ::core::result::Result::Ok(to_json(record)?.get(key).cloned().unwrap_or_default())
            }

            fn action_modal<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                action: &'a str,
                input: ::core::option::Option<Map<String, Value>>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::ActionModal> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    // The rows' actions, or else the edit or View page's header actions.
                    let first = action.split('.').next().unwrap_or_default();
                    let actions = [&self.record_actions, &self.edit_actions, &self.view_actions]
                        .into_iter()
                        .find(|actions| actions.find(first).is_ok())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    let relationships = ::halogen::action::Relationships::new(self, related);
                    actions.modal(user, &record, &to_json(&record)?, action, input, &relationships).await
                })
            }

            fn action_upload<'a>(
                &'a self,
                user: &'a #user,
                key: ::core::option::Option<&'a str>,
                action: &'a str,
                path: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::form::FileRules> {
                ::std::boxed::Box::pin(async move {
                    let ::core::option::Option::Some(key) = key else {
                        let headers = [&self.index_actions, &self.create_actions, &self.edit_actions, &self.view_actions];
                        let found = match headers.into_iter().find_map(|actions| actions.find_record_less(action).ok()) {
                            ::core::option::Option::Some(found) => found,
                            ::core::option::Option::None => self.toolbar_actions.find_record_less(action)?,
                        };
                        return found.upload_rules(user, path).await;
                    };
                    let scope = self.current_scope();
                    // As a run finds it: the rows' actions, or else the edit or View page's header actions.
                    let first = action.split('.').next().unwrap_or_default();
                    let actions = [&self.record_actions, &self.edit_actions, &self.view_actions]
                        .into_iter()
                        .find(|actions| actions.find(first).is_ok())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    actions.upload(user, &record, action, path).await
                })
            }

            fn page_header_for<'a>(
                &'a self,
                user: &'a #user,
                page: ::halogen::macro_support::RecordLessPage,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::PageHeader> {
                ::std::boxed::Box::pin(async move {
                    let actions = match page {
                        ::halogen::macro_support::RecordLessPage::Index => &self.index_actions,
                        ::halogen::macro_support::RecordLessPage::Create => &self.create_actions,
                    };
                    let mut states = actions.record_less_states(user).await?;
                    // The list's states hold its toolbar's too, which run on no record.
                    if page == ::halogen::macro_support::RecordLessPage::Index {
                        states.extend(self.toolbar_actions.record_less_states(user).await?);
                    }
                    // The export and the import show to the users whom the policy lets use them.
                    for (ability, name) in [
                        (::halogen::ResourceAbility::Export, ::halogen::schema::BuiltinActionName::Export),
                        (::halogen::ResourceAbility::Import, ::halogen::schema::BuiltinActionName::Import),
                    ] {
                        if states.contains_key(name.as_str()) && !::halogen::ResourceAuthorization::<#user>::can(self, user, ability).await? {
                            states.remove(name.as_str());
                        }
                    }
                    ::core::result::Result::Ok(::halogen::macro_support::PageHeader {
                        actions: actions.to_schema_for(user).await?,
                        states,
                    })
                })
            }

            fn page_headers(&self) -> ::halogen::macro_support::PageHeaders {
                ::halogen::macro_support::PageHeaders {
                    index: self.index_actions.to_schema(),
                    create: self.create_actions.to_schema(),
                    edit: self.edit_actions.to_schema(),
                    view: self.view_actions.to_schema(),
                }
            }

            fn offers_impersonation(&self) -> bool {
                ::halogen::macro_support::offers_impersonation(&[
                    &self.record_actions,
                    &self.edit_actions,
                    &self.view_actions,
                ])
            }

            fn run_record_less_action<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
                input: Map<String, Value>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ActionResult> {
                ::std::boxed::Box::pin(async move {
                    let headers = [&self.index_actions, &self.create_actions, &self.edit_actions, &self.view_actions];
                    let action = match headers.into_iter().find_map(|actions| actions.find_record_less(action).ok()) {
                        ::core::option::Option::Some(action) => action,
                        ::core::option::Option::None => self.toolbar_actions.find_record_less(action)?,
                    };
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), action.name());
                    trace.authorize(action.authorize(user)).await?;
                    action.throttle(user, &self.labels.slug).await?;
                    let relationships = ::halogen::action::Relationships::new(self, related).for_action(action.name());
                    trace.write(action.run(user, input, &relationships)).await
                })
            }
        },
        // A manager's rows open their modals on the related records that it reaches, as a resource's
        // rows do on its own; a host action that changes the record needs the related policy's
        // `update` on it too.
        Some(_) => quote! {
            fn action_modal<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                action: &'a str,
                input: ::core::option::Option<Map<String, Value>>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::ActionModal> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let first = action.split('.').next().unwrap_or_default();
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    if ::halogen::relation_manager::needs_update(first) {
                        allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    }
                    let relationships = ::halogen::action::Relationships::new(self, related);
                    self.record_actions.modal(user, &record, &to_json(&record)?, action, input, &relationships).await
                })
            }
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resources_pages_run_their_header_actions_and_show_widgets() {
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let code = page_methods(declaration, &quote!(None)).unwrap().to_string();
                for method in [
                    "fn header_widgets",
                    "fn record_title",
                    "fn action_upload",
                    "fn run_record_less_action",
                ] {
                    assert!(code.contains(method), "{method} in {code}");
                }
                assert!(!code.contains("fn page_heading"), "{code}");
            },
        );
    }

    #[test]
    fn a_records_title_comes_from_the_resources_record_title() {
        let hook = quote!(
            impl CommentResource {
                fn record_title(comment: &Comment) -> String {
                    comment.author_name.clone()
                }
            }
        );
        declared(quote!(model = Comment, policy = CommentPolicy), hook, |declaration| {
            let code = record_titles(declaration).unwrap().to_string();
            assert!(
                code.contains("Some (CommentResource :: record_title (record))"),
                "{code}"
            );
            assert!(code.contains(":: halogen :: schema :: RECORD_TITLE"), "{code}");
        });
        let hook = quote!(
            impl CommentResource {
                async fn record_title(comment: &Comment) -> String {
                    comment.author_name.clone()
                }
            }
        );
        declared(quote!(model = Comment, policy = CommentPolicy), hook, |declaration| {
            let error = record_titles(declaration).unwrap_err().to_string();
            assert!(
                error.starts_with("`record_title` names the record from what it holds"),
                "{error}"
            );
        });
    }

    #[test]
    fn a_page_heading_over_the_list_and_the_create_page_loads_no_record() {
        let hook = quote!(
            impl PostResource {
                fn page_heading(page: RecordLessPage, user: &User, shelf: &Shelf) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        let args = quote!(model = Post, policy = PostPolicy, configuration = Shelf);
        declared(args, hook, |declaration| {
            let code = page_methods(declaration, &quote!(None)).unwrap().to_string();
            assert!(
                code.contains(":: halogen :: HeadingPage :: Index => :: halogen :: RecordLessPage :: Index"),
                "{code}"
            );
            assert!(
                code.contains(
                    ":: halogen :: HeadingPage :: Edit (_) | :: halogen :: HeadingPage :: View (_) => { return :: \
                     core :: result :: Result :: Ok (:: core :: default :: Default :: default ()) ; }"
                ),
                "{code}"
            );
            assert!(
                code.contains("PostResource :: page_heading (page , user , & self . configuration)"),
                "{code}"
            );
            // The title and key methods downcast their own records independently of the heading.
            let heading = page_heading(declaration).unwrap().to_string();
            assert!(code.contains(&heading), "{code}");
            assert!(!heading.contains("downcast"), "{heading}");
            assert!(!code.contains("has_record_headings"), "{code}");
        });
    }

    #[test]
    fn a_page_heading_reads_the_record_and_the_configuration() {
        let hook = quote!(
            impl PostResource {
                async fn page_heading(page: HeadingPage<'_, Post>, user: &User, shelf: &Shelf) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        let args = quote!(model = Post, policy = PostPolicy, configuration = Shelf);
        declared(args, hook.clone(), |declaration| {
            let code = page_methods(declaration, &quote!(None)).unwrap().to_string();
            assert!(
                code.contains("PostResource :: page_heading (page , user , & self . configuration) . await"),
                "{code}"
            );
            let heading = page_heading(declaration).unwrap().to_string();
            assert!(heading.contains("downcast_ref :: < ResourceModel >"), "{heading}");
            assert!(
                code.contains("fn has_record_headings (& self) -> bool { true }"),
                "{code}"
            );
        });
        declared(quote!(model = Post, policy = PostPolicy), hook, |declaration| {
            let error = page_methods(declaration, &quote!(None)).unwrap_err().to_string();
            assert!(
                error.starts_with("`page_heading` takes the resource's configuration third"),
                "{error}"
            );
        });
    }
}
