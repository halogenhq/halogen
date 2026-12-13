//! The records that the resource's queries reach: the user's scope, which the resource's `query`
//! narrows, and the records that a table's search, filters, sorts and tabs match, through the
//! table's columns or the resource's marked methods.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::hooks::{hook_call, takes_guests};
use super::methods::{MarkedCalls, Marks};

/// The resource's `query`, which narrows its model's queries to the user's scope, called on `query`
/// with `user`, and with `configuration` when it takes the resource's configuration third. A relation
/// manager's records are its related resource's, whose `query` narrows them.
pub(super) fn narrow(declaration: &Declaration) -> syn::Result<TokenStream> {
    let Declaration {
        args,
        resource,
        model_name,
        manager,
        ..
    } = *declaration;
    Ok(match declaration.function("query") {
        Some(query) if manager.is_some() => {
            return Err(syn::Error::new_spanned(
                &query.sig.ident,
                "a relation manager's records keep to the query scope of its related model's resource: narrow them \
                 in that resource's `query`",
            ));
        }
        Some(query) if query.sig.asyncness.is_some() => {
            return Err(syn::Error::new_spanned(
                query.sig.asyncness,
                format!(
                    "`query` builds the query rather than running it, so it isn't `async`: \
                     `fn query(query: Builder<{model_name}>, user: &User) -> Builder<{model_name}>`"
                ),
            ));
        }
        Some(function) if function.sig.inputs.len() == 3 && args.configuration.is_none() => {
            return Err(syn::Error::new_spanned(
                &function.sig.inputs,
                format!(
                    "`query` takes the resource's configuration third, which needs \
                     `#[halogen::resource(.., configuration = Shelf)]`: \
                     `fn query(query: Builder<{model_name}>, user: &User, shelf: &Shelf) -> Builder<{model_name}>`"
                ),
            ));
        }
        Some(function) => {
            let name = &function.sig.ident;
            let configuration = (function.sig.inputs.len() == 3).then(|| quote!(, configuration));
            hook_call(
                takes_guests(function),
                quote!(query),
                quote!(#resource::#name(query, user #configuration)),
            )
        }
        None => quote!({
            let _ = user;
            query
        }),
    })
}

/// The records that a table's search, filters and tabs match, which call the resource's methods
/// that `marks` marks.
pub(super) fn queries(declaration: &Declaration, marks: &Marks) -> TokenStream {
    let user = declaration.user;
    let MarkedCalls {
        filter: filter_calls,
        search: search_calls,
        sort: sort_calls,
        tab: tab_calls,
        ternary: ternary_calls,
    } = marks.calls(declaration.resource);
    quote! {
        /// The records of the user's scope that a table's search and filters match, as the
        /// table's search mode matches them, and whether a search engine found more records than
        /// it reads. The table is the one the user sees, whose search and filters leave out the
        /// columns withheld from them.
        async fn filtered<'u>(
            table: &::halogen::table::Table<ResourceModel>,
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
                builder = match (table.search_method(), ::halogen::macro_support::search_mode(&table)) {
                    (::core::option::Option::Some(method), _) => {
                        let builder = search_method(builder, method, user, search);
                        searched(builder, table, &searchable, search, SearchMode::Contains).await?
                    }
                    (::core::option::Option::None, SearchMode::Engine) => {
                        let (searched, over) = engine_searched(builder, table, search).await?;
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
            let mode = match ::halogen::macro_support::search_mode(&table) {
                SearchMode::Trigram => SearchMode::Trigram,
                _ => SearchMode::Contains,
            };
            for (columns, search) in table.individual_searches(query) {
                builder = searched(builder, table, &columns, search, mode).await?;
            }
            let mut trashed = ::core::option::Option::None;
            for constraint in table.constraints(&query.filters) {
                builder = match constraint {
                    ::halogen::table::Constraint::Query(name, value) => query_filter(builder, name, &value, user),
                    ::halogen::table::Constraint::TabQuery(name) => tab_method(builder, name, user),
                    ::halogen::table::Constraint::TernaryQuery(name, value) => {
                        ternary_method(builder, name, user, value)
                    }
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
            table: &::halogen::table::Table<ResourceModel>,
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
            table: &::halogen::table::Table<ResourceModel>,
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
            let mut branches: ::std::vec::Vec<::laravel::db::Condition> = full_text_match(table, &texts, &terms)?.into_iter().collect();
            if !others.is_empty() {
                let mut each_term = ::std::vec::Vec::new();
                for term in &terms {
                    let mut conditions = ::std::vec::Vec::new();
                    for name in &others {
                        conditions.extend(search_condition(name, term, table.is_search_folded(name), SearchMode::Contains).await?);
                    }
                    each_term.push(::laravel::db::any(conditions));
                }
                branches.push(::laravel::db::all(each_term));
            }
            ::core::result::Result::Ok(builder.filter(::laravel::db::any(branches)))
        }

        /// The condition that the text `columns` hold every one of `terms` in their full-text
        /// index: `db::search` on Postgres, MySQL and MariaDB, and on SQLite, which it doesn't
        /// run on (U30), the FTS5 table whose rows are the model's by key, filtered to `columns`,
        /// so that a column of the index withheld from the user matches nothing. `None` when
        /// there is no column or no word to look for.
        fn full_text_match(
            table: &::halogen::table::Table<ResourceModel>,
            columns: &[&str],
            terms: &[::std::string::String],
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            use ::laravel::db::{Driver, raw, AssertSqlSafe};
            if columns.is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let connection = connection()?;
            let driver = connection.driver();
            if driver != Driver::Sqlite {
                return ::core::result::Result::Ok(full_text_search(table, columns, terms, driver).map(::core::convert::Into::into));
            }
            let words = ::halogen::macro_support::fts5_query(columns, terms);
            if words.is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            let fts = quote_column(driver, &::halogen::macro_support::fts_table(meta.table));
            let words = connection.escape(words.as_str())?;
            let key = quote_column(driver, &qualified(meta.key.name()));
            let matches = raw!(AssertSqlSafe(::std::format!(
                "{key} in (select rowid from {fts} where {fts} match {})",
                words.as_str(),
            )));
            ::core::result::Result::Ok(::core::option::Option::Some(matches.into()))
        }

        /// The `db::search` of `terms` in the text `columns` on Postgres, MySQL and MariaDB, in
        /// the table's text search configuration on Postgres. `None` on SQLite, and when MySQL's
        /// index holds none of the words.
        fn full_text_search(
            table: &::halogen::table::Table<ResourceModel>,
            columns: &[&str],
            terms: &[::std::string::String],
            driver: ::laravel::db::Driver,
        ) -> ::core::option::Option<::laravel::db::Search> {
            let columns = columns.iter().map(|name| qualified(name));
            match driver {
                ::laravel::db::Driver::Postgres => {
                    let words = ::halogen::macro_support::postgres_full_text_query(terms);
                    let search = ::laravel::db::search(columns, words).websearch();
                    ::core::option::Option::Some(match table.full_text_language() {
                        ::core::option::Option::Some(language) => search.language(language),
                        ::core::option::Option::None => search,
                    })
                }
                ::laravel::db::Driver::MySql | ::laravel::db::Driver::MariaDb => {
                    let words = ::halogen::macro_support::mysql_full_text_query(terms);
                    (!words.is_empty()).then(|| ::laravel::db::search(columns, words).boolean())
                }
                ::laravel::db::Driver::Sqlite => ::core::option::Option::None,
            }
        }

        /// How a full-text search of `search` in the table's folded text columns ranks the
        /// records it finds, as `relevance_in` gives it.
        fn relevance(
            table: &::halogen::table::Table<ResourceModel>,
            search: &str,
        ) -> ::laravel::Result<::core::option::Option<Relevance>> {
            let texts: ::std::vec::Vec<&str> = table
                .searchable_columns()
                .into_iter()
                .filter(|name| is_text_column(name) && table.is_search_folded(name))
                .collect();
            relevance_in(table, &texts, search)
        }

        /// How a full-text search of `search` in the text columns `texts` ranks the records it
        /// finds. `None` when there is no word to rank by.
        fn relevance_in(
            table: &::halogen::table::Table<ResourceModel>,
            texts: &[&str],
            search: &str,
        ) -> ::laravel::Result<::core::option::Option<Relevance>> {
            use ::laravel::db::{AssertSqlSafe, Direction, Driver, col, raw};
            let terms = table.search_terms(search);
            if texts.is_empty() || terms.is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let connection = connection()?;
            let driver = connection.driver();
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            if driver != Driver::Sqlite {
                let relevance = full_text_search(table, texts, &terms, driver).map(|search| Relevance {
                    scored: connection
                        .table(meta.table)
                        .select((
                            col(qualified(meta.key.name())).alias(RANKED_KEY),
                            search.relevance().alias(RANKED_SCORE),
                        ))
                        .filter(search),
                    direction: Direction::Desc,
                });
                return ::core::result::Result::Ok(relevance);
            }
            let words = ::halogen::macro_support::fts5_query(texts, &terms);
            if words.is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let fts = ::halogen::macro_support::fts_table(meta.table);
            let matches = raw!(AssertSqlSafe(::std::format!(
                "{} match {}",
                quote_column(driver, &fts),
                connection.escape(words.as_str())?.as_str(),
            )));
            ::core::result::Result::Ok(::core::option::Option::Some(Relevance {
                // Distinct, a no-op on rowids, keeps SQLite from flattening the scores into the
                // page's join (rule 4 of its query flattener), which would run the match once per
                // record: 62 s at 1M posts, where the scores it materializes take 0.15 s.
                scored: connection
                    .table(fts)
                    .select((raw!("rowid").alias(RANKED_KEY), raw!("rank").alias(RANKED_SCORE)))
                    .filter(matches)
                    .distinct(),
                direction: Direction::Asc,
            }))
        }

        /// How a full-text search ranks the records it finds: by the score that its index gives
        /// each row it matches, `db::search`'s relevance on Postgres, MySQL and MariaDB, higher the
        /// more relevant, and FTS5's rank on SQLite, lower the more relevant.
        #[derive(Clone)]
        struct Relevance {
            /// The keys and the scores of the table's rows that the index matches, under every
            /// tenant: the join keeps the records' own.
            scored: ::laravel::db::Builder,
            /// The direction that puts the most relevant records first.
            direction: ::laravel::db::Direction,
        }

        /// `builder`'s records, those that `relevance`'s index finds first, the most relevant first,
        /// then the others, such as the records that a search finds through an author's name. The
        /// scores join the records by key, so that the database ranks the rows that the index finds
        /// and no other. A function rather than a method of `Relevance`, so that a struct that
        /// isn't a model stays one error.
        fn ranked(
            builder: ::laravel::db::Builder<ResourceModel>,
            relevance: &Relevance,
            direction: ::laravel::db::Direction,
        ) -> ::laravel::db::Builder<ResourceModel> {
            use ::laravel::db::{Direction, col, expr, sub};
            let key = qualified(<ResourceModel as ::laravel::model::Model>::META.key.name());
            let score = col(::std::format!("{RANKED}.{RANKED_SCORE}"));
            builder
                .left_join(
                    sub(::core::clone::Clone::clone(&relevance.scored), RANKED),
                    col(::std::format!("{RANKED}.{RANKED_KEY}")).eq(col(key)),
                )
                .order_by(expr(score.clone().is_null()).order(Direction::Asc))
                .order_by(score.order(direction))
        }

        /// The names that a full-text search's scores join its records under, which no model's
        /// column takes.
        const RANKED: &str = "halogen_ranked";
        const RANKED_KEY: &str = "halogen_ranked_key";
        const RANKED_SCORE: &str = "halogen_ranked_score";

        /// Searches through the resource's `#[search(name)]` method.
        fn search_method(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            user: ::core::option::Option<&#user>,
            search: &str,
        ) -> ::laravel::db::Builder<ResourceModel> {
            match name {
                #(#search_calls)*
                _ => {
                    let _ = (user, search);
                    builder
                }
            }
        }

        /// Orders through the resource's `#[sort(name)]` method.
        fn sort_method(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            direction: ::laravel::db::Direction,
        ) -> ::laravel::db::Builder<ResourceModel> {
            match name {
                #(#sort_calls)*
                _ => {
                    let _ = direction;
                    builder
                }
            }
        }

        /// Keeps the records of a tab through the resource's `#[tab(name)]` method.
        fn tab_method(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            user: ::core::option::Option<&#user>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            match name {
                #(#tab_calls)*
                _ => {
                    let _ = user;
                    builder
                }
            }
        }

        /// Applies a `TernaryFilter::query` through the resource's `#[ternary(name)]` method.
        fn ternary_method(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            user: ::core::option::Option<&#user>,
            value: ::core::option::Option<bool>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            match name {
                #(#ternary_calls)*
                _ => {
                    let _ = (user, value);
                    builder
                }
            }
        }

        /// Applies the `QueryFilter` named `name` through the resource's `#[filter(name)]` method.
        fn query_filter(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            value: &::halogen::table::FilterValue,
            user: ::core::option::Option<&#user>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            match name {
                #(#filter_calls)*
                _ => {
                    let _ = (value, user);
                    builder
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::resource::declared;

    #[test]
    fn the_query_methods_dispatch_to_the_resources_marked_methods() {
        let mut block: syn::ItemImpl = syn::parse_quote!(
            impl PostResource {
                #[filter("mine")]
                fn by_filter(query: Builder<Post>, user: &User, value: &FilterValue) -> Builder<Post> {
                    query
                }

                #[sort("rank")]
                fn by_sort(query: Builder<Post>, direction: Direction) -> Builder<Post> {
                    query
                }

                #[tab("drafts")]
                fn by_tab(query: Builder<Post>, user: Option<&User>) -> Builder<Post> {
                    query
                }
            }
        );
        let marks = Marks::take(
            &mut block.items,
            &quote::format_ident!("Post"),
            &quote::format_ident!("User"),
        );
        let marks = marks.unwrap();
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let code = queries(declaration, &marks).to_string();
                assert!(
                    code.contains("\"mine\" => match :: halogen :: macro_support :: filter_argument (value)"),
                    "{code}"
                );
                assert!(
                    code.contains("\"rank\" => PostResource :: by_sort (builder , direction) ,"),
                    "{code}"
                );
                assert!(
                    code.contains("\"drafts\" => PostResource :: by_tab (builder , user) ,"),
                    "{code}"
                );
                assert!(code.contains("async fn filtered"), "{code}");
            },
        );
    }

    #[test]
    fn a_query_narrows_the_scope_and_runs_for_a_guest_when_it_takes_one() {
        let query = quote!(
            impl PostResource {
                fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
                    query
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), query, |declaration| {
            let narrow = narrow(declaration).unwrap().to_string();
            assert!(narrow.contains("None => reaches_nothing (query)"), "{narrow}");
        });
    }

    #[test]
    fn a_query_takes_the_configuration_of_a_configurable_resource() {
        let query = quote!(
            impl PostResource {
                fn query(query: Builder<Post>, user: &User, shelf: &Shelf) -> Builder<Post> {
                    query
                }
            }
        );
        let args = quote!(model = Post, policy = PostPolicy, configuration = Shelf);
        declared(args, query.clone(), |declaration| {
            let narrow = narrow(declaration).unwrap().to_string();
            assert!(
                narrow.contains("PostResource :: query (query , user , configuration)"),
                "{narrow}"
            );
        });
        declared(quote!(model = Post, policy = PostPolicy), query, |declaration| {
            let error = narrow(declaration).unwrap_err().to_string();
            assert!(
                error.starts_with("`query` takes the resource's configuration third"),
                "{error}"
            );
        });
    }
}
