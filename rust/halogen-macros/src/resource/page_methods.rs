//! What a resource's own pages show beside its records: the widgets, the record's sub-navigation and
//! title, and the modals, uploads and runs of the actions in the pages' headers and the list's rows.
//! A relation manager's tab has no pages of its own, so it opens its rows' modals alone.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

/// The `Resource` methods of the pages' parts, with `title_column` the column of the record's title.
pub(super) fn page_methods(declaration: &Declaration, title_column: &TokenStream) -> TokenStream {
    let user = declaration.user;
    match declaration.manager {
        None => quote! {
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
    }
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
                let code = page_methods(declaration, &quote!(None)).to_string();
                for method in [
                    "fn header_widgets",
                    "fn record_title",
                    "fn action_upload",
                    "fn run_record_less_action",
                ] {
                    assert!(code.contains(method), "{method} in {code}");
                }
            },
        );
    }
}
