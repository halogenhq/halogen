use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, GenericArgument, Ident, ItemStruct, Path, PathArguments, Type};

use crate::resource::nesting::{UnderParents, under_parents};

const COLUMNS: [&str; 13] = [
    "id",
    "user_id",
    "panel",
    "resource",
    "record_key",
    "record_title",
    "event",
    "batch",
    "tenant",
    "origin",
    "changes",
    "restored_from",
    "created_at",
];

const FIELDS: &str = "`id: Ulid`, `user_id: Option<..>` of the user's key type, `panel: String`, \
                      `resource: Option<String>`, `record_key: Option<String>`, \
                      `record_title: Option<String>`, `event: String`, `batch: Option<String>`, `tenant: Option<String>`, \
                      `origin: Option<Json<halogen::events::Origin>>`, \
                      `changes: Json<Vec<halogen::events::FieldChange>>`, `restored_from: Option<String>` and \
                      `created_at: Timestamp`";

#[derive(FromDeriveInput)]
#[darling(attributes(activity_log), supports(struct_named))]
struct Args {
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let user = Args::from_derive_input(&input)?.user.user();
    let model: ItemStruct = syn::parse2(item)?;
    let (user_key, created_at) = column_types(&model)?;
    let ident = &model.ident;
    let store = quote!(::halogen::activity_log);
    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);

    let forget_user = crate::forget::forget_user(
        &user,
        &[quote! {{
            let nobody: ::core::option::Option<#user_key> = ::core::option::Option::None;
            let theirs = #ident::query().filter(#ident::user_id.eq(::core::clone::Clone::clone(&user)));
            ::laravel::model::update!(theirs { user_id: nobody }).await?
        }}],
    );

    Ok(quote! {
        impl ::halogen::store::ActivityLogStore<#user> for #ident {
            async fn record(activity: #store::NewActivity) -> ::laravel::Result<()> {
                let #store::NewActivity { user, origin, panel, resource, record_key, record_title, event, batch, tenant, changes, restored_from, .. } = activity;
                let user_id: ::core::option::Option<#user_key> = ::halogen::json::from_value(user)?;
                // The panel's own writes, most of them, leave the column empty.
                let origin = (origin != ::halogen::events::Origin::Panel).then_some(::laravel::db::Json(origin));
                let changes = ::laravel::db::Json(changes);
                ::laravel::model::create!(#ident { user_id, panel, resource, record_key, record_title, event, batch, tenant, origin, changes, restored_from }).await?;
                ::core::result::Result::Ok(())
            }

            async fn timeline(
                record: #store::ActivityRecord<'_>,
                per_page: u64,
                cursor_name: &str,
            ) -> ::laravel::Result<#store::ActivityTimelinePage<#user>> {
                let page = #ident::query()
                    .filter(#ident::panel.eq(record.panel))
                    .filter(#ident::resource.eq(record.resource))
                    .filter(#ident::record_key.eq(record.key))
                    .order_by(#ident::id.desc())
                    .cursor_paginate(per_page)
                    .cursor_name(cursor_name)
                    .await?;
                let scroll = ::laravel::inertia::ProvidesScrollMetadata::scroll_metadata(&page);
                let entries = stored(page.into_items()).await?;
                ::core::result::Result::Ok(#store::ActivityTimelinePage::new(entries, scroll))
            }

            async fn list(
                query: &#store::ActivityQuery,
            ) -> ::laravel::Result<::std::vec::Vec<#store::StoredActivity<#user>>> {
                let resources = || #ident::resource.is_in(query.resources.iter().map(::std::string::String::as_str));
                let kept = match (query.resources.is_empty(), query.without_record) {
                    (false, true) => resources() | #ident::resource.is_null(),
                    (false, false) => resources(),
                    (true, true) => #ident::resource.is_null(),
                    (true, false) => return ::core::result::Result::Ok(::std::vec::Vec::new()),
                };
                let mut entries = #ident::query().filter(#ident::panel.eq(query.panel.as_str())).filter(kept);
                if let ::core::option::Option::Some(tenant) = &query.tenant {
                    let own = #ident::tenant.eq(tenant.as_str()) | #ident::tenant.is_null();
                    entries = entries.filter(if query.shared_resources.is_empty() {
                        own
                    } else {
                        own | #ident::resource.is_in(query.shared_resources.iter().map(::std::string::String::as_str))
                    });
                }
                if !query.actors.is_empty() {
                    let actors: ::std::vec::Vec<#user_key> = query
                        .actors
                        .iter()
                        .filter_map(|actor| ::halogen::macro_support::parse_key(actor).ok())
                        .collect();
                    if actors.is_empty() {
                        return ::core::result::Result::Ok(::std::vec::Vec::new());
                    }
                    entries = entries.filter(#ident::user_id.is_in(actors));
                }
                if !query.events.is_empty() {
                    entries = entries.filter(#ident::event.is_in(query.events.iter().map(::std::string::String::as_str)));
                }
                if !query.without_events.is_empty() {
                    entries = entries
                        .filter(#ident::event.is_not_in(query.without_events.iter().map(::std::string::String::as_str)));
                }
                if let ::core::option::Option::Some(key) = &query.record_key {
                    entries = entries.filter(#ident::record_key.eq(key.as_str()));
                }
                if let ::core::option::Option::Some(search) = &query.search {
                    entries = entries
                        .filter(#ident::record_key.eq(search.as_str()) | #ident::record_title.contains(search));
                }
                if let ::core::option::Option::Some(from) = &query.from {
                    let from: #created_at = ::halogen::json::from_value(::halogen::json::to_value(from)?)?;
                    entries = entries.filter(#ident::created_at.ge(from));
                }
                if let ::core::option::Option::Some(until) = &query.until {
                    let until: #created_at = ::halogen::json::from_value(::halogen::json::to_value(until)?)?;
                    entries = entries.filter(#ident::created_at.le(until));
                }
                if let ::core::option::Option::Some(before) = &query.before {
                    let before: #model_key = ::halogen::macro_support::parse_key(before)?;
                    entries = entries.filter(#ident::id.lt(before));
                }
                stored(entries.order_by(#ident::id.desc()).limit(query.limit).get().await?).await
            }

            async fn find(
                panel: &str,
                ids: &[::std::string::String],
            ) -> ::laravel::Result<::std::vec::Vec<#store::StoredActivity<#user>>> {
                let ids: ::std::vec::Vec<#model_key> =
                    ids.iter().filter_map(|id| ::halogen::macro_support::parse_key(id).ok()).collect();
                if ids.is_empty() {
                    return ::core::result::Result::Ok(::std::vec::Vec::new());
                }
                stored(#ident::query().filter(#ident::panel.eq(panel)).filter(#ident::id.is_in(ids)).get().await?).await
            }

            async fn actors(panel: &str) -> ::laravel::Result<::std::vec::Vec<#user>> {
                let actors = #ident::query().filter(#ident::panel.eq(panel)).select_column(#ident::user_id);
                #user::query().filter(#user_meta.key.is_in(actors)).get().await
            }

            #forget_user

            async fn prune(panel: &str, before: &str) -> ::laravel::Result<u64> {
                let before: #created_at = ::halogen::json::from_value(::halogen::json::to_value(before)?)?;
                #ident::query()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::created_at.lt(before))
                    .delete()
                    .await
            }
        }

        /// The entries as the log reads them, with their users, and the size of each bulk run's batch.
        async fn stored(
            entries: ::std::vec::Vec<#ident>,
        ) -> ::laravel::Result<::std::vec::Vec<#store::StoredActivity<#user>>> {
            let impersonator_of = |entry: &#ident| match &entry.origin {
                ::core::option::Option::Some(::laravel::db::Json(::halogen::events::Origin::Impersonation { impersonator })) => {
                    ::halogen::json::from_value::<#user_key>(impersonator.clone()).ok()
                }
                _ => ::core::option::Option::None,
            };
            let keys: ::std::vec::Vec<#user_key> = entries
                .iter()
                .flat_map(|entry| [entry.user_id.clone(), impersonator_of(entry)])
                .flatten()
                .collect();
            let users = if keys.is_empty() {
                ::std::vec::Vec::new()
            } else {
                #user::query().filter(#user_meta.key.is_in(keys)).get().await?
            };
            let batches: ::std::collections::BTreeSet<&str> =
                entries.iter().filter_map(|entry| entry.batch.as_deref()).collect();
            let sizes: ::std::collections::BTreeMap<::core::option::Option<::std::string::String>, i64> = if batches.is_empty() {
                ::std::collections::BTreeMap::new()
            } else {
                #ident::query()
                    .filter(#ident::batch.is_in(batches))
                    .select_column(#ident::batch)
                    .select((#ident::batch.expr(), #ident::batch.count().alias("size")))
                    .group_by([#ident::batch])
                    .get::<(::core::option::Option<::std::string::String>, i64)>()
                    .await?
                    .into_iter()
                    .collect()
            };
            ::core::result::Result::Ok(
                entries
                    .into_iter()
                    .map(|entry| {
                        let user_of = |key: ::core::option::Option<&#user_key>| {
                            users.iter().find(|user| ::core::option::Option::Some(#user_meta.key.get(user)) == key).cloned()
                        };
                        let impersonator = user_of(impersonator_of(&entry).as_ref());
                        let mut stored = #store::StoredActivity::new(
                            ::std::string::ToString::to_string(&entry.id),
                            entry.event,
                            ::std::string::ToString::to_string(&entry.created_at),
                        );
                        stored.actor = user_of(entry.user_id.as_ref());
                        stored.impersonator = impersonator;
                        stored.batch_size = sizes.get(&entry.batch).and_then(|size| u64::try_from(*size).ok());
                        stored.origin = entry.origin.map(|origin| origin.0).unwrap_or_default();
                        stored.resource = entry.resource;
                        stored.record_key = entry.record_key;
                        stored.record_title = entry.record_title;
                        stored.batch = entry.batch;
                        stored.tenant = entry.tenant;
                        stored.changes = entry.changes.0;
                        stored.restored_from = entry.restored_from;
                        stored
                    })
                    .collect(),
            )
        }
    })
}

pub(crate) fn activity_reach(user: &Path, parent_relationship: Option<&Ident>) -> TokenStream {
    let (records, parent_check) = match parent_relationship.map(under_parents) {
        Some(UnderParents { records, load, check }) => (
            quote! {
                let ::core::option::Option::Some(parent) = parent else {
                    return ::core::result::Result::Ok(::std::vec![ActivityReach::Hidden; keys.len()]);
                };
                let records = #records.#load;
            },
            Some(check),
        ),
        None => (
            quote! {
                let _ = parent;
                let records = scoped(user, self.current_scope());
            },
            None,
        ),
    };
    quote! {
        fn activity_reach<'a>(
            &'a self,
            resource: ::halogen::macro_support::Declared<'a, #user>,
            user: &'a #user,
            keys: &'a [::std::string::String],
            parent: ::core::option::Option<&'a dyn ::halogen::Resource<#user>>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::macro_support::ActivityReach>> {
            ::std::boxed::Box::pin(async move {
                use ::halogen::macro_support::{ActivityReach, key_text};
                #records
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let parsed: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key> = keys
                    .iter()
                    .filter_map(|key| ::halogen::macro_support::parse_key(key).ok())
                    .collect();
                let mut reach = ::std::collections::BTreeMap::new();
                for model in &records.filter(meta.key.is_in(parsed.clone())).get().await? {
                    #parent_check
                    let record = ::halogen::ErasedRecord::new(::halogen::Resource::identity(resource).slug(), model);
                    let state = if resource.reads_activity(user, &record).await? {
                        ActivityReach::Viewable {
                            route_key: resource.facts.record_pages.view.then(|| route_key_of(model)).transpose()?,
                            pages: ::halogen::macro_support::opened_pages(resource, user, &record).await?,
                        }
                    } else {
                        ActivityReach::Hidden
                    };
                    reach.insert(key_text(&key_value(model)?), state);
                }
                // A record outside the user's scope still exists: only a record that no row holds is gone.
                for key in ResourceModel::query().filter(meta.key.is_in(parsed)).pluck(meta.key).await? {
                    reach
                        .entry(key_text(&::halogen::macro_support::to_wire(::halogen::json::to_value(&key)?)))
                        .or_insert(ActivityReach::Hidden);
                }
                ::core::result::Result::Ok(
                    keys.iter()
                        .map(|key| reach.get(key).cloned().unwrap_or(ActivityReach::Gone))
                        .collect(),
                )
            })
        }
    }
}

fn column_types(model: &ItemStruct) -> syn::Result<(&Type, &Type)> {
    let Fields::Named(fields) = &model.fields else {
        return Err(syn::Error::new_spanned(
            model,
            "expected a `#[model]` struct with named fields",
        ));
    };
    let field = |name: &str| {
        fields
            .named
            .iter()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    };
    let columns = COLUMNS.map(field);
    if let Some((name, _)) = COLUMNS.iter().zip(&columns).find(|(_, field)| field.is_none()) {
        return Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the activity log's model has no `{name}`: it needs {FIELDS}, as `halogen:install --activity-log` \
                 writes them"
            ),
        ));
    }
    let [_, Some(user_id), .., Some(created_at)] = columns else {
        unreachable!("every column was found");
    };
    let user_key = option_of(&user_id.ty).ok_or_else(|| {
        syn::Error::new_spanned(
            &user_id.ty,
            "`user_id` is null once its user is deleted: make it an `Option` of the user's key type",
        )
    })?;
    Ok((user_key, &created_at.ty))
}

fn option_of(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else {
        return None;
    };
    let segment = path.path.segments.last()?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    match (segment.ident == "Option", arguments.args.first()) {
        (true, Some(GenericArgument::Type(inner))) => Some(inner),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[activity_log(#args)] #model))
    }

    fn model(user_id: TokenStream) -> TokenStream {
        quote!(
            pub struct ActivityEntry {
                pub id: Ulid,
                pub user_id: #user_id,
                pub panel: String,
                pub resource: Option<String>,
                pub record_key: Option<String>,
                pub record_title: Option<String>,
                pub event: String,
                pub batch: Option<String>,
                pub tenant: Option<String>,
                pub origin: Option<Json<halogen::events::Origin>>,
                pub changes: Json<Vec<halogen::events::FieldChange>>,
                pub restored_from: Option<String>,
                pub created_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_over_the_users_key() {
        let tokens = expand(quote!(user = User), model(quote!(Option<i64>)))
            .unwrap()
            .to_string();
        assert!(
            tokens.contains(":: halogen :: store :: ActivityLogStore < User > for ActivityEntry"),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "let user_id : :: core :: option :: Option < i64 > = :: halogen :: json :: from_value (user) ?"
            ),
            "{tokens}"
        );
    }

    #[test]
    fn a_user_id_that_isnt_nullable_is_refused() {
        let error = expand(quote!(user = User), model(quote!(i64))).unwrap_err();
        assert!(error.to_string().contains("make it an `Option`"), "{error}");
    }

    #[test]
    fn a_missing_column_is_named() {
        let error = expand(
            quote!(),
            quote!(
                pub struct ActivityEntry {
                    pub id: Ulid,
                }
            ),
        )
        .unwrap_err();
        assert!(error.to_string().contains("has no `user_id`"), "{error}");
    }
}
