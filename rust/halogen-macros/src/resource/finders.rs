use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// The finders of the resource's records: by key, by route key and in the user's scope.
pub(super) fn finders(creates_itself: &impl ToTokens, user: &impl ToTokens) -> TokenStream {
    quote! {
        fn to_json(record: &ResourceModel) -> ::laravel::Result<Value> {
            ::core::result::Result::Ok(::halogen::macro_support::to_wire(::halogen::json::to_value(record)?))
        }

        /// The records' route keys, as URLs and a bulk action's selection name them.
        fn route_keys(
            records: ::std::vec::Vec<ResourceModel>,
        ) -> ::laravel::Result<::std::vec::Vec<::std::string::String>> {
            records.iter().map(|record| route_key(&to_json(record)?)).collect()
        }

        fn route_key(record: &Value) -> ::laravel::Result<::std::string::String> {
            ::halogen::macro_support::route_key::<ResourceModel>(record)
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

        async fn find_by_key(
            user: &#user,
            key: <ResourceModel as ::laravel::model::Model>::Key,
            scope: Scope<'_>,
        ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
            scoped(user, scope).find(key).await
        }

        /// The page of `builder`'s records that `options` asks for, with their total. Its signature
        /// names `ResourceModel`, so a struct that isn't a model gives one error rather than many.
        async fn offered_page(
            builder: &::laravel::db::Builder<ResourceModel>,
            options: &::halogen::macro_support::RecordOptions,
        ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
            builder.paginate(options.limit()).page(options.page()).await
        }

        /// The records of the user's scope that a relationship offers: as its `modify_query` narrows
        /// them, without the record being edited when it ignores it.
        fn offered(
            user: &#user,
            scope: Scope<'_>,
            options: &::halogen::macro_support::RecordOptions,
        ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
            let mut builder = untrashed(scoped(user, scope));
            if let ::core::option::Option::Some(key) =
                options.except().and_then(|key| ::halogen::macro_support::parse_key::<RouteKey>(key).ok())
            {
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                builder = builder.filter(column(route_key).ne(key));
            }
            options.modify_query(builder, user)
        }

        /// The records as the options of a relationship, labelled as `options` labels them.
        fn record_options(
            records: &[ResourceModel],
            options: &::halogen::macro_support::RecordOptions,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::schema::SelectOption>> {
            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
            records
                .iter()
                .map(|record| ::core::result::Result::Ok(options.option(record, &to_json(record)?, key)))
                .collect()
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
            let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
            scoped(user, scope).filter(column(route_key).eq(key))
        }

        async fn first(
            query: ::laravel::db::Builder<ResourceModel>,
        ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
            query.first().await
        }

        #[allow(dead_code)]
        fn reaches_nothing(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            ::halogen::macro_support::reaches_nothing(builder)
        }

        use ::halogen::macro_support::finds_every_key;

        /// The columns that a create must set: none when the resource's `create_record` inserts.
        fn required() -> ::std::vec::Vec<&'static str> {
            if #creates_itself {
                return ::std::vec::Vec::new();
            }
            <ResourceModel as ::laravel::model::Model>::META
                .columns
                .iter()
                .filter(|column| column.required)
                .map(|column| column.name)
                .collect()
        }

        fn key_of(record: &ResourceModel) -> ::laravel::db::Value<'_> {
            ::halogen::macro_support::key_value(record)
        }
    }
}
