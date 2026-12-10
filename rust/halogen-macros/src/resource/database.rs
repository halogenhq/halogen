use proc_macro2::TokenStream;
use quote::quote;

/// The model's connection and the transaction that a write runs in, which halogen runs for the
/// model, under the names that the rest of the expansion calls.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_connection_and_the_transaction_are_the_models() {
        let code = database().to_string();
        assert!(code.contains("connection :: < ResourceModel > ()"), "{code}");
        assert!(
            code.contains("transaction :: < ResourceModel , T > (enabled , write)"),
            "{code}"
        );
    }
}
