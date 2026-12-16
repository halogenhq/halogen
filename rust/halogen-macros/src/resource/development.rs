use proc_macro2::TokenStream;
use quote::quote;

use super::columns::title_name;
use super::doctor::policy_methods;
use crate::args::Args;

pub(super) fn methods(args: &Args, user: &syn::Path) -> TokenStream {
    let title = title_name(args.record_title_attribute.as_ref());
    let users = users(user);
    quote! {
        fn model_name(&self) -> &'static str {
            <ResourceModel as ::laravel::model::Model>::META.name
        }

        fn policy(&self) -> ::std::vec::Vec<(&'static str, ::std::string::String)> {
            ::halogen::macro_support::policy_methods(&::halogen::ResourceAuthorization::<#user>::abilities(self))
        }

        fn declaration(&self) -> ::halogen::macro_support::ResourceDeclaration {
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
            ::halogen::macro_support::resource_declaration(&self.form, &self.table, self.infolist.as_ref(), actions, #title)
        }

        fn find_user<'a>(
            &'a self,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<#user>> {
            #users
        }
    }
}

pub(crate) fn store_methods(policy: &syn::Path, user: &syn::Path) -> TokenStream {
    let [view_any, view, create, update, delete] = policy_methods(policy, user);
    let users = users(user);
    quote! {
        fn policy_methods() -> ::std::vec::Vec<(&'static str, ::std::string::String)> {
            ::std::vec![#view_any, #create, #view, #update, #delete]
        }

        fn user_by_key(key: &str) -> ::halogen::macro_support::BoxFuture<'_, ::core::option::Option<#user>> {
            #users
        }
    }
}

// The framework finds no user by its key (U18), and the panel's user may be no model.
fn users(user: &syn::Path) -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use ::halogen::macro_support::{ModelUsers as _, OtherUsers as _};
        (&::halogen::macro_support::Users::<#user>::new()).find(key)
    }
}
