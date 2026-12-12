//! The order that the user puts a reorderable table's records in: the policy's `reorder`, which
//! decides who may, and the write of each record's position, between the resource's
//! `before_reorder` and `after_reorder`.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::Ident;
use syn::spanned::Spanned;

use super::Declaration;
use super::columns::named_columns;
use super::mode::policy_name;

/// The reordering's code: none for a table that isn't reorderable.
pub(super) struct Reordering {
    /// The items of the expansion's `const` block.
    pub(super) items: TokenStream,
    /// The methods of the `impl Resource`.
    pub(super) methods: TokenStream,
}

/// The column that `table()` keeps its records' order in, as `position` in
/// `.reorderable(Category::position)`.
pub(super) fn reorder_column(declaration: &Declaration) -> Option<Ident> {
    let table = declaration.function("table")?;
    named_columns(declaration.model, table, "reorderable")
        .into_iter()
        .next()
}

pub(super) fn reordering(declaration: &Declaration) -> syn::Result<Reordering> {
    let Declaration {
        args,
        resource,
        user,
        manager,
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
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a resource's policy");
    let policy_name = policy_name(policy);
    let reorder = format_ident!("reorder", span = policy.span());
    // A policy without `reorder` resolves to `PolicyFallback`'s, whose bound fails with a message
    // that names the methods the resource needs.
    let check = quote_spanned!(policy.span()=> ::halogen::macro_support::hooked(
        ::halogen::PolicyAbility::new(#policy_name, "reorder"),
        ::core::option::Option::Some(user),
        check({
            #[allow(unused_imports)]
            use policy_fallback::PolicyFallback as _;
            #policy::#reorder
        }, user),
    ));
    let [before, after] = hooks.map(|hook| match hook {
        Some(hook) => {
            let name = &hook.sig.ident;
            let call = quote!(#resource::#name(&records, user));
            match hook.sig.asyncness {
                Some(_) => quote!(#call.await?;),
                None => quote!(#call?;),
            }
        }
        None => TokenStream::new(),
    });
    let column_name = quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column));
    Ok(Reordering {
        items: quote! {
            /// What the policy's `reorder` says of `user`.
            async fn reorder_access(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                #check.await
            }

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
            fn can_reorder<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
                ::std::boxed::Box::pin(async move {
                    ::core::result::Result::Ok(reorder_access(user).await?.allowed())
                })
            }

            fn reorder<'a>(
                &'a self,
                user: &'a #user,
                keys: ::std::vec::Vec<::std::string::String>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Reordering> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "reorder");
                    trace.authorize(reorder_access(user)).await?.authorize()?;
                    let table = self.table.for_user(::core::option::Option::Some(user)).await?;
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
                        let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                        let matching = untrashed(scoped(user, scope));
                        let found = ::core::clone::Clone::clone(&matching)
                            .filter(column(route_key_name).is_in(parsed))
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
                            .map(|record| ::core::result::Result::Ok((route_key(&to_json(&record)?)?, record)))
                            .collect::<::laravel::Result<::std::collections::HashMap<::std::string::String, ResourceModel>>>()?;
                        let mut records = keys
                            .iter()
                            .map(|key| found.remove(key).ok_or_else(|| ::laravel::abort(404)))
                            .collect::<::laravel::Result<::std::vec::Vec<ResourceModel>>>()?;
                        #before
                        let count = records.len();
                        let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                        let key = <ResourceModel as ::laravel::model::Model>::META.key;
                        for (index, record) in records.iter_mut().enumerate() {
                            let position = reorder_position(ResourceModel::#column, &order, index, count)?;
                            if record.#column == position {
                                continue;
                            }
                            // A mass update writes the position alone, with no model hooks, as
                            // the order is the list's and not an edit of the record.
                            let write = ResourceModel::query()
                                .filter(key.eq(::core::clone::Clone::clone(key.get(record))))
                                .update()
                                .#column(position);
                            trace.write(write).await?;
                            let old = ::halogen::json::to_value(record.#column)?;
                            record.#column = position;
                            ::laravel::event::dispatch(::halogen::events::RecordUpdated {
                                panel: ::core::clone::Clone::clone(&panel),
                                resource: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                                key: key_value(record)?,
                                actor: ::core::clone::Clone::clone(&actor),
                                origin: ::core::clone::Clone::clone(&origin),
                                changes: ::std::vec![::halogen::events::FieldChange {
                                    field: ::std::string::String::from(#column_name),
                                    old,
                                    new: ::halogen::json::to_value(position)?,
                                }],
                            })
                            .await?;
                        }
                        #after
                        ::core::result::Result::Ok(::halogen::macro_support::Reordering::Reordered)
                    })
                    .await
                })
            }
        },
    })
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;
    use crate::resource::declared;

    fn category(extra: TokenStream) -> TokenStream {
        quote!(
            impl CategoryResource {
                fn form(form: Form<Category>) -> Form<Category> {
                    form
                }

                fn table(table: Table<Category>) -> Table<Category> {
                    table
                        .columns((TextColumn::new(Category::name),))
                        .without_pagination()
                        .default_sort(Category::position, SortDirection::Asc)
                        .reorderable(Category::position)
                }

                #extra
            }
        )
    }

    #[test]
    fn a_reorderable_table_writes_its_column_under_the_policys_reorder() {
        let hooks = quote!(
            async fn before_reorder(records: &[Category], user: &User) -> laravel::Result<()> {
                Ok(())
            }

            fn after_reorder(records: &[Category], user: &User) -> laravel::Result<()> {
                Ok(())
            }
        );
        declared(
            quote!(model = Category, policy = CategoryPolicy),
            category(hooks),
            |declaration| {
                assert_eq!(reorder_column(declaration).unwrap(), "position");
                let Reordering { items, methods } = reordering(declaration).unwrap();
                let (items, methods) = (items.to_string(), methods.to_string());
                for expected in [
                    "PolicyAbility :: new (\"CategoryPolicy\" , \"reorder\")",
                    "CategoryPolicy :: reorder",
                    "fn reorder_position",
                ] {
                    assert!(items.contains(expected), "{expected} in {items}");
                }
                for expected in [
                    "fn can_reorder",
                    "fn reorder <",
                    "reorder_position (ResourceModel :: position , & order , index , count)",
                    ". update () . position (position)",
                    "CategoryResource :: before_reorder (& records , user) . await ?",
                    "CategoryResource :: after_reorder (& records , user) ?",
                    "RecordUpdated",
                    "Reordering :: Changed",
                ] {
                    assert!(methods.contains(expected), "{expected} in {methods}");
                }
            },
        );
    }

    #[test]
    fn a_table_that_isnt_reorderable_has_no_reorder_and_no_hooks() {
        let table = quote!(
            impl CategoryResource {
                fn table(table: Table<Category>) -> Table<Category> {
                    table.columns((TextColumn::new(Category::name),))
                }
            }
        );
        declared(
            quote!(model = Category, policy = CategoryPolicy),
            table,
            |declaration| {
                assert!(reorder_column(declaration).is_none());
                assert!(reordering(declaration).unwrap().methods.is_empty());
            },
        );

        let hook = quote!(
            impl CategoryResource {
                fn table(table: Table<Category>) -> Table<Category> {
                    table
                }

                fn after_reorder(records: &[Category], user: &User) -> laravel::Result<()> {
                    Ok(())
                }
            }
        );
        declared(quote!(model = Category, policy = CategoryPolicy), hook, |declaration| {
            let error = reordering(declaration).err().unwrap().to_string();
            assert_eq!(
                error,
                "`after_reorder` runs as the user puts the records in order, which needs `.reorderable(..)` in \
                 `table()`"
            );
        });
    }
}
