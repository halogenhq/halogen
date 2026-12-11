use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// The pages of a table's records, with each row's abilities, actions and URL.
pub(super) fn pages(
    index_row: &impl ToTokens,
    resource: &impl ToTokens,
    row_states: &impl ToTokens,
    user: &impl ToTokens,
) -> TokenStream {
    quote! {
        /// Page `page` of the `matching` records in `sort`'s order, the table's own, or the first
        /// without one: never the request's `page`, which another table on the page may own.
        ///
        /// The count is exact, or with a `count_limit`, reads at most `limit + 1` records (D42).
        /// The first page reads its records while the count runs. A page past the last shows the
        /// last page, and a page in the second half of a keyset order reads its records from the
        /// end, in the reversed order, so that the last pages are as fast as the first.
        ///
        /// A visit to another page that carries the `total` that the list counted doesn't count
        /// again, unless the page doesn't hold the records that the total promises, or lies in
        /// the second half, where a total that changed would shift the records read from the end.
        async fn numbered_page(
            matching: &::laravel::db::Builder<ResourceModel>,
            sort: &Sort,
            per_page: u64,
            page: ::core::option::Option<u64>,
            total: ::core::option::Option<u64>,
            count_limit: ::core::option::Option<u64>,
        ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
            let page = page.unwrap_or(1).max(1);
            let ordered = || in_order(::core::clone::Clone::clone(matching), sort);
            let count = || async {
                match count_limit {
                    ::core::option::Option::Some(limit) => {
                        let first = ::core::clone::Clone::clone(matching).limit(limit + 1);
                        connection()?.table(::laravel::db::sub(first, "counted")).count().await
                    }
                    ::core::option::Option::None => ::core::clone::Clone::clone(matching).count().await,
                }
            };
            if let ::core::option::Option::Some(limit) = count_limit {
                // Past the limit, one more record than the page tells whether another page follows.
                let offset = (page - 1) * per_page;
                let read = ordered().offset(offset).limit(per_page + 1).get();
                let (counted, mut items): (u64, ::std::vec::Vec<ResourceModel>) = match total {
                    ::core::option::Option::Some(total) if page > 1 => (total.min(limit + 1), read.await?),
                    _ => ::laravel::task::try_join!(count(), read)?,
                };
                let has_more = items.len() as u64 > per_page;
                items.truncate(per_page as usize);
                if items.is_empty() && page > 1 {
                    let counted = count().await?;
                    if counted <= limit {
                        return last_page(ordered(), counted, per_page).await;
                    }
                }
                let total = ::halogen::table::limited_total(limit, counted, offset, items.len() as u64, has_more);
                return ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, page));
            }
            let from_end = |total: u64| {
                let page = page.min(total.div_ceil(per_page).max(1));
                sort.is_keyset() && ::halogen::table::reversed_window(total, (page - 1) * per_page, per_page).is_some()
            };
            let (total, first) = match total {
                ::core::option::Option::Some(total) if !from_end(total) => (total, ::core::option::Option::None),
                _ if page == 1 => {
                    let (total, items) = ::laravel::task::try_join!(count(), ordered().limit(per_page).get())?;
                    (total, ::core::option::Option::Some(items))
                }
                _ => (count().await?, ::core::option::Option::None),
            };
            if let ::core::option::Option::Some(items) = first {
                return ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, 1));
            }
            let paged = window(matching, sort, total, page, per_page).await?;
            let expected = total.saturating_sub((paged.current_page() - 1) * per_page).min(per_page);
            if paged.items().len() as u64 == expected && (expected > 0 || total == 0) {
                return ::core::result::Result::Ok(paged);
            }
            // The records changed since the list counted them.
            window(matching, sort, count().await?, page, per_page).await
        }

        /// Page `page` of `total` records, or the last page when it lies past it, read from the
        /// end of a keyset order when it lies in its second half.
        async fn window(
            matching: &::laravel::db::Builder<ResourceModel>,
            sort: &Sort,
            total: u64,
            page: u64,
            per_page: u64,
        ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
            let last = total.div_ceil(per_page).max(1);
            let page = page.min(last);
            let offset = (page - 1) * per_page;
            let reversed = sort.is_keyset().then(|| ::halogen::table::reversed_window(total, offset, per_page)).flatten();
            let items = match reversed {
                ::core::option::Option::Some((from_end, take)) => {
                    let mut items = in_order(::core::clone::Clone::clone(matching), &sort.reversed())
                        .offset(from_end)
                        .limit(take)
                        .get()
                        .await?;
                    items.reverse();
                    items
                }
                ::core::option::Option::None if total == 0 => ::std::vec::Vec::new(),
                ::core::option::Option::None => {
                    in_order(::core::clone::Clone::clone(matching), sort).offset(offset).limit(per_page).get().await?
                }
            };
            ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, page))
        }

        /// The last page of `counted` records of `ordered`, for a table that counts up to a limit
        /// whose page lies past them.
        async fn last_page(
            ordered: ::laravel::db::Builder<ResourceModel>,
            counted: u64,
            per_page: u64,
        ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
            let last = counted.div_ceil(per_page).max(1);
            let items = ordered.offset((last - 1) * per_page).limit(per_page).get().await?;
            ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, counted, per_page, last))
        }

        /// Page `page` of the records without a count, the table's own as in `numbered_page`.
        async fn simple_page(
            builder: &::laravel::db::Builder<ResourceModel>,
            per_page: u64,
            page: ::core::option::Option<u64>,
        ) -> ::laravel::Result<::laravel::pagination::SimplePaginator<ResourceModel>> {
            builder.simple_paginate(per_page).page(page.unwrap_or(1)).await
        }

        /// The page after or before `cursor`, the table's own, or the first page without one: never
        /// the request's `cursor`, which another table on the page may own.
        async fn cursor_page(
            builder: ::laravel::db::Builder<ResourceModel>,
            per_page: u64,
            cursor: ::core::option::Option<::std::string::String>,
        ) -> ::laravel::Result<::laravel::pagination::CursorPaginator<ResourceModel>> {
            // Text that isn't a cursor reads as the first page.
            builder.cursor_paginate(per_page).cursor(cursor.unwrap_or_default()).await
        }

        /// The rows of a page's records, with the values of the `shown` relation columns, their
        /// related records' titles from `titles`, what the user may do to each, where the rows that
        /// the table gives a URL of their own lead, what each record action is on each, and which
        /// bulk actions each allows, by route key.
        async fn rows(
            user: ::core::option::Option<&#user>,
            table: &::halogen::table::Table<ResourceModel>,
            resource: &#resource,
            records: &[ResourceModel],
            (shown, titles): (&[&str], &RelatedTitles),
            row: impl Fn(&ResourceModel, Value) -> (#index_row, ::core::option::Option<::halogen::json::Map<::std::string::String, Value>>),
            scope: Scope<'_>,
        ) -> ::laravel::Result<(
            ::std::vec::Vec<#index_row>,
            (
                ::std::collections::BTreeMap<::std::string::String, ::halogen::macro_support::Abilities>,
                ::std::collections::BTreeMap<::std::string::String, ::core::option::Option<::std::string::String>>,
                ::std::collections::BTreeMap<
                    ::std::string::String,
                    ::std::collections::BTreeMap<::std::string::String, ::halogen::schema::RecordActionState>,
                >,
                ::std::collections::BTreeMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
                ::std::collections::BTreeMap<::std::string::String, Value>,
                ::std::collections::BTreeMap<::std::string::String, ::halogen::json::Map<::std::string::String, Value>>,
            ),
        )> {
            let mut rows = ::std::vec::Vec::with_capacity(records.len());
            let mut can = ::std::collections::BTreeMap::new();
            let mut urls = ::std::collections::BTreeMap::new();
            let mut states = ::std::collections::BTreeMap::new();
            let mut bulk = ::std::collections::BTreeMap::new();
            let mut versions = ::std::collections::BTreeMap::new();
            let mut lazy_states = ::std::collections::BTreeMap::new();
            for model in records {
                let mut record = to_json(model)?;
                let key = route_key(&record)?;
                let values = relation_values(model, &record, shown, titles)?;
                if let Value::Object(attributes) = &mut record {
                    attributes.extend(values);
                }
                match table.record_url_of(model) {
                    ::halogen::table::RecordUrl::Page => {}
                    ::halogen::table::RecordUrl::Url(url) => {
                        urls.insert(key.clone(), ::core::option::Option::Some(url));
                    }
                    ::halogen::table::RecordUrl::Disabled => {
                        urls.insert(key.clone(), ::core::option::Option::None);
                    }
                }
                // A guest runs no action.
                if let ::core::option::Option::Some(user) = user {
                    #row_states
                }
                // A row that a bulk action requiring versions may select, or whose cells write it,
                // carries its version.
                if (bulk.contains_key(&key) && resource.toolbar_actions.requires_version())
                    || table.has_editable_columns()
                {
                    if let ::core::option::Option::Some(version) = current_version(resource, model)? {
                        versions.insert(key.clone(), version);
                    }
                }
                let (row, lazy) = row(model, record);
                if let ::core::option::Option::Some(lazy) = lazy {
                    lazy_states.insert(key.clone(), lazy);
                }
                can.insert(key, abilities(user, model, scope).await?);
                rows.push(row);
            }
            ::core::result::Result::Ok((rows, (can, urls, states, bulk, versions, lazy_states)))
        }
    }
}

