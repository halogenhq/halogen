//! The relation columns of a table and the relationship entries of an infolist: the relations
//! that a list and a View page load, and the values that their rows carry.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Ident, LitStr};

use crate::columns::{EntryRelation, RelatedColumn, RelationColumn, RelationValue};

/// The `EntryRelation` that an infolist's relationship entry shows: a column of its related records,
/// read from their JSON as a relation column's is, or the records themselves.
pub(super) fn entry_relation(entry: &EntryRelation) -> TokenStream {
    let span = entry.relation.span();
    let relation = &entry.relation;
    let key = LitStr::new(&entry.key(), span);
    match &entry.column {
        Some(RelatedColumn { model, column }) => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::column(
                ResourceModel::#relation,
                #model::#column,
                #key,
                |model: &ResourceModel| {
                    ::halogen::json::to_value(model.#relation.try_loaded()).map_or(Value::Null, ::halogen::macro_support::to_wire)
                },
            )
        ),
        None => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::records(
                ResourceModel::#relation,
                #key,
                |model: &ResourceModel| model.#relation.try_loaded().unwrap_or_default(),
            )
        ),
    }
}

/// `load_entry_relations`, which loads the relations that the infolist's relationship entries show
/// into the record of the View page, one query each, when the page shows them, and `entry_relations`,
/// which names them with their related models. A relation whose related model has a resource in the
/// panel loads through it, as a relationship column or select does: only the records of its `query`
/// scope, and none for a user whom its policy doesn't allow to `view_any`.
pub(super) fn load_entry_relations(user: &syn::Path, entries: &[EntryRelation]) -> TokenStream {
    let mut relations: Vec<&Ident> = Vec::new();
    for entry in entries {
        if !relations.contains(&&entry.relation) {
            relations.push(&entry.relation);
        }
    }
    let name = |relation: &Ident| LitStr::new(&relation.unraw().to_string(), relation.span());
    let loads = relations.iter().map(|relation| {
        let name = name(relation);
        quote_spanned!(relation.span()=>
            if infolist.shows_relation(ResourceModel::#relation, section) {
                match related.iter().find(|(relation, _)| *relation == #name) {
                    ::core::option::Option::Some((_, resource)) => {
                        if resource.authorization().can_view_any(user).await? {
                            let scoped = ::laravel::model::Relation::query(ResourceModel::#relation, |query| {
                                resource.authorization().scope(user, ::halogen::relation_manager::ModelQuery::new(query)).downcast()
                            });
                            ::laravel::model::ModelList::load(::core::slice::from_mut(&mut *model), scoped).await?;
                        } else {
                            // The resource's own query may have loaded the relation already.
                            model.#relation = ::core::default::Default::default();
                        }
                    }
                    ::core::option::Option::None => {
                        ::laravel::model::ModelList::load(::core::slice::from_mut(&mut *model), ResourceModel::#relation)
                            .await?;
                    }
                }
            }
        )
    });
    let types = relations.iter().map(|relation| {
        let name = name(relation);
        quote_spanned!(relation.span()=> (#name, related_model(ResourceModel::#relation)))
    });
    let related_model = (!relations.is_empty()).then(|| {
        quote! {
            fn related_model<R: ::laravel::model::Relation<ResourceModel>>(_: R) -> ::core::any::TypeId {
                ::core::any::TypeId::of::<R::Related>()
            }
        }
    });
    quote! {
        /// Loads into the record the relations that the infolist's relationship entries show with the
        /// record, or with the lazy section whose key is `section`, through their related models'
        /// resources in `related`.
        async fn load_entry_relations(
            model: &mut ResourceModel,
            infolist: &::halogen::entries::Infolist<ResourceModel>,
            section: ::core::option::Option<&str>,
            user: ::core::option::Option<&#user>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<()> {
            let _ = (&model, infolist, section, user, related);
            #(#loads)*
            ::core::result::Result::Ok(())
        }

        /// The relations of the infolist's relationship entries, with their related models.
        fn entry_relations() -> ::std::vec::Vec<(&'static str, ::core::any::TypeId)> {
            #related_model
            ::std::vec![#(#types),*]
        }
    }
}

/// The code of a table's relation columns.
pub(super) struct Relations {
    /// The `RelationKey`s that name the columns, which `new` builds the table with.
    pub(super) keys: Vec<TokenStream>,
    /// `eager`, `relation_values`, `order`, `joined`, `sort_target`, `foreign_key` and `sort_load`,
    /// and the helpers they and `search_condition` call.
    pub(super) fns: TokenStream,
    /// The branches of `sort_value` for the relationships' columns and the counts.
    pub(super) sort_values: TokenStream,
    /// The checks that `new` runs on the built table: that a relationship's sortable column, and a
    /// group by a related record, has a `#[belongs_to]` relation, whose foreign key the record holds.
    pub(super) boot_checks: TokenStream,
    /// The branches of `is_nullable` for the relationships' columns.
    pub(super) nullable: TokenStream,
    /// The branches of `is_text` for the relationships' columns.
    pub(super) texts: TokenStream,
    /// The names of the count columns, which a cursor can't hold.
    pub(super) counts: Vec<LitStr>,
    /// The branches of `search_condition` for the relationships' columns.
    pub(super) searches: Vec<TokenStream>,
    /// The names of the relationships' columns, which a search can look in.
    pub(super) search_keys: Vec<LitStr>,
}

/// The code that loads, reads, searches and sorts the table's relation columns, and loads and reads
/// the export's `exported` ones, which the table doesn't show. Each column's value comes from its
/// relation field, as in `post.comments.count()`, so a model's `serde(rename_all)` doesn't change its
/// key. A column's relation is the field and the relation method of its name.
pub(super) fn relations(resource: &Ident, columns: &[RelationColumn], exported: &[RelationColumn]) -> Relations {
    let mut keys = Vec::new();
    let mut loads = Vec::new();
    let mut values = Vec::new();
    let mut searches = Vec::new();
    let mut search_keys = Vec::new();
    let mut joins = Vec::new();
    let mut targets = Vec::new();
    let mut sort_loads = Vec::new();
    let mut sort_values = Vec::new();
    let mut checks = Vec::new();
    let mut group_checks = Vec::new();
    let mut nullable = Vec::new();
    let mut texts = Vec::new();
    let mut counts = Vec::new();
    let exported = exported
        .iter()
        .filter(|column| columns.iter().all(|shown| shown.key() != column.key()));
    for (column, is_table) in columns
        .iter()
        .map(|column| (column, true))
        .chain(exported.map(|column| (column, false)))
    {
        let span = column.span();
        let relation = &column.relation;
        let relation_name = LitStr::new(&relation.unraw().to_string(), span);
        let key = LitStr::new(&column.key(), span);
        let name = |related: &RelatedColumn| {
            let RelatedColumn { model, column } = related;
            quote_spanned!(span=> ::laravel::model::Column::name(&#model::#column))
        };
        let (value, load, read) = match &column.value {
            RelationValue::Column(related) => {
                let title = name(related);
                (
                    quote!(Column(#title)),
                    quote_spanned!(span=> with(ResourceModel::#relation)),
                    // A relation to many records, such as tags, holds the column of each.
                    quote_spanned!(span=>
                        ::halogen::macro_support::to_wire(match ::halogen::json::to_value(model.#relation.try_loaded())? {
                            Value::Array(related) => Value::Array(
                                related
                                    .iter()
                                    .map(|related| related.get(#title).cloned().unwrap_or(Value::Null))
                                    .collect(),
                            ),
                            related => related.get(#title).cloned().unwrap_or(Value::Null),
                        })
                    ),
                )
            }
            RelationValue::Count => (
                quote!(Count),
                quote_spanned!(span=> with_count(ResourceModel::#relation)),
                quote_spanned!(span=> Value::from(model.#relation.count())),
            ),
            RelationValue::Exists => (
                quote!(Exists),
                quote_spanned!(span=> with_exists(ResourceModel::#relation)),
                quote_spanned!(span=> Value::from(model.#relation.exists())),
            ),
            RelationValue::Sum(related @ RelatedColumn { model, column }) => (
                {
                    let column = name(related);
                    quote!(Sum(#column))
                },
                quote_spanned!(span=> with_sum(ResourceModel::#relation, #model::#column)),
                quote_spanned!(span=> ::halogen::macro_support::to_wire(::halogen::json::to_value(model.#relation.sum(#model::#column))?)),
            ),
            RelationValue::Avg(related @ RelatedColumn { model, column }) => (
                {
                    let column = name(related);
                    quote!(Avg(#column))
                },
                quote_spanned!(span=> with_avg(ResourceModel::#relation, #model::#column)),
                quote_spanned!(span=> ::halogen::json::to_value(model.#relation.avg(#model::#column))?),
            ),
        };
        keys.push(quote_spanned!(span=>
            ::halogen::table::RelationKey::new(ResourceModel::#relation, ::halogen::table::RelationValue::#value, #key)
        ));
        loads.push(quote!(if shown.contains(&#key) { builder = builder.#load; }));
        values.push(quote! {
            if shown.contains(&#key) {
                values.insert(::std::string::String::from(#key), #read);
            }
        });
        if !is_table {
            continue;
        }
        match &column.value {
            RelationValue::Column(RelatedColumn { model, column }) => {
                searches.push(quote_spanned!(span=>
                    if name == #key {
                        return (&Related(ResourceModel::#relation, #model::#column, #model::query()))
                            .contains(#relation_name, term, folded, mode)
                            .await;
                    }
                ));
                search_keys.push(key.clone());
                // Joined under the column's name, so that a relation to the model's own table, or
                // two relations to one table, don't clash.
                joins.push(quote_spanned!(span=>
                    if name == #key {
                        let related = <#model as ::laravel::model::Model>::META;
                        let foreign = foreign_key(#relation_name).map_or("", |field| field.name);
                        return builder.left_join(
                            ::std::format!("{} as {}", related.table, #key),
                            ::laravel::db::col(::std::format!("{}.{}", #key, related.key.name())).eq(column(foreign)),
                        );
                    }
                ));
                targets.push(quote_spanned!(span=>
                    if name == #key {
                        let column = ::std::format!("{}.{}", #key, ::laravel::model::Column::name(&#model::#column));
                        return collated(&column, name, ordering);
                    }
                ));
                sort_loads.push(quote_spanned!(span=>
                    if name == #key {
                        return builder.with(ResourceModel::#relation);
                    }
                ));
                sort_values.push(quote_spanned!(span=>
                    if name == #key {
                        let ::core::option::Option::Some(related) = model.#relation.try_loaded() else {
                            return ::core::result::Result::Err(::laravel::Error::msg(::std::format!(
                                "{} can't page after a record by `{name}` without its related record",
                                ::core::stringify!(#resource),
                            )));
                        };
                        let title = ::laravel::model::Column::name(&#model::#column);
                        let value = ::halogen::json::to_value(related)?.get(title).cloned().unwrap_or(Value::Null);
                        return ::core::result::Result::Ok((&&Filtered(#model::#column)).literal(value));
                    }
                ));
                checks.push(quote! {
                    if name == #key && foreign_key(#relation_name).is_none() {
                        problems.push(::std::format!(
                            "{} can't sort by `{name}`: a table sorts by a related record's column through a \
                             `#[belongs_to]` relation, whose foreign key the record holds",
                            ::core::stringify!(#resource),
                        ));
                    }
                });
                group_checks.push(quote! {
                    if name == #key && foreign_key(#relation_name).is_none() {
                        problems.push(::std::format!(
                            "{} can't group by `{name}`: a table groups by a related record through a \
                             `#[belongs_to]` relation, whose foreign key the record holds",
                            ::core::stringify!(#resource),
                        ));
                    }
                });
                // A record without a related record has NULL in the joined column.
                nullable.push(quote_spanned!(span=>
                    if column == #key {
                        return (&Nullable(#model::#column)).is_nullable()
                            || foreign_key(#relation_name).is_none_or(|field| !field.required);
                    }
                ));
                texts.push(quote_spanned!(span=>
                    if column == #key {
                        return (&Texts(#model::#column)).is_text();
                    }
                ));
            }
            RelationValue::Count => {
                targets.push(quote_spanned!(span=>
                    if name == #key {
                        return ::laravel::db::expr(::laravel::model::Relation::count(ResourceModel::#relation));
                    }
                ));
                sort_loads.push(quote_spanned!(span=>
                    if name == #key {
                        return builder.with_count(ResourceModel::#relation);
                    }
                ));
                sort_values.push(quote_spanned!(span=>
                    if name == #key {
                        return ::core::result::Result::Ok(::core::option::Option::Some(
                            ::laravel::db::expr(model.#relation.count()),
                        ));
                    }
                ));
                counts.push(key.clone());
            }
            RelationValue::Exists | RelationValue::Sum(_) | RelationValue::Avg(_) => {}
        }
    }

    let has_relationships = !searches.is_empty();
    let search_helpers = has_relationships.then(|| {
        quote! {
            // A relationship's column, which a search looks in through its relation when it is
            // text, told apart as `Lookup` does, with a query of the related model.
            struct Related<R, N: ::laravel::model::Model, T>(R, ::laravel::model::Column<N, T>, ::laravel::db::Builder<N>);

            // The related column is named alone, which the related model's query reads from its own
            // table, even when the relation relates the model's table to itself.
            trait SearchesText {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model> SearchesText
                for Related<R, N, ::std::string::String>
            {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                    related_matches(self.0, &self.2, relation, matches).await.map(::core::option::Option::Some)
                }
            }

            impl<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model> SearchesText
                for Related<R, N, ::core::option::Option<::std::string::String>>
            {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                    related_matches(self.0, &self.2, relation, matches).await.map(::core::option::Option::Some)
                }
            }

            trait SearchesNothing {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<R, N: ::laravel::model::Model, T> SearchesNothing for &Related<R, N, T> {
                async fn contains(
                    &self,
                    _: &str,
                    _: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            }

            /// The records whose related record through `relation` meets `matches`. Through a
            /// `#[belongs_to]` relation, the related records' keys come first, so that the foreign
            /// key's index finds the records, beside the search's other columns, as `fk in (keys)`;
            /// past `MAX_RELATED_MATCHES` of them, and through any other relation, a subquery finds
            /// the records.
            async fn related_matches<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model>(
                relation: R,
                related: &::laravel::db::Builder<N>,
                name: &str,
                matches: ::laravel::db::Condition,
            ) -> ::laravel::Result<::laravel::db::Condition> {
                let max = ::halogen::table::MAX_RELATED_MATCHES;
                if let ::core::option::Option::Some(foreign) = foreign_key(name) {
                    let keys: ::std::vec::Vec<N::Key> = ::core::clone::Clone::clone(related)
                        .filter(::core::clone::Clone::clone(&matches))
                        .limit(max + 1)
                        .pluck(<N as ::laravel::model::Model>::META.key)
                        .await?;
                    if keys.len() as u64 <= max {
                        return ::core::result::Result::Ok(column(foreign.name).is_in(keys));
                    }
                }
                ::core::result::Result::Ok(::laravel::model::Relation::exists_where(relation, matches))
            }
        }
    });
    let (eager, read) = if loads.is_empty() {
        (
            quote!(let _ = shown;),
            quote! {
                let _ = (model, shown);
                ::core::result::Result::Ok(Map::new())
            },
        )
    } else {
        (
            quote! {
                let mut builder = builder;
                #(#loads)*
            },
            quote! {
                let mut values = Map::new();
                #(#values)*
                ::core::result::Result::Ok(values)
            },
        )
    };
    let fns = quote! {
        /// Loads the relations, or their aggregates, of the relation columns that the table or the
        /// export shows.
        fn eager(
            builder: ::laravel::db::Builder<ResourceModel>,
            shown: &[&str],
        ) -> ::laravel::db::Builder<ResourceModel> {
            #eager
            builder
        }

        /// The values of the relation columns that the table or the export shows, by name, from the
        /// record's loaded relations.
        fn relation_values(
            model: &ResourceModel,
            shown: &[&str],
        ) -> ::laravel::Result<Map<::std::string::String, Value>> {
            #read
        }

        /// Orders the records by the column `name`: a relationship's column by joining its table,
        /// and a count by its subquery.
        fn order(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            direction: ::laravel::db::Direction,
            ordering: ::core::option::Option<Ordering>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            let builder = joined(builder, name);
            ordered(builder, sort_target(name, ordering), name, direction, ordering)
        }

        /// `builder` with what a sort by the column `name` reads: a relationship's related table,
        /// joined under the column's name.
        fn joined(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
        ) -> ::laravel::db::Builder<ResourceModel> {
            #(#joins)*
            let _ = name;
            builder
        }

        /// What a sort by the column `name` orders by: a relationship's joined column, a count's
        /// subquery, or the model's column, as `collated` compares it.
        fn sort_target(name: &str, ordering: ::core::option::Option<Ordering>) -> ::laravel::db::Expr {
            #(#targets)*
            collated(&qualified(name), name, ordering)
        }

        /// The column that holds the foreign key of the model's `#[belongs_to]` relation of that
        /// name.
        fn foreign_key(relation: &str) -> ::core::option::Option<&'static ::laravel::model::Field<ResourceModel>> {
            <ResourceModel as ::laravel::model::Model>::META
                .columns
                .iter()
                .find(|column| column.relations.iter().any(|name| *name == relation))
        }

        /// `builder` loading what `sort_value` reads of the column `name`: a relationship's related
        /// record, or a count.
        fn sort_load(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
        ) -> ::laravel::db::Builder<ResourceModel> {
            #(#sort_loads)*
            let _ = name;
            builder
        }

        #search_helpers
    };
    let boot_checks = has_relationships.then(|| {
        quote! {
            for name in table.sortable_columns() {
                #(#checks)*
            }
            for (name, _) in table.group_columns() {
                #(#group_checks)*
            }
        }
    });
    Relations {
        keys,
        fns,
        sort_values: quote!(#(#sort_values)*),
        boot_checks: boot_checks.unwrap_or_default(),
        nullable: quote!(#(#nullable)*),
        texts: quote!(#(#texts)*),
        counts,
        searches,
        search_keys,
    }
}
