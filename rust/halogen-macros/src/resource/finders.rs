use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

pub(super) fn finders(creates_itself: &impl ToTokens, user: &impl ToTokens) -> TokenStream {
    quote! {
        fn to_json(record: &ResourceModel) -> ::laravel::Result<Value> {
            ::halogen::macro_support::record_json(record)
        }

        /// The route key of `record`, a record's attributes as its model serializes them.
        fn route_key(record: &Value) -> ::laravel::Result<::std::string::String> {
            ::halogen::macro_support::route_key::<ResourceModel>(record)
        }

        fn route_key_of(record: &ResourceModel) -> ::laravel::Result<::std::string::String> {
            ::halogen::macro_support::route_key_of(record)
        }

        /// The record that a URL names by its route key, which the schema advertises as
        /// `recordRouteKeyName`. A key that doesn't parse, or that no record of the user's
        /// scope has, is a `404`.
        async fn find<'u>(
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            key: &str,
            scope: Scope<'_>,
        ) -> ::laravel::Result<ResourceModel> {
            let key = ::halogen::macro_support::parse_key::<RouteKey>(key)?;
            find_by_route_key(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))
        }

        /// The record of `find`, locked until the transaction ends. None when the key doesn't
        /// parse, or no record of the user's scope has it.
        async fn find_locked(
            user: &#user,
            key: &str,
            scope: Scope<'_>,
        ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
            let ::core::result::Result::Ok(key) = ::halogen::macro_support::parse_key::<RouteKey>(key) else {
                return ::core::result::Result::Ok(::core::option::Option::None);
            };
            first(by_route_key(user, key, scope).lock_for_update()).await
        }

        async fn find_by_route_key<'u>(
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            key: RouteKey,
            scope: Scope<'_>,
        ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
            first(by_route_key(user, key, scope)).await
        }

        /// The record of the user's scope whose route key is `key`.
        fn by_route_key<'u>(
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            key: RouteKey,
            scope: Scope<'_>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            scoped(user, scope).filter(model_facts().route_key_column().eq(key))
        }

        async fn first(
            query: ::laravel::db::Builder<ResourceModel>,
        ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
            ::halogen::macro_support::first_record(query).await
        }

        /// The columns that a create must set: none when the resource's `create_record` inserts.
        fn required() -> ::std::vec::Vec<&'static str> {
            if #creates_itself {
                return ::std::vec::Vec::new();
            }
            ::halogen::macro_support::required_columns::<ResourceModel>()
        }

        fn key_of(record: &ResourceModel) -> ::laravel::db::Value<'_> {
            ::halogen::macro_support::key_value(record)
        }
    }
}