/// The order and the pagination of a table's records.
pub(super) fn sorting(
    index_names: &impl ToTokens,
    index_row_of: &impl ToTokens,
    relation_sort_values: &impl ToTokens,
    resource: &impl ToTokens,
    user: &impl ToTokens,
) -> TokenStream {
    quote! {
        /// The page of records that the table's search, filters, sort and page select, within
        /// `narrowing`. A page past the last one, which a bulk delete can leave behind, shows the
        /// last page, and a narrowing's limit reads the first page alone. A narrowing to some
        /// records' keys reads their rows within the resource's scope and the trash filter's choice
        /// alone, whatever the search, the other filters and the tab, so that a cell's write reloads
        /// its row even once the write moved its record out of them.
        async fn paginate<'u>(
            resource: &#resource,
            query: ::halogen::macro_support::TableQuery,
            narrowing: &::halogen::macro_support::Narrowing,
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            scope: Scope<'_>,
        ) -> ::laravel::Result<::halogen::macro_support::IndexRecords> {
            let user = user.into();
            let table = &resource.table.for_user(user).await?;
            let query = client_query(table, query);
            let shown: ::std::vec::Vec<&str> = table.iter_columns().map(::halogen::table::Column::name).collect();
            #index_names
            // A page that asks for the lazy columns' values reads them beside each row.
            let loads_lazy_states = narrowing.lazy_states() == ::halogen::table::LazyStates::Loaded;
            let row = |model: &ResourceModel, record: Value| {
                (#index_row_of, loads_lazy_states.then(|| table.lazy_states(model)))
            };
            let (matching, search_capped) = match narrowing.keys() {
                ::core::option::Option::Some(keys) => {
                    let trashed = table.constraints(&query.filters).into_iter().find_map(|constraint| match constraint {
                        ::halogen::table::Constraint::Trashed(which) => ::core::option::Option::Some(which),
                        _ => ::core::option::Option::None,
                    });
                    (with_keys(trashed_scope(scoped(user, scope), trashed), keys), false)
                }
                ::core::option::Option::None => filtered(table, &query, user, scope).await?,
            };
            // A group by a related record titles its groups from the related records.
            let mut loaded = shown.clone();
            if let ::core::option::Option::Some(group) = table.group_order(&query).filter(|group| group.relation.is_some()) {
                loaded.push(group.column);
            }
            let trash = related_trash(user).await?;
            let matching = eager(narrowing.narrow(matching), &loaded, &trash);
            let sort = Sort::of(table, &query, trash)?;
            let builder = in_order(::core::clone::Clone::clone(&matching), &sort);
            let per_page = narrowing.limit().unwrap_or_else(|| table.per_page(query.per_page));
            // The framework serializes the paginator, around the projected records.
            let mut scroll = ::core::option::Option::None;
            let (mut records, (mut groups, group_values), paged, (can, record_urls, record_actions, bulk_actions, record_versions, lazy_states)) = match table.pagination_mode() {
                _ if narrowing.limit().is_some() => {
                    let page = simple_page(&builder, per_page, ::core::option::Option::None).await?;
                    let titles = related_titles(page.items(), &loaded).await?;
                    let groups = record_groups(table, &query, page.items(), &titles)?;
                    let (rows, states) = rows(user, table, resource, page.items(), (&shown, &titles), row, scope).await?;
                    let mut rows = rows.into_iter();
                    (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, false, states)
                }
                ::halogen::table::PaginationMode::Default => {
                    let page = numbered_page(&matching, &sort, per_page, query.page, query.total, table.counts_up_to()).await?;
                    let titles = related_titles(page.items(), &loaded).await?;
                    let groups = record_groups(table, &query, page.items(), &titles)?;
                    let paged = page.previous_page_url().is_some() || page.next_page_url().is_some();
                    let (rows, states) = rows(user, table, resource, page.items(), (&shown, &titles), row, scope).await?;
                    let mut rows = rows.into_iter();
                    (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, paged, states)
                }
                ::halogen::table::PaginationMode::Simple => {
                    let page = simple_page(&builder, per_page, query.page).await?;
                    let titles = related_titles(page.items(), &loaded).await?;
                    let groups = record_groups(table, &query, page.items(), &titles)?;
                    let paged = page.previous_page_url().is_some() || page.next_page_url().is_some();
                    let (rows, states) = rows(user, table, resource, page.items(), (&shown, &titles), row, scope).await?;
                    let mut rows = rows.into_iter();
                    (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, paged, states)
                }
                // A list that scrolls on holds no page to summarize apart from all its records.
                ::halogen::table::PaginationMode::Cursor | ::halogen::table::PaginationMode::Infinite => {
                    let page = cursor_page(builder, per_page, query.cursor.clone()).await?;
                    scroll = ::core::option::Option::Some(::laravel::inertia::ProvidesScrollMetadata::scroll_metadata(&page));
                    let titles = related_titles(page.items(), &loaded).await?;
                    let groups = record_groups(table, &query, page.items(), &titles)?;
                    let (rows, states) = rows(user, table, resource, page.items(), (&shown, &titles), row, scope).await?;
                    let mut rows = rows.into_iter();
                    (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, false, states)
                }
            };
            let summaries = match narrowing.should_summarize() && table.has_summaries() {
                true => {
                    let page_keys: ::core::option::Option<::std::vec::Vec<&str>> =
                        paged.then(|| can.keys().map(::std::string::String::as_str).collect());
                    ::core::option::Option::Some(
                        summaries(table, &query, &matching, page_keys, groups.as_mut(), group_values).await?,
                    )
                }
                false => ::core::option::Option::None,
            };
            let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
            ::halogen::macro_support::resolve_image_urls(table, &mut records, route_key, &can).await?;
            table.render_values(&mut records);
            ::core::result::Result::Ok(::halogen::macro_support::IndexRecords {
                records,
                can,
                record_urls,
                record_actions,
                bulk_actions,
                record_versions,
                groups,
                summaries,
                lazy_states: (loads_lazy_states && table.has_lazy_columns()).then_some(lazy_states),
                filter_indicators: table.filter_indicators(&query.filters),
                scroll,
                search_capped,
            })
        }

        /// `matching` without the records whose route keys `except` names, those that a selection of
        /// every matching record leaves out: at most `limit` of them, beyond which none is left out.
        fn without_keys(
            matching: ::laravel::db::Builder<ResourceModel>,
            except: &[::std::string::String],
            limit: u64,
        ) -> ::laravel::db::Builder<ResourceModel> {
            let keys: ::std::vec::Vec<RouteKey> = except
                .iter()
                .take(limit as usize)
                .filter_map(|key| ::halogen::macro_support::decode_key(&Value::from(key.as_str())))
                .collect();
            match keys.is_empty() {
                true => matching,
                false => {
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    matching.filter(column(route_key_name).is_not_in(keys))
                }
            }
        }

        /// `matching` with only the records whose route keys `keys` names.
        fn with_keys(
            matching: ::laravel::db::Builder<ResourceModel>,
            keys: &[::std::string::String],
        ) -> ::laravel::db::Builder<ResourceModel> {
            let keys: ::std::vec::Vec<RouteKey> = keys
                .iter()
                .filter_map(|key| ::halogen::macro_support::decode_key(&Value::from(key.as_str())))
                .collect();
            let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
            matching.filter(column(route_key_name).is_in(keys))
        }

        /// `query` as the server reads it for `table`: without its search when the browser
        /// searches the records of a client-side table itself.
        fn client_query(
            table: &::halogen::table::Table<ResourceModel>,
            query: ::halogen::macro_support::TableQuery,
        ) -> ::halogen::macro_support::TableQuery {
            match table.is_client_side() {
                true => ::halogen::macro_support::TableQuery {
                    search: ::core::option::Option::None,
                    search_columns: ::core::default::Default::default(),
                    ..query
                },
                false => query,
            }
        }

        /// The groups of a page's `records` when `query` groups them: each run of records with one
        /// value of the group's column, or for a group by a related record, of its foreign key,
        /// titled by the related record's column from `titles`, where it starts on the page and how
        /// many it holds, with the value of each.
        fn record_groups(
            table: &::halogen::table::Table<ResourceModel>,
            query: &::halogen::macro_support::TableQuery,
            records: &[ResourceModel],
            titles: &RelatedTitles,
        ) -> ::laravel::Result<(
            ::core::option::Option<::std::vec::Vec<::halogen::schema::props::RecordGroup>>,
            ::std::vec::Vec<Value>,
        )> {
            let ::core::option::Option::Some(group) = table.group_order(query) else {
                return ::core::result::Result::Ok((::core::option::Option::None, ::std::vec::Vec::new()));
            };
            let foreign = group.relation.and_then(foreign_key);
            let values = records
                .iter()
                .map(|record| {
                    let attributes = to_json(record)?;
                    let value = |name: &str| attributes.get(name).cloned().unwrap_or(Value::Null);
                    ::core::result::Result::Ok(match foreign {
                        ::core::option::Option::Some(foreign) => (
                            value(foreign.name),
                            relation_values(record, &attributes, &[group.column], titles)?
                                .remove(group.column)
                                .unwrap_or(Value::Null),
                        ),
                        ::core::option::Option::None => (value(group.column), value(group.column)),
                    })
                })
                .collect::<::laravel::Result<::std::vec::Vec<(Value, Value)>>>()?;
            let groups = table.record_groups(query, ::core::clone::Clone::clone(&values));
            let firsts = groups
                .iter()
                .flatten()
                .map(|group| values[group.start as usize].0.clone())
                .collect();
            ::core::result::Result::Ok((groups, firsts))
        }

        /// The summaries of the table's columns over the `matching` records, over the page's,
        /// whose route keys `page_keys` lists when the page is one of several, and over the
        /// matching records of each of `groups`, whose values `group_values` holds, which they
        /// carry. A group whose value doesn't bind as its column's type has no summaries.
        async fn summaries(
            table: &::halogen::table::Table<ResourceModel>,
            query: &::halogen::macro_support::TableQuery,
            matching: &::laravel::db::Builder<ResourceModel>,
            page_keys: ::core::option::Option<::std::vec::Vec<&str>>,
            groups: ::core::option::Option<&mut ::std::vec::Vec<::halogen::schema::props::RecordGroup>>,
            group_values: ::std::vec::Vec<Value>,
        ) -> ::laravel::Result<::halogen::schema::props::TableSummaries> {
            let all = table.summarize(::core::clone::Clone::clone(matching)).await?;
            let page = match page_keys {
                ::core::option::Option::Some(keys) => {
                    let keys: ::std::vec::Vec<RouteKey> = keys
                        .into_iter()
                        .filter_map(|key| ::halogen::macro_support::decode_key(&Value::from(key)))
                        .collect();
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let on_page = ::core::clone::Clone::clone(matching).filter(column(route_key_name).is_in(keys));
                    ::core::option::Option::Some(table.summarize(on_page).await?)
                }
                ::core::option::Option::None => ::core::option::Option::None,
            };
            // A group by a related record holds the records of one foreign key.
            let group_column = table.summarized_group(query).and_then(|name| {
                match table.group_order(query).and_then(|group| group.relation) {
                    ::core::option::Option::Some(relation) => foreign_key(relation).map(|field| field.name),
                    ::core::option::Option::None => ::core::option::Option::Some(name),
                }
            });
            if let (::core::option::Option::Some(groups), ::core::option::Option::Some(group_column)) = (groups, group_column)
            {
                let values = ::laravel::task::map(group_values, 4, |value| async move {
                    let condition = match value {
                        Value::Null => ::core::option::Option::Some(column(group_column).is_null()),
                        value => literal(group_column, value).map(|value| column(group_column).eq(value)),
                    };
                    match condition {
                        ::core::option::Option::Some(condition) => {
                            table.summarize(::core::clone::Clone::clone(matching).filter(condition)).await
                        }
                        ::core::option::Option::None => ::core::result::Result::Ok(::core::default::Default::default()),
                    }
                })
                .await?;
                for (group, values) in groups.iter_mut().zip(values) {
                    group.summaries = values
                        .into_iter()
                        .map(|(name, kinds)| (name, Value::Object(kinds.into_iter().collect())))
                        .collect();
                }
            }
            ::core::result::Result::Ok(::halogen::schema::props::TableSummaries { page, all })
        }

        /// `builder`'s records in `sort`'s order. A function rather than a method of `Sort`, so that a
        /// struct that isn't a model stays one error.
        fn in_order(
            mut builder: ::laravel::db::Builder<ResourceModel>,
            sort: &Sort,
        ) -> ::laravel::db::Builder<ResourceModel> {
            for level in &sort.levels {
                builder = match &level.by {
                    By::Column => order(builder, &level.name, level.direction, level.ordering, &sort.trash),
                    By::Method(name) => sort_method(builder, name, level.direction),
                    By::Relevance(relevance) => builder.order_by(::core::clone::Clone::clone(relevance).order(level.direction)),
                    By::Labels(values) => {
                        // The records of the first label first, each label's a run of its own.
                        let values: ::std::vec::Vec<&Value> = match level.direction {
                            ::laravel::db::Direction::Asc => values.iter().collect(),
                            ::laravel::db::Direction::Desc => values.iter().rev().collect(),
                        };
                        values.into_iter().fold(builder, |builder, value| {
                            match literal(&level.name, ::core::clone::Clone::clone(value)) {
                                ::core::option::Option::Some(value) => builder.order_by(
                                    ::laravel::db::expr(sort_target(&level.name, ::core::option::Option::None, &sort.trash).eq(value))
                                        .order(::laravel::db::Direction::Desc),
                                ),
                                ::core::option::Option::None => builder,
                            }
                        })
                    }
                };
            }
            builder
        }

        /// The order of a table's group and sort: the group's labels and column, and a group by a
        /// related record's foreign key, then each level of the sort, by its columns or its `#[sort(name)]` method, in its own direction and beyond
        /// it as its `ordering` says, then the key unless a level holds it. The key breaks ties, so
        /// that every record has one place in the order and pages neither repeat nor skip records
        /// that sort alike. A count leaves out the related records in `trash`.
        #[derive(Clone)]
        struct Sort {
            levels: ::std::vec::Vec<Level>,
            trash: RelatedTrash,
        }

        /// A level of a `Sort`.
        #[derive(Clone)]
        struct Level {
            name: ::std::string::String,
            direction: ::laravel::db::Direction,
            ordering: ::core::option::Option<Ordering>,
            by: By,
        }

        /// What orders the records by a level of a `Sort`.
        #[derive(Clone)]
        enum By {
            /// The column of the level's name, as `order` orders it.
            Column,
            /// The resource's `#[sort(name)]` method of this name.
            Method(&'static str),
            /// Whether the column of the level's name holds each of these values, in turn: a
            /// group's labels.
            Labels(::std::vec::Vec<Value>),
            /// How relevant each record is to a full-text search, as `relevance` gives it.
            Relevance(::laravel::db::Expr),
        }

        impl Sort {
            /// The order that `query` asks of `table`: its group's, then its sort's, then the key's,
            /// whose counts leave out the related records in `trash`.
            fn of(
                table: &::halogen::table::Table<ResourceModel>,
                query: &::halogen::macro_support::TableQuery,
                trash: RelatedTrash,
            ) -> ::laravel::Result<Self> {
                use ::laravel::db::Direction;
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                let direction = |descending: bool| if descending { Direction::Desc } else { Direction::Asc };
                // A cursor compares the columns as they are, so a cursor-paginated table orders by
                // them alone, never by an expression.
                let cursor = table.pagination_mode().is_cursor();
                let driver = connection()?.driver();
                let ordering = |sort: &str| {
                    (!cursor).then(|| Ordering {
                        nulls: table.sort_nulls(sort),
                        collation: table.sort_collation(sort),
                        driver,
                    })
                };
                let mut levels: ::std::vec::Vec<Level> = ::std::vec::Vec::new();
                let column_level = |levels: &[Level], name: &str| {
                    levels.iter().any(|level| matches!(level.by, By::Column) && level.name == name)
                };
                if let ::core::option::Option::Some(group) = table.group_order(query) {
                    let group_direction = direction(group.descending);
                    if !group.labels.is_empty() {
                        levels.push(Level {
                            name: group.column.into(),
                            direction: group_direction,
                            ordering: ::core::option::Option::None,
                            by: By::Labels(group.labels),
                        });
                    }
                    levels.push(Level {
                        name: group.column.into(),
                        direction: group_direction,
                        ordering: ordering(group.column),
                        by: By::Column,
                    });
                    // Two related records of one title are two groups.
                    if let ::core::option::Option::Some(foreign) = group.relation.and_then(foreign_key) {
                        levels.push(Level {
                            name: foreign.name.into(),
                            direction: group_direction,
                            ordering: ::core::option::Option::None,
                            by: By::Column,
                        });
                    }
                }
                // A full-text search orders what it finds by relevance, while the list asks for no sort.
                if let ::core::option::Option::Some(search) = &query.search
                    && query.sort.is_empty()
                    && table.orders_by_relevance(::core::option::Option::Some(search))
                    && let ::core::option::Option::Some((relevance, direction)) = relevance(table, search)?
                {
                    levels.push(Level {
                        name: ::std::string::String::from("relevance"),
                        direction,
                        ordering: ::core::option::Option::None,
                        by: By::Relevance(relevance),
                    });
                }
                for level in &query.sort {
                    match table.sort_target(&level.name) {
                        ::core::option::Option::Some(::halogen::table::SortTarget::Columns(names)) => {
                            for name in names {
                                if !column_level(&levels, name) {
                                    levels.push(Level {
                                        name: name.into(),
                                        direction: direction(level.descending),
                                        ordering: ordering(&level.name),
                                        by: By::Column,
                                    });
                                }
                            }
                        }
                        ::core::option::Option::Some(::halogen::table::SortTarget::Method(method)) => {
                            levels.push(Level {
                                name: method.into(),
                                direction: direction(level.descending),
                                ordering: ::core::option::Option::None,
                                by: By::Method(method),
                            });
                        }
                        ::core::option::Option::None => {}
                    }
                }
                if !column_level(&levels, key) {
                    let last = levels.last().map_or(Direction::Asc, |level| level.direction);
                    levels.push(Level {
                        name: key.into(),
                        direction: last,
                        ordering: ::core::option::Option::None,
                        by: By::Column,
                    });
                }
                ::core::result::Result::Ok(Self { levels, trash })
            }

            /// Whether the order is by columns alone, which a keyset can page after a record by.
            fn is_keyset(&self) -> bool {
                self.levels.iter().all(|level| matches!(level.by, By::Column))
            }

            /// The order reversed, each level's direction and NULL order the other way round,
            /// which reads the last records of a keyset order first.
            fn reversed(&self) -> Self {
                use ::halogen::table::Nulls;
                use ::laravel::db::Direction;
                let levels = self
                    .levels
                    .iter()
                    .map(|level| Level {
                        direction: match level.direction {
                            Direction::Asc => Direction::Desc,
                            Direction::Desc => Direction::Asc,
                        },
                        ordering: level.ordering.map(|ordering| Ordering {
                            nulls: match ordering.nulls {
                                Nulls::First => Nulls::Last,
                                Nulls::Last => Nulls::First,
                            },
                            ..ordering
                        }),
                        ..::core::clone::Clone::clone(level)
                    })
                    .collect();
                Self {
                    levels,
                    trash: ::core::clone::Clone::clone(&self.trash),
                }
            }

            /// The condition that a record comes after `model` in this order, as the records of the
            /// next page of a keyset do: on the first column where they differ, it sorts after
            /// `model`'s, by the column's direction and its NULL order. An error when `model` didn't
            /// load the value of a column, such as a count, or `titles` lacks a relationship's.
            fn after(&self, model: &ResourceModel, titles: &RelatedTitles) -> ::laravel::Result<::laravel::db::Condition> {
                self.after_values(|name| sort_value(model, name, titles))
            }

            /// The condition that a record comes after the one whose value in each level's
            /// column `value` gives, as `after` tells it.
            fn after_values(
                &self,
                value: impl Fn(&str) -> ::laravel::Result<::core::option::Option<::laravel::db::Expr>>,
            ) -> ::laravel::Result<::laravel::db::Condition> {
                use ::halogen::table::Nulls;
                let mut ties: ::std::vec::Vec<::laravel::db::Condition> = ::std::vec::Vec::new();
                let mut after: ::std::vec::Vec<::laravel::db::Condition> = ::std::vec::Vec::new();
                for level in &self.levels {
                    let (name, ordering) = (level.name.as_str(), level.ordering);
                    let target = sort_target(name, ordering, &self.trash);
                    let value = value(name)?;
                    let later = |value: ::laravel::db::Expr| match level.direction {
                        ::laravel::db::Direction::Asc => target.clone().gt(value),
                        ::laravel::db::Direction::Desc => target.clone().lt(value),
                    };
                    let nulls = ordering.filter(|_| is_nullable(name)).map(|ordering| ordering.nulls);
                    let next = match (value.clone(), nulls) {
                        (::core::option::Option::Some(value), ::core::option::Option::None) => {
                            ::core::option::Option::Some(later(value))
                        }
                        (::core::option::Option::Some(value), ::core::option::Option::Some(Nulls::Last)) => {
                            ::core::option::Option::Some(target.clone().is_null() | later(value))
                        }
                        (::core::option::Option::Some(value), ::core::option::Option::Some(Nulls::First)) => {
                            ::core::option::Option::Some(target.clone().is_not_null() & later(value))
                        }
                        (::core::option::Option::None, ::core::option::Option::Some(Nulls::First)) => {
                            ::core::option::Option::Some(target.clone().is_not_null())
                        }
                        (::core::option::Option::None, _) => ::core::option::Option::None,
                    };
                    if let ::core::option::Option::Some(next) = next {
                        after.push(::laravel::db::all(ties.iter().cloned().chain([next])));
                    }
                    ties.push(match value {
                        ::core::option::Option::Some(value) => target.eq(value),
                        ::core::option::Option::None => target.is_null(),
                    });
                }
                ::core::result::Result::Ok(::laravel::db::any(after))
            }
        }

        /// The pages of `matching`'s records in `sort`'s order, `CHUNK_SIZE` at a time, with the
        /// relations of the `shown` columns, and each page's related records' titles in `titles`,
        /// which hold the page's until the next one is read: each page starts after the last record
        /// of the page before it, a keyset on the sort's columns and the key, so that reading a page
        /// costs the same however far into the records it is.
        fn keyset_pages(
            matching: ::laravel::db::Builder<ResourceModel>,
            sort: Sort,
            shown: ::std::vec::Vec<::std::string::String>,
            (slug, titles): (::std::string::String, ::std::sync::Arc<::std::sync::Mutex<RelatedTitles>>),
        ) -> ::laravel::stream::BoxStream<'static, ::laravel::Result<::std::vec::Vec<ResourceModel>>> {
            ::std::boxed::Box::pin(::laravel::stream::try_stream! {
                // A page loads what its sort's columns read of the last record beside what it shows.
                let mut loaded: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                for level in sort.levels.iter().filter(|level| matches!(level.by, By::Column)) {
                    if !loaded.contains(&level.name.as_str()) {
                        loaded.push(&level.name);
                    }
                }
                let mut after: ::core::option::Option<::laravel::db::Condition> = ::core::option::Option::None;
                // An order through a method or a group's labels has no keyset: its pages start at
                // an offset.
                let mut offset = 0;
                loop {
                    let mut builder = eager(::core::clone::Clone::clone(&matching), &loaded, &sort.trash);
                    if let ::core::option::Option::Some(after) = after.take() {
                        builder = builder.filter(after);
                    }
                    let mut page = in_order(builder, &sort).limit(::halogen::export::CHUNK_SIZE);
                    if !sort.is_keyset() {
                        page = page.offset(offset);
                    }
                    let page: ::std::vec::Vec<ResourceModel> =
                        ::halogen::macro_support::Trace::new(&slug, "export").query(page.get()).await?;
                    let ::core::option::Option::Some(last) = page.last() else {
                        break;
                    };
                    let is_last = (page.len() as u64) < ::halogen::export::CHUNK_SIZE;
                    offset += ::halogen::export::CHUNK_SIZE;
                    let read = related_titles(&page, &loaded).await?;
                    if sort.is_keyset() {
                        after = ::core::option::Option::Some(sort.after(last, &read)?);
                    }
                    // The export writes a page's rows before it asks for the next page.
                    *titles.lock().unwrap_or_else(::std::sync::PoisonError::into_inner) = read;
                    yield page;
                    if is_last {
                        break;
                    }
                }
            })
        }

        /// The value of `model`'s column `name` that a sort orders it by, bound as the column's type,
        /// or `None` for NULL: the model's own column, a relationship's column from its related
        /// record's title in `titles`, or a count from its loaded count.
        fn sort_value(
            model: &ResourceModel,
            name: &str,
            titles: &RelatedTitles,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Expr>> {
            let _ = titles;
            #relation_sort_values
            let ::core::option::Option::Some(column) =
                <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
            else {
                return ::core::result::Result::Err(::laravel::Error::msg(::std::format!(
                    "{} can't page after a record by `{name}`, which isn't one of its columns",
                    ::core::stringify!(#resource),
                )));
            };
            let value = (column.value)(model).into_owned();
            ::core::result::Result::Ok((!is_null(&value)).then(|| ::laravel::db::expr(value)))
        }

        /// How a sort orders a column beyond its direction (D41).
        #[derive(Clone, Copy)]
        struct Ordering {
            nulls: ::halogen::table::Nulls,
            collation: ::halogen::table::Collation,
            driver: ::laravel::db::Driver,
        }

        /// Orders the records by `target`, what the table column `name` orders by as `sort_target`
        /// gives it: the records without a value last, unless `ordering` puts them first. Without an
        /// `ordering`, by the column alone.
        fn ordered(
            builder: ::laravel::db::Builder<ResourceModel>,
            target: ::laravel::db::Expr,
            name: &str,
            direction: ::laravel::db::Direction,
            ordering: ::core::option::Option<Ordering>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            use ::halogen::table::Nulls;
            use ::laravel::db::Direction;
            // Postgres puts NULLs last going up and first going down, and MySQL, MariaDB and
            // SQLite the other way round, so the records without a value are ordered apart
            // first, until the query builder orders NULLs itself (U22).
            let builder = match ordering.filter(|_| is_nullable(name)) {
                ::core::option::Option::Some(Ordering { nulls, .. }) => {
                    let first = match nulls {
                        Nulls::First => Direction::Desc,
                        Nulls::Last => Direction::Asc,
                    };
                    builder.order_by(::laravel::db::expr(target.clone().is_null()).order(first))
                }
                ::core::option::Option::None => builder,
            };
            builder.order_by(target.order(direction))
        }

        /// `column`, the table column `name` as the query names it, as a sort compares it: text in
        /// the collation that `ordering` asks for (D41), and without an `ordering`, the column alone.
        fn collated(column: &str, name: &str, ordering: ::core::option::Option<Ordering>) -> ::laravel::db::Expr {
            use ::halogen::table::Collation;
            use ::laravel::db::{Driver, col};
            let ::core::option::Option::Some(Ordering { collation, driver, .. }) = ordering else {
                return col(column);
            };
            let collate = match (collation, driver) {
                (Collation::CaseInsensitive, Driver::Sqlite) => "nocase",
                (Collation::Binary, Driver::Postgres) => "\"C\"",
                (Collation::Binary, Driver::MySql | Driver::MariaDb) => "utf8mb4_bin",
                _ => "",
            };
            if collate.is_empty() || !is_text(name) {
                return col(column);
            }
            let quoted = quote_column(driver, column);
            ::laravel::db::Expr::from(::laravel::db::raw!(::laravel::db::AssertSqlSafe(::std::format!("{quoted} collate {collate}"))))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_and_the_order_are_the_resources() {
        let resource = quote!(PostResource);
        let pages = pages(&quote!(), &resource, &quote!(), &quote!(User)).to_string();
        assert!(pages.contains("async fn rows"), "{pages}");
        assert!(pages.contains("PostResource"), "{pages}");
        let sorting = sorting(&quote!(), &quote!(), &quote!(), &resource, &quote!(User)).to_string();
        assert!(sorting.contains("async fn paginate"), "{sorting}");
        assert!(sorting.contains("struct Sort"), "{sorting}");
    }

    #[test]
    fn a_group_by_a_related_record_orders_and_keys_its_groups_by_the_foreign_key() {
        let sorting = sorting(&quote!(), &quote!(), &quote!(), &quote!(PostResource), &quote!(User)).to_string();
        assert_eq!(
            sorting.matches("group . relation . and_then (foreign_key)").count(),
            2,
            "{sorting}"
        );
        assert!(sorting.contains("loaded . push (group . column)"), "{sorting}");
    }
}
