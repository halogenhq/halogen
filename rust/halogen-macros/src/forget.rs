use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::Path;

/// The `forget_user` of a store, whose `rows` each answer how many rows of the key `user` they deleted or cleared.
pub(crate) fn forget_user(user: &Path, rows: &[TokenStream]) -> TokenStream {
    quote! {
        async fn forget_user(
            user: &::halogen::json::Value,
        ) -> ::laravel::Result<::core::option::Option<u64>> {
            let user: <#user as ::laravel::model::Model>::Key = ::halogen::macro_support::user_key(user)?;
            let mut rows: u64 = 0;
            #(rows += #rows;)*
            ::core::result::Result::Ok(::core::option::Option::Some(rows))
        }
    }
}

/// Deletes the rows of `model` whose `user_id` is the key.
pub(crate) fn delete(model: &impl ToTokens) -> TokenStream {
    quote! {
        #model::query()
            .filter(#model::user_id.eq(::core::clone::Clone::clone(&user)))
            .delete()
            .await?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_forgets_the_rows_of_the_users_key() {
        let user = syn::parse_quote!(User);
        let model: syn::Ident = syn::parse_quote!(SavedView);
        let tokens = forget_user(&user, &[delete(&model)]).to_string();
        assert!(tokens.contains("macro_support :: user_key (user)"), "{tokens}");
        assert!(
            tokens.contains("SavedView :: query () . filter (SavedView :: user_id . eq"),
            "{tokens}"
        );
    }
}
