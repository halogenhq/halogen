use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Ident;

use super::Declaration;
use super::columns::named_columns;

pub(super) struct Reordering {
    pub(super) items: TokenStream,
    pub(super) methods: TokenStream,
}

pub(super) fn reorder_column(declaration: &Declaration) -> Option<Ident> {
    let table = declaration.function("table")?;
    named_columns(declaration.model, table, "reorderable")
        .into_iter()
        .next()
}

pub(super) fn reordering(declaration: &Declaration) -> syn::Result<Reordering> {
    let Declaration {
        user,
        manager,
        generic_model,
        ..
    } = *declaration;
    let hooks = ["before_reorder", "after_reorder"].map(|name| declaration.function(name));
    let Some(column) = reorder_column(declaration) else {
        if let Some(hook) = hooks.iter().flatten().next() {
            return Err(syn::Error::new_spanned(
                &hook.sig.ident,
                format!(
                    "`{}` runs as the user puts the records in order, which needs `.reorderable(..)` in `table()`",
                    hook.sig.ident
                ),
            ));
        }
        return Ok(Reordering {
            items: TokenStream::new(),
            methods: TokenStream::new(),
        });
    };
    if manager.is_some() {
        return Err(syn::Error::new_spanned(
            &column,
            "a relation manager's table can't keep its records' order: reorder them in the related model's resource",
        ));
    }
    let [before, after] = hooks.map(|hook| match hook {
        Some(hook) => {
            let call = declaration.call(hook);
            quote!(#call(&records, user).await?;)
        }
        None => TokenStream::new(),
    });
    let column_name = quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column));
    // A mass update writes the position alone, with no model hooks, as the order is the list's and not an edit of the
    // record. A model that is one of the host's parameters has no setter or field by its column's name, so its
    // position is written by the column's name, and `after_reorder` reads the records again in their new order.
    let (current, write, moved, read_again) = if generic_model {
        let read_again = (!after.is_empty()).then(|| {
            quote! {
                let parsed = keys
                    .iter()
                    .map(|key| ::halogen::macro_support::parse_key::<RouteKey>(key))
                    .collect::<::laravel::Result<::std::vec::Vec<RouteKey>>>()?;
                let read = ::core::clone::Clone::clone(&matching)
                    .filter(model_facts().route_key_column().is_in(parsed))
                    .get();
                let mut found = trace
                    .query(read)
                    .await?
                    .into_iter()
                    .map(|record| ::core::result::Result::Ok((route_key_of(&record)?, record)))
                    .collect::<::laravel::Result<::std::collections::HashMap<::std::string::String, ResourceModel>>>()?;
                records = keys
                    .iter()
                    .map(|key| found.remove(key).ok_or_else(|| ::laravel::abort(404)))
                    .collect::<::laravel::Result<::std::vec::Vec<ResourceModel>>>()?;
            }
        });
        (
            quote!(::laravel::model::Column::get(&ResourceModel::#column, record)),
            quote!(update_values(::laravel::db::Values::new().set(#column_name, position))),
            TokenStream::new(),
            read_again,
        )
    } else {
        (
            quote!(&record.#column),
            quote!(update().#column(position)),
            quote!(record.#column = position;),
            None,
        )
    };
    Ok(Reordering {
        items: quote! {
            /// The position, from 1, of the record at `index` among `count`, as the type of `column`.
            fn reorder_position<N, T: ::halogen::Position>(
                _: ::laravel::model::Column<N, T>,
                order: &::halogen::table::ReorderColumn,
                index: usize,
                count: usize,
            ) -> ::laravel::Result<T> {
                order
                    .position(index, count)
                    .ok_or_else(|| ::laravel::abort_with(422, "The position doesn't fit the order column."))
            }
        },
        methods: quote! {
            fn reorder<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                keys: ::std::vec::Vec<::std::string::String>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Reordering> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(resource.slug(), "reorder");
                    trace.authorize(resource.reorder_access(user)).await?.authorize()?;
                    let table = ::halogen::macro_support::table_for(&resource.table, ::core::option::Option::Some(user)).await?;
                    if table.is_read_only() {
                        return ::core::result::Result::Err(::laravel::abort(403));
                    }
                    let ::core::option::Option::Some(order) = table.reorder_column() else {
                        return ::core::result::Result::Err(::laravel::abort(404));
                    };
                    ::halogen::macro_support::check_reorder_keys(&keys, table.selection_limit()).await?;
                    let parsed = keys
                        .iter()
                        .map(|key| ::halogen::macro_support::parse_key::<RouteKey>(key))
                        .collect::<::laravel::Result<::std::vec::Vec<RouteKey>>>()?;
                    transaction(true, async move || {
                        let matching = untrashed(scoped(user, scope));
                        let found = ::core::clone::Clone::clone(&matching)
                            .filter(model_facts().route_key_column().is_in(parsed))
                            .lock_for_update()
                            .get();
                        let found = trace.query(found).await?;
                        // A key outside the scope reads as a key that no record has.
                        if found.len() != keys.len() {
                            return ::core::result::Result::Err(::laravel::abort(404));
                        }
                        // Every record of the scope takes a place, so that no two share one.
                        if trace.query(matching.count()).await? != keys.len() as u64 {
                            return ::core::result::Result::Ok(::halogen::macro_support::Reordering::Changed);
                        }
                        let mut found = found
                            .into_iter()
                            .map(|record| ::core::result::Result::Ok((route_key_of(&record)?, record)))
                            .collect::<::laravel::Result<::std::collections::HashMap<::std::string::String, ResourceModel>>>()?;
                        let mut records = keys
                            .iter()
                            .map(|key| found.remove(key).ok_or_else(|| ::laravel::abort(404)))
                            .collect::<::laravel::Result<::std::vec::Vec<ResourceModel>>>()?;
                        #before
                        let count = records.len();
                        let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                        let key = <ResourceModel as ::laravel::model::Model>::META.key;
                        let batch = ::halogen::macro_support::Batch::begin();
                        for (index, record) in records.iter_mut().enumerate() {
                            let position = reorder_position(ResourceModel::#column, &order, index, count)?;
                            let current = #current;
                            if *current == position {
                                continue;
                            }
                            let old = ::halogen::json::to_value(current)?;
                            let write = ResourceModel::query()
                                .filter(key.eq(::core::clone::Clone::clone(key.get(record))))
                                .#write;
                            trace.write(write).await?;
                            #moved
                            ::halogen::macro_support::dispatch_as(::halogen::macro_support::REORDER, ::halogen::events::RecordUpdated {
                                panel: ::core::clone::Clone::clone(&panel),
                                resource: ::std::string::String::from(resource.slug()),
                                key: key_value(record)?,
                                title: resource.reported_title(&::halogen::ErasedRecord::new(resource.slug(), record))?,
                                actor: ::core::clone::Clone::clone(&actor),
                                origin: ::core::clone::Clone::clone(&origin),
                                changes: ::std::vec![::halogen::events::FieldChange {
                                    field: ::std::string::String::from(#column_name),
                                    label: ::core::option::Option::None,
                                    old,
                                    new: ::halogen::json::to_value(position)?,
                                    ..::core::default::Default::default()
                                }],
                            })
                            .await?;
                        }
                        ::core::mem::drop(batch);
                        #read_again
                        #after
                        ::core::result::Result::Ok(::halogen::macro_support::Reordering::Reordered)
                    })
                    .await
                })
            }
        },
    })
}
