//! The policy's `view`, found as its `discuss` is: an inherent method of the policy resolves before a
//! trait's constant of the same name, so `Policy::view` is the policy's own method when it has one,
//! and else the constant that stands for `update`.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Path;

/// The items of a resource's expansion that pick the policy's `view` or `update` for the View page:
/// `PickView`, whose `pick` runs the one the policy has, `view_access`, which picks it, and
/// `declares_view`, whether the policy has its own, which a store's resource doesn't ask. `run`
/// checks the policy's `view`, `self`, on `record` for `user`.
pub(crate) fn view_items(policy: &Path, user: &TokenStream, run: &TokenStream) -> TokenStream {
    quote! {
        mod view_policy {
            #[derive(Clone, Copy)]
            pub struct UseUpdate;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait ViewDefaults {
                const view: UseUpdate = UseUpdate;
            }
        }

        impl view_policy::ViewDefaults for #policy {}

        /// The policy's `view`, or `update`, which stands for a missing one.
        #[allow(dead_code)]
        trait PickView<M> {
            fn is_declared(&self, user: ::core::marker::PhantomData<#user>) -> bool;

            fn pick<'a>(
                self,
                user: ::core::option::Option<&'a #user>,
                record: &'a ResourceModel,
                update: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A, M: 'static> PickView<(M,)> for A
        where
            A: for<'r> ::laravel::auth::Ability<#user, &'r ResourceModel, M> + 'static,
        {
            fn is_declared(&self, _: ::core::marker::PhantomData<#user>) -> bool {
                true
            }

            fn pick<'a>(
                self,
                user: ::core::option::Option<&'a #user>,
                record: &'a ResourceModel,
                update: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = update;
                #run
            }
        }

        impl PickView<view_policy::ByDefault> for view_policy::UseUpdate {
            fn is_declared(&self, _: ::core::marker::PhantomData<#user>) -> bool {
                false
            }

            fn pick<'a>(
                self,
                user: ::core::option::Option<&'a #user>,
                record: &'a ResourceModel,
                update: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = (user, record);
                update
            }
        }

        /// Whether the policy has a `view` of its own, which authorizes the View page in place of
        /// `update`. The `user` names the type that a resource generic over the host's user can't infer.
        #[allow(dead_code)]
        fn declares_view(user: ::core::marker::PhantomData<#user>) -> bool {
            use view_policy::ViewDefaults as _;
            PickView::is_declared(&#policy::view, user)
        }

        /// What the policy says of viewing `record`: its `view`, or else its `update`, which `update`
        /// runs.
        fn view_access<'a>(
            user: ::core::option::Option<&'a #user>,
            record: &'a ResourceModel,
            update: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            use view_policy::ViewDefaults as _;
            PickView::pick(#policy::view, user, record, update)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policys_view_comes_before_the_update_that_stands_for_it() {
        let policy: Path = syn::parse_quote!(PostPolicy);
        let tokens = view_items(&policy, &quote!(User), &quote!(check_record(self, user, record))).to_string();
        assert!(
            tokens.contains("impl view_policy :: ViewDefaults for PostPolicy { }"),
            "{tokens}"
        );
        assert!(
            tokens.contains("PickView :: is_declared (& PostPolicy :: view , user)"),
            "{tokens}"
        );
        assert!(
            tokens.contains("PickView :: pick (PostPolicy :: view , user , record , update)"),
            "{tokens}"
        );
    }
}
