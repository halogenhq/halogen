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
    // A model that is one of the host's parameters has no field by its column's name, so `after_reorder` reads the records
    // again in their new order.
    let (current, set, read_again) = if generic_model {
        let read_again = (!after.is_empty()).then(|| {
            quote! {
                let keys = records
                    .iter()
                    .map(route_key_of)
                    .collect::<::laravel::Result<::std::vec::Vec<::std::string::String>>>()?;
                let parsed = keys
                    .iter()
                    .map(|key| ::halogen::macro_support::parse_key::<RouteKey>(key))
                    .collect::<::laravel::Result<::std::vec::Vec<RouteKey>>>()?;
                let read = untrashed(scoped(user, self.current_scope()))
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
            TokenStream::new(),
            read_again,
        )
    } else {
        (quote!(&record.#column), quote!(record.#column = position;), None)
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
            fn arrange<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                records: ::std::vec::Vec<::halogen::ErasedRecord<'static>>,
                order: ::halogen::table::ReorderColumn,
                moved: ::core::option::Option<usize>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let trace = ::halogen::macro_support::Trace::new(resource.slug(), "reorder");
                    let mut records = records
                        .into_iter()
                        .map(::halogen::ErasedRecord::downcast::<ResourceModel>)
                        .collect::<::laravel::Result<::std::vec::Vec<ResourceModel>>>()?;
                    #before
                    let count = records.len();
                    let mut placed = ::std::collections::BTreeMap::new();
                    let mut positions = ::std::vec::Vec::new();
                    for (index, record) in records.iter_mut().enumerate() {
                        let position = reorder_position(ResourceModel::#column, &order, index, count)?;
                        let current = #current;
                        if *current == position {
                            continue;
                        }
                        let new = ::halogen::json::to_value(position)?;
                        positions.push((key_value(record)?, ::core::clone::Clone::clone(&new)));
                        placed.insert(index, ::std::vec![::halogen::events::FieldChange {
                            field: ::std::string::String::from(#column_name),
                            label: ::core::option::Option::None,
                            old: ::halogen::json::to_value(current)?,
                            new,
                            ..::core::default::Default::default()
                        }]);
                        #set
                    }
                    if let ::core::option::Option::Some(top) = placed.keys().next().copied() {
                        let key = <ResourceModel as ::laravel::model::Model>::META.key;
                        let keys: ::std::vec::Vec<_> = placed
                            .keys()
                            .map(|index| ::core::clone::Clone::clone(key.get(&records[*index])))
                            .collect();
                        // A mass update runs no model hooks, as the order is the list's and not an edit of the record.
                        let positions = ::halogen::macro_support::positions::<ResourceModel>(#column_name, &positions)?;
                        trace.write(ResourceModel::query().filter(key.is_in(keys)).update_values(positions)).await?;
                        let moved = moved.unwrap_or(top);
                        placed.entry(moved).or_default();
                        let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                        for (index, changes) in placed {
                            let record = &records[index];
                            let updated = ::halogen::events::RecordUpdated {
                                panel: ::core::clone::Clone::clone(&panel),
                                resource: ::std::string::String::from(resource.slug()),
                                key: key_value(record)?,
                                title: resource.reported_title(&::halogen::ErasedRecord::new(resource.slug(), record))?,
                                actor: ::core::clone::Clone::clone(&actor),
                                origin: ::core::clone::Clone::clone(&origin),
                                changes,
                            };
                            if index == moved {
                                ::halogen::macro_support::dispatch_as(::halogen::macro_support::REORDER, updated).await?;
                            } else {
                                ::halogen::macro_support::dispatch_unlogged(updated).await?;
                            }
                        }
                    }
                    #read_again
                    #after
                    ::core::result::Result::Ok(())
                })
            }
        },
    })
}
