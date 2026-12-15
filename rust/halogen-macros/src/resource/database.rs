use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn database() -> TokenStream {
    quote! {
        use ::halogen::macro_support::{is_null, settle};

        fn connection() -> ::laravel::Result<::laravel::db::Connection> {
            ::halogen::macro_support::connection::<ResourceModel>()
        }

        async fn transaction<T>(
            enabled: bool,
            write: impl AsyncFnOnce() -> ::laravel::Result<T>,
        ) -> ::laravel::Result<T> {
            ::halogen::macro_support::transaction::<ResourceModel, T>(enabled, write).await
        }
    }
}
