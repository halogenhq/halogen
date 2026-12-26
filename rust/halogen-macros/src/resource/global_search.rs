use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, ImplItem, LitStr};

use crate::args::{Args, GlobalColumn};

pub(super) struct GlobalSearchCode {
    pub(super) items: TokenStream,
    pub(super) methods: TokenStream,
}

pub(super) const GLOBAL_SEARCH_HOOKS: [&str; 5] = [
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
];

pub(super) fn global_search(
    args: &Args,
    (resource, user): (&Ident, &syn::Path),
    policy: &TokenStream,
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
    if is_manager {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "a relation manager's records are searched through their own resource",
        ));
    }
    let call = |name: &str, arguments: TokenStream, default: TokenStream| match hook(name) {
        Some(function) => {
            let name = &function.sig.ident;
            quote_spanned!(name.span()=> <#resource as ::halogen::ResourceHooks>::#name(#arguments))
        }
        None => default,
    };
    let mut columns = Vec::new();
    let mut belongs_to = Vec::new();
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
            }
        }
    }
    let limit = global
        .results_limit
        .as_ref()
        .map(|limit| quote!(.results_limit(#limit)));
    let sort = global.sort.as_ref().map(|sort| quote!(.sort(#sort)));
    let split = global.split_terms.map(|split| {
        if split {
            quote!(.split_search_terms())
        } else {
            quote!(.without_split_search_terms())
        }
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
            resource,
            &::halogen::ErasedRecord::new(resource.slug(), record),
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
            fn global_search_of() -> ::halogen::global_search::GlobalSearch {
                #belongs_to
                ::halogen::global_search::GlobalSearch::new([#(#columns),*]) #limit #sort #split
            }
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
                    ::halogen::ModelQuery::new(<ParentModel>::query()),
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
    let searched = |limit: TokenStream| {
        quote! {
            let records = ::halogen::ModelQuery::new(builder);
            let records = ::halogen::macro_support::global_searched(
                model_facts(),
                records,
                &table,
                &global,
                &columns,
                search,
            );
            let builder = records.await?.downcast::<ResourceModel>();
            let records = ::halogen::ModelQuery::new(#modify);
            let records = ::halogen::macro_support::closest_first(
                model_facts(),
                records,
                &table,
                &global,
                &columns,
                search,
            )?;
            let builder = records.downcast::<ResourceModel>().limit(#limit);
        }
    };
    let searched_past_limit = searched(quote!(global.limit() + 1));
    let searched_to_limit = searched(quote!(global.limit()));
    let all_results = match nested {
        Some(_) => quote!(::core::option::Option::None),
        None => quote! {
            match ::halogen::macro_support::all_results(&list, &table, &columns, search) {
                ::core::option::Option::Some(query) if records.len() as u64 > global.limit() => {
                    let list = <#resource as ::halogen::ModelResource>::page_url(::halogen::ResourcePage::Index)?;
                    ::core::option::Option::Some(::std::format!("{list}?{query}"))
                }
                _ => ::core::option::Option::None,
            }
        },
    };
    let body = quote! {
        ::std::boxed::Box::pin(async move {
            let global = #resource::global_search_of();
            let slug = resource.slug();
            let trace = ::halogen::macro_support::Trace::new(slug, "global_search");
            if !::halogen::macro_support::ResourceAuthorization::<#user>::can_view_any(resource, ::core::option::Option::Some(user)).await? {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let list = ::halogen::macro_support::table_for(&resource.table, ::core::option::Option::Some(user)).await?;
            let table = global.table(&list, search);
            let search = search.text;
            let columns = global.columns_for(&table);
            if columns.is_empty() || table.search_terms(search).is_empty() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let scope = self.current_scope();
            #start
            #searched_past_limit
            #load_parents
            let records = trace.query(builder.get()).await?;
            let actions: ::std::vec::Vec<::halogen::action::UrlAction<ResourceModel>> = #actions;
            let actions = global.visible_actions(actions, user).await?;
            let pages = resource.facts.record_pages;
            let mut results = ::std::vec::Vec::new();
            for record in records.iter().take(global.limit() as usize) {
                #parent_check
                let page = if pages.edit
                    && allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed() {
                    ::halogen::ResourcePage::Edit(record)
                } else if pages.view
                    && allows(scope, user, record, ::halogen::RecordAbility::View).await?.allowed() {
                    ::halogen::ResourcePage::View(record)
                } else {
                    continue;
                };
                let page = #page_url;
                let title: ::std::string::String = #title;
                let custom: ::core::option::Option<::std::string::String> = #url;
                let details: ::std::vec::Vec<(::halogen::i18n::Label, ::std::string::String)> = #details;
                let erased = ::halogen::ErasedRecord::new(slug, record);
                results.extend(global.result(&erased, title, (page, custom), details, &actions));
            }
            ::core::result::Result::Ok(::core::option::Option::Some(::halogen::schema::GlobalSearchResultGroup {
                resource: ::core::option::Option::Some(::std::string::String::from(slug)),
                provider: ::core::option::Option::None,
                label: resource.labels.navigation_label.text(),
                all_results_url: #all_results,
                results,
            }))
        })
    };
    let searches = match nested {
        Some(_) => quote! {
            fn search_nested<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                search: ::halogen::global_search::SearchText<'a>,
                parent: &'a dyn ::halogen::Resource<#user>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
                #body
            }
        },
        None => quote! {
            fn search<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                search: ::halogen::global_search::SearchText<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
                #body
            }

            fn search_records<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                search: ::halogen::global_search::SearchText<'a>,
                withheld: &'a [&'static str],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::macro_support::FoundRecord>> {
                ::std::boxed::Box::pin(async move {
                    let global = #resource::global_search_of();
                    let slug = resource.slug();
                    let trace = ::halogen::macro_support::Trace::new(slug, "global_search");
                    if !::halogen::macro_support::ResourceAuthorization::<#user>::can_view_any(resource, ::core::option::Option::Some(user)).await? {
                        return ::core::result::Result::Ok(::std::vec::Vec::new());
                    }
                    let table = ::halogen::macro_support::table_for(&resource.table, ::core::option::Option::Some(user)).await?;
                    let table = global.table(&table.without(withheld), search);
                    let search = search.text;
                    let columns = global.columns_for(&table);
                    if columns.is_empty() || table.search_terms(search).is_empty() {
                        return ::core::result::Result::Ok(::std::vec::Vec::new());
                    }
                    let scope = self.current_scope();
                    let builder = scoped(user, scope);
                    #searched_to_limit
                    let records = trace.query(builder.get()).await?;
                    let mut found = ::std::vec::Vec::new();
                    for record in &records {
                        let reaches = (#policy.declares_view
                            && allows(scope, user, record, ::halogen::RecordAbility::View).await?.allowed())
                            || allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed();
                        if !reaches {
                            continue;
                        }
                        // The resource's title and details may read a field that the client is kept from.
                        let (title, details) = if withheld.is_empty() {
                            let title: ::std::string::String = #title;
                            let details: ::std::vec::Vec<(::halogen::i18n::Label, ::std::string::String)> = #details;
                            (title, details.into_iter().map(|(label, value)| (label.text(), value)).collect())
                        } else {
                            let erased = ::halogen::ErasedRecord::new(resource.slug(), record);
                            (::halogen::macro_support::withheld_title(resource, &erased, withheld)?, ::std::vec::Vec::new())
                        };
                        found.push(::halogen::macro_support::FoundRecord {
                            key: route_key_of(record)?,
                            title,
                            details,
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
                ::halogen::macro_support::route_key::<ParentModel>(&record)
            }
        }
    });
    let items = quote! {
        #items
        #parent_route_key
    };
    Ok(GlobalSearchCode { items, methods })
}
