use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

pub(super) fn narrow(declaration: &Declaration) -> syn::Result<TokenStream> {
    Ok(
        match declaration.function("query").filter(|_| declaration.manager.is_none()) {
            Some(function) => {
                let call = declaration.call(function);
                let configuration = match &declaration.args.configuration {
                    Some(_) => quote!(configuration),
                    None => quote!(&()),
                };
                quote!(#call(query, user, #configuration))
            }
            None => quote!({
                let _ = user;
                query
            }),
        },
    )
}

pub(super) fn queries(declaration: &Declaration) -> TokenStream {
    let user = declaration.user;
    quote! {
        /// The records of the user's scope that a table's search and filters match, as the
        /// table's search mode matches them, and whether a search engine found more records than
        /// it reads. The table is the one the user sees, whose search and filters leave out the
        /// columns withheld from them.
        async fn filtered<'u>(
            table: &::halogen::macro_support::TableSpec,
            query: &::halogen::macro_support::TableQuery,
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            scope: Scope<'_>,
        ) -> ::laravel::Result<(::laravel::db::Builder<ResourceModel>, bool)> {
            use ::halogen::table::SearchMode;
            let user = user.into();
            let mut builder = scoped(user, scope);
            let mut capped = false;
            if let ::core::option::Option::Some(search) = &query.search {
                let searchable = table.searchable_columns();
                builder = match (table.search_callback(search), ::halogen::macro_support::search_mode(table)) {
                    (::core::option::Option::Some(callback), _) => {
                        let builder = match user {
                            ::core::option::Option::Some(user) => callback.apply(builder, user)?,
                            ::core::option::Option::None => reaches_nothing(builder),
                        };
                        searched(builder, table, &searchable, search, SearchMode::Contains).await?
                    }
                    (::core::option::Option::None, SearchMode::Engine) => {
                        let (searched, over) = ::halogen::macro_support::engine_searched(builder, table, search).await?;
                        capped = over;
                        searched
                    }
                    (::core::option::Option::None, SearchMode::FullText) => {
                        full_text_searched(builder, table, &searchable, search).await?
                    }
                    (::core::option::Option::None, mode) => searched(builder, table, &searchable, search, mode).await?,
                };
            }
            // A column's own search matches the text that it contains, through a trigram index
            // in `Trigram` mode.
            let mode = match ::halogen::macro_support::search_mode(table) {
                SearchMode::Trigram => SearchMode::Trigram,
                _ => SearchMode::Contains,
            };
            for (columns, search) in table.individual_searches(query) {
                builder = searched(builder, table, &columns, search, mode).await?;
            }
            let mut trashed = ::core::option::Option::None;
            for constraint in table.constraints(query.tab.as_deref(), &query.filters) {
                builder = match constraint {
                    ::halogen::table::Constraint::Query(callback) => match user {
                        ::core::option::Option::Some(user) => callback.apply(builder, user)?,
                        ::core::option::Option::None => reaches_nothing(builder),
                    },
                    ::halogen::table::Constraint::Trashed(which) => {
                        trashed = ::core::option::Option::Some(which);
                        builder
                    }
                    ::halogen::table::Constraint::Related(name, keys) => match offered_condition(table, name, &keys, user)? {
                        ::core::option::Option::Some(condition) => builder.filter(condition),
                        ::core::option::Option::None => builder,
                    },
                    constraint => match condition(constraint) {
                        ::core::option::Option::Some(condition) => builder.filter(condition),
                        ::core::option::Option::None => builder,
                    },
                };
            }
            ::core::result::Result::Ok((trashed_scope(builder, trashed), capped))
        }

        /// `builder`'s records that match each term of `search` in one of `columns`, in `mode`.
        async fn searched(
            mut builder: ::laravel::db::Builder<ResourceModel>,
            table: &::halogen::macro_support::TableSpec,
            columns: &[&str],
            search: &str,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
            if columns.is_empty() {
                return ::core::result::Result::Ok(builder);
            }
            for term in table.search_terms(search) {
                let mut conditions = ::std::vec::Vec::new();
                for name in columns {
                    conditions.extend(search_condition(name, &term, table.is_search_folded(name), mode).await?);
                }
                builder = builder.filter(::laravel::db::any(conditions));
            }
            ::core::result::Result::Ok(builder)
        }

        /// `builder`'s records whose folded text `columns` hold every word of `search` in their
        /// full-text index, or that match each term in another of `columns`: a relationship's,
        /// a value's such as the key's, or a text column that the search doesn't fold.
        async fn full_text_searched(
            builder: ::laravel::db::Builder<ResourceModel>,
            table: &::halogen::macro_support::TableSpec,
            columns: &[&str],
            search: &str,
        ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
            use ::halogen::table::SearchMode;
            let terms = table.search_terms(search);
            if columns.is_empty() || terms.is_empty() {
                return ::core::result::Result::Ok(builder);
            }
            let (texts, others): (::std::vec::Vec<&str>, ::std::vec::Vec<&str>) =
                columns.iter().partition(|name| is_text_column(name) && table.is_search_folded(name));
            let mut elsewhere = ::std::vec::Vec::with_capacity(terms.len());
            for term in &terms {
                let mut conditions = ::std::vec::Vec::new();
                for name in &others {
                    conditions.extend(search_condition(name, term, table.is_search_folded(name), SearchMode::Contains).await?);
                }
                elsewhere.push(conditions);
            }
            let indexed = ::halogen::macro_support::full_text_match::<ResourceModel>(table, &texts, &terms)?;
            ::core::result::Result::Ok(builder.filter(::halogen::macro_support::found::<ResourceModel>(indexed, elsewhere)))
        }

        /// How a full-text search of `search` in the table's folded text columns ranks the
        /// records it finds.
        fn relevance(
            table: &::halogen::macro_support::TableSpec,
            search: &str,
        ) -> ::laravel::Result<::core::option::Option<::halogen::macro_support::Relevance>> {
            let texts: ::std::vec::Vec<&str> = table
                .searchable_columns()
                .into_iter()
                .filter(|name| is_text_column(name) && table.is_search_folded(name))
                .collect();
            ::halogen::macro_support::relevance::<ResourceModel>(table, &texts, search)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_query_takes_the_registrations_configuration_or_unit() {
        let query = quote!(
            impl halogen::ResourceHooks for PostResource {
                fn query(query: Builder<Post>, user: Option<&User>, _: &Self::Configuration) -> Builder<Post> {
                    query
                }
            }
        );
        declared(
            quote!(model = Post, policy = PostPolicy),
            query.clone(),
            |declaration| {
                let call = narrow(declaration).unwrap().to_string();
                assert_eq!(
                    call,
                    "< PostResource as :: halogen :: ResourceHooks > :: query (query , user , & ())"
                );
            },
        );
        declared(
            quote!(model = Post, policy = PostPolicy, configuration = Shelf),
            query,
            |declaration| {
                let call = narrow(declaration).unwrap().to_string();
                assert!(call.ends_with("query (query , user , configuration)"), "{call}");
            },
        );
    }
}
