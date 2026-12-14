//! The panel's global search over a resource's records.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, ImplItem, LitStr};

use super::search::engine_mode;
use crate::args::{Args, GlobalColumn};

/// The global search's code: the items beside the resource, and its methods of `Resource`.
pub(super) struct GlobalSearchCode {
    pub(super) items: TokenStream,
    pub(super) methods: TokenStream,
}

/// The hooks that tune a resource's global search, each an optional function of its `impl`.
pub(super) const GLOBAL_SEARCH_HOOKS: [&str; 5] = [
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
];

/// The resource's global search (P12), which `globally_searchable_attributes` opts into: its
/// columns, typed against the model and its `#[belongs_to]` relations, and `search`, which searches
/// as the list does and keeps the records the policy lets the user `view` or `update`. A nested
/// resource searches in `search_nested` instead, under the parent records of the parent resource's
/// query scope that its policy lets the user `view`, and links each result under its parent record.
pub(super) fn global_search(
    args: &Args,
    resource: &Ident,
    user: &syn::Path,
    items: &[ImplItem],
    is_manager: bool,
) -> syn::Result<GlobalSearchCode> {
    let hook = |name: &str| {
        items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let Some(global) = &args.global_search else {
        if let Some(function) = GLOBAL_SEARCH_HOOKS.iter().find_map(|name| hook(name)) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                "this hook tunes the global search, which the resource opts into with \
                 `globally_searchable_attributes = [..]`",
            ));
        }
        return Ok(GlobalSearchCode {
            items: TokenStream::new(),
            methods: TokenStream::new(),
        });
    };
    // The engine matches a term in every text field of the model's index, so the search asks it only
    // when each of those is a column that the user may search, and otherwise searches the columns.
    let engine_covers = match hook("table").and_then(engine_mode) {
        Some(_) => quote! {
            ::laravel::search::Index::of::<ResourceModel>()
                .fields
                .iter()
                .filter(|field| field.text.is_some())
                .all(|field| {
                    columns
                        .iter()
                        .any(|column| column.relation().is_none() && column.name() == field.name)
                })
        },
        None => quote!(false),
    };
    if is_manager {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "a relation manager's records are searched through their own resource",
        ));
    }
    for name in GLOBAL_SEARCH_HOOKS {
        if let Some(function) = hook(name)
            && function.sig.asyncness.is_some()
        {
            return Err(syn::Error::new_spanned(
                function.sig.asyncness,
                format!("`{name}` reads the record or builds the query rather than running it, so it isn't `async`"),
            ));
        }
    }
    let call = |name: &str, arguments: TokenStream, default: TokenStream| match hook(name) {
        Some(function) => {
            let name = &function.sig.ident;
            quote_spanned!(name.span()=> #resource::#name(#arguments))
        }
        None => default,
    };
    let mut columns = Vec::new();
    let mut belongs_to = Vec::new();
    let mut relation_conditions = Vec::new();
    for column in &global.columns {
        match column {
            GlobalColumn::Model(column) => columns.push(quote_spanned!(column.span()=>
                ::halogen::global_search::GlobalSearchColumn::new::<ResourceModel, _>(ResourceModel::#column)
            )),
            GlobalColumn::Relation { relation, related } => {
                let crate::columns::RelatedColumn { model, column } = related;
                let name = LitStr::new(&relation.unraw().to_string(), relation.span());
                columns.push(quote_spanned!(relation.span()=>
                    ::halogen::global_search::GlobalSearchColumn::relationship::<ResourceModel, _, _, _>(
                        ResourceModel::#relation,
                        #name,
                        #model::#column,
                    )
                ));
                // A `#[belongs_to]` relation holds one related record, whose column a record
                // matches; any other kind of relation fails to compile here.
                belongs_to.push(quote_spanned!(relation.span()=>
                    let _: &::laravel::model::BelongsTo<_> = &model.#relation;
                ));
                relation_conditions.push(quote_spanned!(relation.span()=>
                    if column.relation() == ::core::option::Option::Some(#name)
                        && column.name() == ::laravel::model::Column::name(&#model::#column)
                    {
                        return (&GlobalRelated(ResourceModel::#relation, #model::#column)).condition(term, folded, mode);
                    }
                ));
            }
        }
    }
    let limit = global
        .results_limit
        .as_ref()
        .map(|limit| quote!(.results_limit(#limit)));
    let sort = global.sort.as_ref().map(|sort| quote!(.sort(#sort)));
    let split = global.split_terms.map(|split| match split {
        true => quote!(.split_search_terms()),
        false => quote!(.without_split_search_terms()),
    });
    let modify = call(
        "modify_global_search_query",
        quote!(builder, search),
        quote!({
            let _ = search;
            builder
        }),
    );
    let title = call(
        "global_search_result_title",
        quote!(record),
        quote!(::halogen::ResourceIdentity::<#user>::record_title(
            self,
            &::halogen::ErasedRecord::new(::halogen::ResourceIdentity::<#user>::slug(self), record),
        )?),
    );
    let details = call(
        "global_search_result_details",
        quote!(record),
        quote!(::std::vec::Vec::new()),
    );
    let url = call(
        "global_search_result_url",
        quote!(record),
        quote!(::core::option::Option::None),
    );
    let actions = call(
        "global_search_result_actions",
        TokenStream::new(),
        quote!(::std::vec::Vec::new()),
    );
    let has_view = args.view;
    let belongs_to = (!belongs_to.is_empty()).then(|| {
        quote! {
            let _ = |model: &ResourceModel| {
                #(#belongs_to)*
            };
        }
    });
    let items = quote! {
        impl #resource {
            /// The resource's global search, as its arguments declare it.
            fn global_search_of() -> ::halogen::global_search::GlobalSearch<ResourceModel> {
                #belongs_to
                ::halogen::global_search::GlobalSearch::new([#(#columns),*]) #limit #sort #split
            }
        }

        /// A related column of the global search, which matches a term through its relation when it
        /// is text, told apart as `Lookup` does.
        struct GlobalRelated<R, N, T>(R, ::laravel::model::Column<N, T>);

        trait GlobalRelatedText {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
        }

        impl<R: ::laravel::model::Relation<ResourceModel>, N> GlobalRelatedText for GlobalRelated<R, N, ::std::string::String> {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                ::core::result::Result::Ok(::core::option::Option::Some(::laravel::model::Relation::exists_where(self.0, matches)))
            }
        }

        impl<R: ::laravel::model::Relation<ResourceModel>, N> GlobalRelatedText
            for GlobalRelated<R, N, ::core::option::Option<::std::string::String>>
        {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                ::core::result::Result::Ok(::core::option::Option::Some(::laravel::model::Relation::exists_where(self.0, matches)))
            }
        }

        trait GlobalRelatedNothing {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
        }

        impl<R, N, T> GlobalRelatedNothing for &GlobalRelated<R, N, T> {
            fn condition(
                &self,
                _: &str,
                _: bool,
                _: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                ::core::result::Result::Ok(::core::option::Option::None)
            }
        }

        /// The condition that a term of the global search puts on the related column `column`.
        fn global_relation_condition(
            column: &::halogen::global_search::GlobalSearchColumn,
            term: &str,
            folded: bool,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            let _ = (column, term, folded, mode);
            #(#relation_conditions)*
            ::core::result::Result::Ok(::core::option::Option::None)
        }

        /// `builder`'s records that match each term of `search` in one of `columns`, the columns of
        /// `global` that the user may search, in the table's search mode: a full-text table's index,
        /// ordered by relevance, when `columns` hold the text columns that it covers, and the
        /// engine's records for a table that searches its model's search engine, when every field
        /// that the engine matches is one of `columns`.
        async fn global_searched(
            builder: ::laravel::db::Builder<ResourceModel>,
            table: &::halogen::table::Table<ResourceModel>,
            global: &::halogen::global_search::GlobalSearch<ResourceModel>,
            columns: &[::halogen::global_search::GlobalSearchColumn],
            search: &str,
        ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
            use ::halogen::table::SearchMode;
            let mode = ::halogen::macro_support::search_mode(&table);
            if SEARCHES_ENGINE && matches!(mode, SearchMode::Engine) && #engine_covers {
                return ::core::result::Result::Ok(engine_searched(builder, table, search).await?.0);
            }
            let index = global.full_text_columns(table, is_text_column);
            let terms = table.search_terms(search);
            let others: ::std::vec::Vec<&str> = columns
                .iter()
                .filter(|column| column.relation().is_none())
                .map(::halogen::global_search::GlobalSearchColumn::name)
                .filter(|name| index.as_ref().is_none_or(|index| !index.contains(name)))
                .collect();
            let related: ::std::vec::Vec<_> = columns.iter().filter(|column| column.relation().is_some()).collect();
            let term_mode = match mode {
                SearchMode::FullText | SearchMode::Engine => SearchMode::Contains,
                mode => mode,
            };
            let mut each_term = ::std::vec::Vec::new();
            for term in &terms {
                let mut conditions = ::std::vec::Vec::new();
                for name in &others {
                    conditions.extend(search_condition(name, term, table.is_search_folded(name), term_mode).await?);
                }
                for column in &related {
                    let key = ::std::format!("{}__{}", column.relation().unwrap_or_default(), column.name());
                    conditions.extend(global_relation_condition(column, term, table.is_search_folded(&key), term_mode)?);
                }
                each_term.push(::laravel::db::any(conditions));
            }
            let ::core::option::Option::Some(index) = index else {
                return ::core::result::Result::Ok(each_term.into_iter().fold(builder, |builder, condition| builder.filter(condition)));
            };
            let mut branches: ::std::vec::Vec<::laravel::db::Condition> =
                full_text_match(table, &index, &terms)?.into_iter().collect();
            if !others.is_empty() || !related.is_empty() {
                branches.push(::laravel::db::all(each_term));
            }
            let builder = builder.filter(::laravel::db::any(branches));
            ::core::result::Result::Ok(match relevance_in(table, &index, search)? {
                ::core::option::Option::Some(relevance) => ranked(builder, &relevance, relevance.direction),
                ::core::option::Option::None => builder,
            })
        }
    };
    // A nested resource's records are those under a parent record of the parent resource's query
    // scope, which one query keeps, and a result is a record whose parent the parent's policy lets the
    // user `view`, linked under that parent.
    let nested = args.parent.as_ref().zip(args.parent_relationship.as_ref());
    let start = match nested {
        Some((_, relation)) => quote! {
            let parents: ::laravel::db::Builder<ParentModel> = parent
                .authorization()
                .scope(
                    ::core::option::Option::Some(user),
                    ::halogen::relation_manager::ModelQuery::new(<ParentModel>::query()),
                )
                .downcast();
            let under_parents = ::laravel::model::Relation::exists_where(
                ResourceModel::#relation,
                <ParentModel as ::laravel::model::Model>::META
                    .key
                    .is_in(parents.select_column(<ParentModel as ::laravel::model::Model>::META.key)),
            );
            let builder = narrow(ResourceModel::query(), ::core::option::Option::Some(user)).filter(under_parents);
        },
        None => quote! {
            let builder = scoped(user, scope);
        },
    };
    let load_parents = nested.map(|(_, relation)| quote!(let builder = builder.with(ResourceModel::#relation);));
    // `Into` reads the parent of a `BelongsTo<Parent>` and of a `BelongsTo<Option<Parent>>` alike.
    let parent_check = nested.map(|(_, relation)| {
        quote! {
            let ::core::option::Option::Some(owner) = record
                .#relation
                .try_loaded()
                .and_then(::core::convert::Into::<::core::option::Option<&ParentModel>>::into)
            else {
                continue;
            };
            let erased = ::halogen::ErasedRecord::new(parent.identity().slug(), owner);
            if !parent.authorization().access(user, &erased, ::halogen::RecordAbility::View).await?.allowed() {
                continue;
            }
        }
    });
    let page_url = match nested {
        Some(_) => quote!(nested_page_url(page, &parent_route_key(owner)?)?),
        None => quote!(<#resource as ::halogen::ModelResource>::page_url(page)?),
    };
    let body = quote! {
        ::std::boxed::Box::pin(async move {
            let global = #resource::global_search_of();
            let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
            let trace = ::halogen::macro_support::Trace::new(slug, "global_search");
            if !::halogen::ResourceAuthorization::<#user>::can_view_any(self, ::core::option::Option::Some(user)).await? {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let table = global.table(self.table.for_user(::core::option::Option::Some(user)).await?);
            let columns = global.columns_for(&table);
            if columns.is_empty() || table.search_terms(search).is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let scope = self.current_scope();
            #start
            let builder = trashed_scope(builder, ::core::option::Option::None);
            let builder = global_searched(builder, &table, &global, &columns, search).await?;
            let builder = #modify.limit(global.limit());
            #load_parents
            let records = trace.query(builder.get()).await?;
            let actions: ::std::vec::Vec<::halogen::action::UrlAction<ResourceModel>> = #actions;
            let actions = global.visible_actions(actions, user).await?;
            let mut results = ::std::vec::Vec::new();
            for record in &records {
                #parent_check
                let can_view = #has_view
                    && allows(scope, user, record, ::halogen::RecordAbility::View).await?.allowed();
                let page = if can_view {
                    ::halogen::ResourcePage::View(record)
                } else if allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed() {
                    ::halogen::ResourcePage::Edit(record)
                } else {
                    continue;
                };
                let page = #page_url;
                let title: ::std::string::String = #title;
                let custom: ::core::option::Option<::std::string::String> = #url;
                let details: ::std::vec::Vec<(::halogen::i18n::Label, ::std::string::String)> = #details;
                results.extend(global.result(slug, record, title, (page, custom), details, &actions));
            }
            ::core::result::Result::Ok(::core::option::Option::Some(::halogen::schema::GlobalSearchResultGroup {
                resource: ::core::option::Option::Some(::std::string::String::from(slug)),
                provider: ::core::option::Option::None,
                label: self.labels.navigation_label.text(),
                results,
            }))
        })
    };
    let searches = match nested {
        Some(_) => quote! {
            fn search<'a>(
                &'a self,
                user: &'a #user,
                search: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
                let _ = (user, search);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(::core::option::Option::None) })
            }

            fn search_nested<'a>(
                &'a self,
                user: &'a #user,
                search: &'a str,
                parent: &'a dyn ::halogen::Resource<#user>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
                #body
            }
        },
        None => quote! {
            fn search<'a>(
                &'a self,
                user: &'a #user,
                search: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
                #body
            }

            fn search_records<'a>(
                &'a self,
                user: &'a #user,
                search: &'a str,
                withheld: &'a [&'static str],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::macro_support::FoundRecord>> {
                ::std::boxed::Box::pin(async move {
                    let global = #resource::global_search_of();
                    let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
                    let trace = ::halogen::macro_support::Trace::new(slug, "global_search");
                    if !::halogen::ResourceAuthorization::<#user>::can_view_any(self, ::core::option::Option::Some(user)).await? {
                        return ::core::result::Result::Ok(::std::vec::Vec::new());
                    }
                    let table = global.table(self.table.for_user(::core::option::Option::Some(user)).await?.withholding(withheld));
                    let columns = global.columns_for(&table);
                    if columns.is_empty() || table.search_terms(search).is_empty() {
                        return ::core::result::Result::Ok(::std::vec::Vec::new());
                    }
                    let scope = self.current_scope();
                    let builder = scoped(user, scope);
                    let builder = trashed_scope(builder, ::core::option::Option::None);
                    let builder = global_searched(builder, &table, &global, &columns, search).await?;
                    let builder = #modify.limit(global.limit());
                    let records = trace.query(builder.get()).await?;
                    let mut found = ::std::vec::Vec::new();
                    for record in &records {
                        let reaches = (#has_view
                            && allows(scope, user, record, ::halogen::RecordAbility::View).await?.allowed())
                            || allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed();
                        if !reaches {
                            continue;
                        }
                        let title: ::std::string::String = #title;
                        let details: ::std::vec::Vec<(::halogen::i18n::Label, ::std::string::String)> = #details;
                        found.push(::halogen::macro_support::FoundRecord {
                            key: route_key(&to_json(record)?)?,
                            title,
                            details: details.into_iter().map(|(label, value)| (label.text(), value)).collect(),
                        });
                    }
                    ::core::result::Result::Ok(found)
                })
            }
        },
    };
    let methods = quote! {
        fn global_search_sort(&self) -> ::core::option::Option<i32> {
            #resource::global_search_of().sort_order()
        }

        #searches
    };
    let parent_route_key = nested.map(|_| {
        quote! {
            /// The route key of `parent`, which names it in the paths of its nested records' pages.
            fn parent_route_key(parent: &ParentModel) -> ::laravel::Result<::std::string::String> {
                let record = ::halogen::macro_support::to_wire(::halogen::json::to_value(parent)?);
                let name = <ParentModel as ::laravel::model::Model>::META.route_key;
                ::halogen::macro_support::option_text(&record[name]).ok_or_else(|| ::laravel::abort(500))
            }
        }
    });
    let items = quote! {
        #items
        #parent_route_key
    };
    Ok(GlobalSearchCode { items, methods })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use crate::resource::self_type;
    use quote::quote;
    use syn::ItemImpl;

    #[test]
    fn the_global_search_asks_the_engine_only_when_it_matches_no_other_column() {
        let search = |table: TokenStream| {
            let args = Args::parse(quote!(
                model = Post,
                policy = PostPolicy,
                globally_searchable_attributes = [Post::title]
            ))
            .unwrap();
            let block: ItemImpl = syn::parse2(quote!(
                impl PostResource {
                    fn table(table: Table<Post>) -> Table<Post> {
                        #table
                    }
                }
            ))
            .unwrap();
            let resource = self_type(&block, "halogen::resource", "PostResource").unwrap().clone();
            let code = global_search(&args, &resource, &syn::parse_quote!(User), &block.items, false).unwrap();
            code.items.to_string()
        };
        let engine = search(quote!(table.search_mode(SearchMode::Engine)));
        assert!(
            engine.contains("Index :: of :: < ResourceModel > ()") && engine.contains("field . text . is_some ()"),
            "{engine}"
        );
        let columns = search(quote!(table));
        assert!(
            columns.contains("SEARCHES_ENGINE && matches ! (mode , SearchMode :: Engine) && false"),
            "{columns}"
        );
    }

    #[test]
    fn a_nested_resource_searches_under_the_parent_records_that_the_user_may_view() {
        let args = Args::parse(quote!(
            model = AgendaItem,
            policy = AgendaItemPolicy,
            parent = MeetupResource,
            parent_relationship = AgendaItem::meetup,
            globally_searchable_attributes = [AgendaItem::title]
        ))
        .unwrap();
        let block: ItemImpl = syn::parse2(quote!(impl AgendaItemResource {})).unwrap();
        let resource = self_type(&block, "halogen::resource", "AgendaItemResource")
            .unwrap()
            .clone();
        let code = global_search(&args, &resource, &syn::parse_quote!(User), &block.items, false).unwrap();
        let methods = code.methods.to_string();
        let (search, nested) = methods.split_once("fn search_nested").expect(&methods);
        assert!(!search.contains("scoped (user , scope)"), "{search}");
        for part in [
            "parent . authorization () . scope (:: core :: option :: Option :: Some (user)",
            "Relation :: exists_where (ResourceModel :: meetup",
            "let builder = builder . with (ResourceModel :: meetup)",
            "record . meetup . try_loaded ()",
            "parent . authorization () . access (user , owner , :: halogen :: RecordAbility :: View)",
            "nested_page_url (page , & parent_route_key (owner) ?)",
        ] {
            assert!(nested.contains(part), "expected `{part}` in {nested}");
        }
        assert!(code.items.to_string().contains("fn parent_route_key"));
    }
}
