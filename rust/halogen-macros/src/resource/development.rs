use proc_macro2::TokenStream;
use quote::quote;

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

pub(crate) fn store_methods(user: &syn::Path) -> TokenStream {
    let users = users(user);
    quote! {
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
