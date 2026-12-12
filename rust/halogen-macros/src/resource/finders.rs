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

        /// The route key of a record's JSON.
        fn route_key(record: &Value) -> ::laravel::Result<::std::string::String> {
            let name = <ResourceModel as ::laravel::model::Model>::META.route_key;
            ::halogen::macro_support::option_text(&record[name]).ok_or_else(|| ::laravel::abort(500))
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

        /// `builder` matching no record: what a guest reaches through a hook that takes `&User`,
        /// and a nested resource that no parent record binds.
        #[allow(dead_code)]
        fn reaches_nothing(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            builder.filter(
                <ResourceModel as ::laravel::model::Model>::META
                    .key
                    .is_in(::std::vec::Vec::<<ResourceModel as ::laravel::model::Model>::Key>::new()),
            )
        }

        /// Whether `query` finds a record for each of `keys`, its model's keys as text, which one
        /// `in (..)` query counts. A key that isn't one of the model's finds none.
        async fn finds_every_key<M: ::laravel::model::Model>(
            query: ::laravel::db::Builder<M>,
            keys: &[::std::string::String],
        ) -> ::laravel::Result<bool> {
            let ::core::option::Option::Some(keys) = keys
                .iter()
                .map(|key| ::halogen::macro_support::parse_key::<M::Key>(key).ok())
                .collect::<::core::option::Option<::std::collections::HashSet<M::Key>>>()
            else {
                return ::core::result::Result::Ok(false);
            };
            if keys.is_empty() {
                return ::core::result::Result::Ok(true);
            }
            let count = keys.len() as u64;
            let keys: ::std::vec::Vec<M::Key> = keys.into_iter().collect();
            let found = query.filter(M::META.key.is_in(keys)).count().await?;
            ::core::result::Result::Ok(found == count)
        }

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

        /// The record's key, which a `unique` rule ignores on edit.
        fn key_of(record: &ResourceModel) -> ::laravel::db::Value<'_> {
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            let key = meta.key.name();
            let column = meta
                .columns
                .iter()
                .find(|column| column.name == key)
                .expect("a model's columns include its key");
            (column.value)(record)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_finders_reach_the_records_of_the_users_scope() {
        let code = finders(&quote!(false), &quote!(User)).to_string();
        assert!(code.contains("async fn find_by_route_key"), "{code}");
        assert!(code.contains("Option < & 'u User >"), "{code}");
    }
}
