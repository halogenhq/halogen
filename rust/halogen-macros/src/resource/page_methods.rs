//! What a resource's own pages show beside its records: the widgets, the record's sub-navigation and
//! title, the pages' headings, and the modals, uploads and runs of the actions in the pages' headers
//! and the list's rows. A relation manager's tab has no pages of its own, so it opens its rows'
//! modals alone.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

/// `own_title`, the title that the resource's `record_title` gives a record, which none gives
/// without one, and `record_states`, what a list's row carries beside the record's attributes: the
/// values of the table's computed columns, and the record's own title under `RECORD_TITLE`. A
/// relation manager's records take theirs from the related model's resource, and its trait has no
/// `record_title`.
pub(super) fn record_titles(declaration: &Declaration) -> syn::Result<TokenStream> {
    let own_title = match declaration
        .function("record_title")
        .filter(|_| declaration.manager.is_none())
    {
        Some(hook) => {
            let call = declaration.call(hook);
            quote!(::core::option::Option::Some(#call(record)))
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

/// The `page_heading` and `has_record_headings` of a resource with a `page_heading` or a
/// `record_heading` hook, which take the page and the user, and the registration's configuration, or
/// `()` without one. `page_heading` words the list and the create page alone, so the edit and View
/// pages keep their default heading and load no record for it; `record_heading` words each page,
/// the edit and View pages with their record.
fn page_heading(declaration: &Declaration) -> syn::Result<TokenStream> {
    if declaration.manager.is_some() {
        return Ok(TokenStream::new());
    }
    let configuration = match &declaration.args.configuration {
        Some(_) => quote!(&self.configuration),
        None => quote!(&()),
    };
    let user = declaration.user;
    let (page_heading, record_heading) = (
        declaration.function("page_heading"),
        declaration.function("record_heading"),
    );
    match (page_heading, record_heading) {
        (Some(_), Some(hook)) => Err(syn::Error::new_spanned(
            &hook.sig.ident,
            "`record_heading` words every page of the resource, the list and the create page too: remove \
             `page_heading`",
        )),
        (None, None) => Ok(TokenStream::new()),
        (Some(hook), None) => {
            let call = declaration.call(hook);
            Ok(quote! {
                fn page_heading<'a>(
                    &'a self,
                    user: &'a #user,
                    page: ::halogen::ResourcePage<'a, ::halogen::ErasedRecord<'a>>,
                ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading> {
                    ::std::boxed::Box::pin(async move {
                        let page = match page {
                            ::halogen::ResourcePage::Index => ::halogen::RecordLessPage::Index,
                            ::halogen::ResourcePage::Create => ::halogen::RecordLessPage::Create,
                            ::halogen::ResourcePage::Edit(_) | ::halogen::ResourcePage::View(_) => {
                                return ::core::result::Result::Ok(::core::default::Default::default());
                            }
                        };
                        #call(page, user, #configuration).await
                    })
                }
            })
        }
        (None, Some(hook)) => {
            let call = declaration.call(hook);
            Ok(quote! {
                fn page_heading<'a>(
                    &'a self,
                    user: &'a #user,
                    page: ::halogen::ResourcePage<'a, ::halogen::ErasedRecord<'a>>,
                ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading> {
                    ::std::boxed::Box::pin(async move {
                        let page: ::halogen::ResourcePage<'a, ResourceModel> =
                            page.try_map(::halogen::ErasedRecord::downcast_ref::<ResourceModel>)?;
                        #call(page, user, #configuration).await
                    })
                }

                fn has_record_headings(&self) -> bool {
                    true
                }
            })
        }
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
                record: &::halogen::ErasedRecord<'_>,
            ) -> ::laravel::Result<::std::string::String> {
                let record = record.downcast_ref::<ResourceModel>()?;
                if let ::core::option::Option::Some(title) = own_title(record) {
                    return ::core::result::Result::Ok(title);
                }
                let record = to_json(record)?;
                let title = #title_column.unwrap_or(<ResourceModel as ::laravel::model::Model>::META.route_key);
                ::core::result::Result::Ok(::halogen::macro_support::option_text(&record[title]).unwrap_or_default())
            }

            fn record_key(
                &self,
                record: &::halogen::ErasedRecord<'_>,
            ) -> ::laravel::Result<Value> {
                let record = record.downcast_ref::<ResourceModel>()?;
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
    fn a_resource_words_its_pages_with_one_heading_hook() {
        let hooks = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn page_heading(page: RecordLessPage, user: &User, _: &()) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }

                async fn record_heading(
                    page: ResourcePage<'_, Post>,
                    user: &User,
                    _: &(),
                ) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let error = page_methods(declaration, &quote!(None)).unwrap_err().to_string();
            assert!(error.starts_with("`record_heading` words every page"), "{error}");
        });
        let record = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn record_heading(
                    page: ResourcePage<'_, Post>,
                    user: &User,
                    _: &(),
                ) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), record, |declaration| {
            let tokens = page_methods(declaration, &quote!(None)).unwrap().to_string();
            assert!(tokens.contains("fn has_record_headings"), "{tokens}");
            assert!(
                tokens
                    .contains("< PostResource as :: halogen :: ResourceHooks > :: record_heading (page , user , & ())"),
                "{tokens}"
            );
        });
    }
}
