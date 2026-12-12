use proc_macro2::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Fields, GenericArgument, ItemStruct, Path, PathArguments, Type};

/// The columns of the activity log's table, as `halogen:install --activity-log` writes its model.
const COLUMNS: [&str; 11] = [
    "id",
    "user_id",
    "panel",
    "resource",
    "record_key",
    "event",
    "batch",
    "tenant",
    "origin",
    "changes",
    "created_at",
];

const FIELDS: &str = "`id: Ulid`, `user_id: Option<..>` of the user's key type, `panel: String`, \
                      `resource: Option<String>`, `record_key: Option<String>`, `event: String`, \
                      `batch: Option<String>`, `tenant: Option<String>`, \
                      `origin: Option<Json<halogen::events::Origin>>`, \
                      `changes: Json<Vec<halogen::events::FieldChange>>` and `created_at: Timestamp`";

/// `#[halogen::activity_log(user = User)]` on the model of the activity log's table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let user = parse_user(args)?;
    let model: ItemStruct = syn::parse2(item)?;
    let (user_key, created_at) = column_types(&model)?;
    let ident = &model.ident;
    let store = quote!(::halogen::activity_log);
    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);

    Ok(quote! {
        #model

        impl #store::ActivityLogStore<#user> for #ident {
            async fn record(activity: #store::NewActivity) -> ::laravel::Result<()> {
                let #store::NewActivity { user, origin, panel, resource, record_key, event, batch, tenant, changes } = activity;
                let user_id: ::core::option::Option<#user_key> = ::halogen::json::from_value(user)?;
                // The panel's own writes, most of them, leave the column empty.
                let origin = (origin != ::halogen::events::Origin::Panel).then_some(::laravel::db::Json(origin));
                let changes = ::laravel::db::Json(changes);
                ::laravel::model::create!(#ident { user_id, panel, resource, record_key, event, batch, tenant, origin, changes }).await?;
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
                ::core::result::Result::Ok(#store::ActivityTimelinePage { entries, scroll })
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
                if let ::core::option::Option::Some(key) = &query.record_key {
                    entries = entries.filter(#ident::record_key.eq(key.as_str()));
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

            async fn actors(panel: &str) -> ::laravel::Result<::std::vec::Vec<#user>> {
                let actors = #ident::query().filter(#ident::panel.eq(panel)).select_column(#ident::user_id);
                #user::query().filter(#user_meta.key.is_in(actors)).get().await
            }

            async fn has_table() -> ::laravel::Result<bool> {
                let meta = <#ident as ::laravel::model::Model>::META;
                let connection = match meta.connection {
                    ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
                    ::core::option::Option::None => ::laravel::db::default_connection()?,
                };
                connection.schema().has_table(meta.table).await
            }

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
            let keys: ::std::vec::Vec<#user_key> = entries.iter().filter_map(|entry| entry.user_id.clone()).collect();
            let users = match keys.is_empty() {
                true => ::std::vec::Vec::new(),
                false => #user::query().filter(#user_meta.key.is_in(keys)).get().await?,
            };
            let mut sizes: ::std::collections::BTreeMap<::std::string::String, u64> =
                ::std::collections::BTreeMap::new();
            for batch in entries.iter().filter_map(|entry| entry.batch.as_deref()) {
                if !sizes.contains_key(batch) {
                    let size = #ident::query().filter(#ident::batch.eq(batch)).count().await?;
                    sizes.insert(batch.to_owned(), size);
                }
            }
            ::core::result::Result::Ok(
                entries
                    .into_iter()
                    .map(|entry| #store::StoredActivity {
                        id: ::std::string::ToString::to_string(&entry.id),
                        actor: users
                            .iter()
                            .find(|user| ::core::option::Option::Some(#user_meta.key.get(user)) == entry.user_id.as_ref())
                            .cloned(),
                        batch_size: entry.batch.as_ref().and_then(|batch| sizes.get(batch).copied()),
                        origin: entry.origin.map(|origin| origin.0).unwrap_or_default(),
                        resource: entry.resource,
                        record_key: entry.record_key,
                        event: entry.event,
                        batch: entry.batch,
                        tenant: entry.tenant,
                        changes: entry.changes.0,
                        created_at: ::std::string::ToString::to_string(&entry.created_at),
                    })
                    .collect(),
            )
        }
    })
}

/// The items of a resource's expansion that answer `ResourceActivityLog::activity_subject`: the policy's
/// `view_activity`, or `view` that stands for a missing one, as `share_views` is picked.
pub(crate) fn resource_items(policy: &Path, user: &Path) -> TokenStream {
    quote! {
        mod view_activity_policy {
            #[derive(Clone, Copy)]
            pub struct UseView;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait ViewActivityDefault {
                const view_activity: UseView = UseView;
            }
        }

        impl view_activity_policy::ViewActivityDefault for #policy {}

        /// The policy's `view_activity`, or the View page's ability that stands for a missing one.
        trait PickViewActivity<M> {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A, M: 'static> PickViewActivity<(M,)> for A
        where
            A: for<'r> ::laravel::auth::Ability<#user, &'r ResourceModel, M> + 'static,
        {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = default;
                check_record(self, user, record)
            }
        }

        impl PickViewActivity<view_activity_policy::ByDefault> for view_activity_policy::UseView {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = (user, record);
                default
            }
        }

        /// What the policy says of `user` seeing the timeline of `record`.
        async fn view_activity_access<'a>(
            scope: Scope<'a>,
            user: &'a #user,
            record: &'a ResourceModel,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            use view_activity_policy::ViewActivityDefault as _;
            let view = ::std::boxed::Box::pin(allows(scope, user, record, ::halogen::RecordAbility::View));
            PickViewActivity::pick(#policy::view_activity, user, record, view).await
        }
    }
}

/// The methods of a resource's activity log capability, through which the log reads its records.
pub(crate) fn resource_methods(user: &Path) -> TokenStream {
    quote! {
        fn activity_subject<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::std::string::String>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let ::core::result::Result::Ok(route_key) = ::halogen::macro_support::parse_key::<RouteKey>(key) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let ::core::option::Option::Some(model) = find_by_route_key(user, route_key, scope).await? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                if !view_activity_access(scope, user, &model).await?.allowed() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                ::core::result::Result::Ok(::core::option::Option::Some(::halogen::activity_log::key_text(
                    &key_value(&model)?,
                )))
            })
        }

        fn activity_reach<'a>(
            &'a self,
            user: &'a #user,
            keys: &'a [::std::string::String],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::activity_log::ActivityReach>> {
            ::std::boxed::Box::pin(async move {
                use ::halogen::activity_log::{ActivityReach, key_text};
                let scope = self.current_scope();
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let parsed: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key> = keys
                    .iter()
                    .filter_map(|key| ::halogen::macro_support::parse_key(key).ok())
                    .collect();
                let mut reach = ::std::collections::BTreeMap::new();
                for model in scoped(user, scope).filter(meta.key.is_in(parsed.clone())).get().await? {
                    let state = match allows(scope, user, &model, ::halogen::RecordAbility::View).await?.allowed() {
                        true => ActivityReach::Viewable {
                            route_key: route_key(&to_json(&model)?)?,
                        },
                        false => ActivityReach::Hidden,
                    };
                    reach.insert(key_text(&key_value(&model)?), state);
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

/// The `user = User` argument, `crate::models::User` without it.
fn parse_user(args: TokenStream) -> syn::Result<Path> {
    let mut user = None;
    syn::meta::parser(|meta: ParseNestedMeta| {
        if !meta.path.is_ident("user") {
            return Err(meta.error("expected `#[halogen::activity_log(user = User)]`"));
        }
        if user.is_some() {
            return Err(meta.error("duplicate argument"));
        }
        user = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(args)?;
    Ok(user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)))
}

/// The user's key type, which `user_id: Option<..>` holds, and the type of `created_at`, after
/// checking that the model has every column of the table.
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

/// `T` of `Option<T>`.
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

    fn model(user_id: TokenStream) -> TokenStream {
        quote!(
            pub struct ActivityEntry {
                pub id: Ulid,
                pub user_id: #user_id,
                pub panel: String,
                pub resource: Option<String>,
                pub record_key: Option<String>,
                pub event: String,
                pub batch: Option<String>,
                pub tenant: Option<String>,
                pub origin: Option<Json<halogen::events::Origin>>,
                pub changes: Json<Vec<halogen::events::FieldChange>>,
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
            tokens.contains(":: halogen :: activity_log :: ActivityLogStore < User > for ActivityEntry"),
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

    #[test]
    fn a_resource_reads_its_timelines_through_the_policy() {
        let tokens = resource_methods(&syn::parse_quote!(User)).to_string();
        assert!(tokens.contains("fn activity_subject"), "{tokens}");
        assert!(
            tokens.contains("view_activity_access (scope , user , & model)"),
            "{tokens}"
        );
    }
}
