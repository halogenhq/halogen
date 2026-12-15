//! What a resource opens to the panel's MCP server and its HTTP API: its `fn mcp`, its reads unless
//! it declares one, and its `fn api`, nothing unless it declares one, each read once by the
//! constructor, with the boot check that every action, bulk action and relation manager that they
//! open is one that the resource has.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

/// The interfaces, each by its hook, which is also its module of `halogen`, and the type it returns.
const INTERFACES: [(&str, &str); 2] = [("mcp", "McpAccess"), ("api", "ApiAccess")];

/// The constructor's code that reads the hooks into `mcp` and `api`, whose trait defaults read the
/// records under the policies and open nothing to the API, and checks them against the action lists
/// and the relation managers, which it runs after.
pub(super) fn exposures(declaration: &Declaration) -> syn::Result<TokenStream> {
    let resource = declaration.resource;
    let mut code = TokenStream::new();
    for (hook, kind) in INTERFACES {
        let module = syn::Ident::new(hook, proc_macro2::Span::call_site());
        let kind = syn::Ident::new(kind, proc_macro2::Span::call_site());
        code.extend(quote! {
            let #module = <::halogen::Exposure as ::core::convert::From<::halogen::#module::#kind<Self>>>::from(
                <Self as ::halogen::ResourceHooks>::#module(),
            );
        });
    }
    code.extend(quote! {
        for (hook, exposure) in [("mcp", &mcp), ("api", &api)] {
            for name in exposure.actions() {
                let runs = [&record_actions, &index_actions, &create_actions, &edit_actions, &view_actions]
                    .into_iter()
                    .any(|actions| actions.find(name).is_ok() || actions.find_record_less(name).is_ok())
                    || toolbar_actions.find_record_less(name).is_ok();
                if !runs {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the action `{name}`, which the resource doesn't run: show it in \
                         `record_actions`, a page's header actions or `toolbar_actions`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
            let deletes = ::halogen::ai::AiAccess::allows(exposure, &::halogen::ai::Operation::Delete);
            let delete = <::halogen::action::DeleteAction as ::halogen::action::ActionName>::NAME;
            if deletes && ![&record_actions, &edit_actions, &view_actions].into_iter().any(|actions| actions.find(delete).is_ok()) {
                problems.push(::std::format!(
                    "{}'s `{hook}` opens deleting a record, which the resource doesn't run: show `DeleteAction` in \
                     `record_actions` or a record page's header actions",
                    ::core::stringify!(#resource),
                ));
            }
            for name in exposure.bulk_actions() {
                if toolbar_actions.find(name).is_err() {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the bulk action `{name}`, which the resource doesn't run: show it in \
                         `toolbar_actions`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
            for relation in exposure.relation_managers() {
                if !relation_managers.iter().any(|manager| manager.manager().relationship() == *relation) {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the relation manager of `{relation}`, which the resource doesn't have: \
                         list it in `relation_managers` or `record_sub_navigation`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        }
    });
    Ok(code)
}

/// The methods that hand out what the resource opens, and what a client outside the panel's pages
/// reads of it: its schema from the typed form, table and actions, and its records' attributes that
/// link to related records.
pub(super) fn methods(user: &syn::Path) -> TokenStream {
    quote! {
        fn mcp_access(&self) -> &::halogen::Exposure {
            &self.mcp
        }

        fn api_access(&self) -> &::halogen::Exposure {
            &self.api
        }

        fn exposed_schema<'a>(
            &'a self,
            user: &'a #user,
            exposure: &'a ::halogen::Exposure,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::ExposedSchema> {
            ::std::boxed::Box::pin(async move {
                let records = [
                    &self.record_actions,
                    &self.index_actions,
                    &self.create_actions,
                    &self.edit_actions,
                    &self.view_actions,
                ];
                let actions = ::halogen::macro_support::ExposedActions {
                    records: &records,
                    toolbar: &self.toolbar_actions,
                };
                ::halogen::macro_support::exposed_schema(&self.form, &self.table, actions, user, exposure).await
            })
        }

        fn record_attributes(
            &self,
            record: &::halogen::ErasedRecord<'_>,
            names: &[&str],
        ) -> ::laravel::Result<::halogen::json::Map<::std::string::String, Value>> {
            let record = record.downcast_ref::<ResourceModel>()?;
            let mut attributes = match to_json(record)? {
                Value::Object(attributes) => attributes,
                _ => ::halogen::json::Map::new(),
            };
            attributes.retain(|name, _| names.contains(&name.as_str()));
            ::core::result::Result::Ok(attributes)
        }
    }
}
