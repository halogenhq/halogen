use proc_macro2::TokenStream;
use quote::quote;

use super::doctor::policy_methods;

/// The typed resource's `find_user`, which the development server signs in as.
pub(super) fn find_user(user: &syn::Path) -> TokenStream {
    let users = users(user);
    quote! {
        fn find_user<'a>(
            &'a self,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<#user>> {
            #users
        }
    }
}

pub(crate) fn store_methods(policy: &syn::Path, user: &syn::Path) -> TokenStream {
    let [view_any, view, create, update, delete] =
        policy_methods(policy, &quote!(declares_view(::core::marker::PhantomData::<#user>)));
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
