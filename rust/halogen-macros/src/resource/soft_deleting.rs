//! A resource over a model with soft deletes: its trash, restore and force delete.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::Context;
use crate::args::Args;

/// What a resource that soft-deletes its records (`soft_deletes = Comment::deleted_at`) generates,
/// and what stands for it in one that doesn't.
pub(super) struct SoftDeleting {
    /// `untrashed` and `trashed_scope`, which every resource and relation manager has.
    pub(super) items: TokenStream,
    /// The write that deletes a record: an update of its deletion time, or the model's delete.
    pub(super) delete: TokenStream,
    /// The items of `impl ModelResource` that say whether a record is in the trash.
    pub(super) model_resource: TokenStream,
    /// `impl SoftDeletes`, with the writes that restore a record and delete it for good.
    pub(super) soft_deletes_impl: TokenStream,
    /// The methods of the resource's `impl Resource` that restore its records.
    pub(super) resource_methods: TokenStream,
    /// The arms of `allows` for `restore` and `force_delete`.
    pub(super) abilities: TokenStream,
    /// The built-in actions that the resource runs without listing them: the `RestoreAction` that a
    /// delete's toast offers.
    pub(super) hidden_actions: TokenStream,
}

pub(super) fn soft_deleting(
    args: &Args,
    context: &Context,
    policy_check: impl Fn(&str) -> TokenStream,
) -> SoftDeleting {
    let Context {
        resource, user, labels, ..
    } = *context;
    let Some(column) = &args.soft_deletes else {
        return SoftDeleting {
            items: quote! {
                /// `builder`, whose records no trash holds.
                fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                    builder
                }

                /// `builder`, whose records no trash holds, whatever a `TrashedFilter` asks.
                fn trashed_scope(
                    builder: ::laravel::db::Builder<ResourceModel>,
                    trashed: ::core::option::Option<::halogen::table::Trashed>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    let _ = trashed;
                    builder
                }
            },
            delete: quote!(record.delete()),
            model_resource: TokenStream::new(),
            soft_deletes_impl: TokenStream::new(),
            resource_methods: TokenStream::new(),
            abilities: quote! {
                ::halogen::RecordAbility::Restore | ::halogen::RecordAbility::ForceDelete => {
                    ::core::result::Result::Ok(::laravel::auth::Access::deny_as_not_found())
                }
            },
            hidden_actions: quote!(::halogen::action::Actions::new()),
        };
    };
    let (restore, force_delete) = (policy_check("restore"), policy_check("force_delete"));
    let deleted_at = quote_spanned!(column.span()=> ResourceModel::#column);
    SoftDeleting {
        items: quote! {
            // The trash's column is a nullable time, which a delete sets and a restore clears.
            const _: fn() = || {
                let _: ::laravel::model::Column<ResourceModel, ::core::option::Option<::laravel::time::Timestamp>> =
                    #deleted_at;
            };

            /// `builder` without the records in the trash.
            fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                builder.filter(#deleted_at.is_null())
            }

            /// `builder`'s records outside the trash, or as a `TrashedFilter` asks, with them or only them.
            fn trashed_scope(
                builder: ::laravel::db::Builder<ResourceModel>,
                trashed: ::core::option::Option<::halogen::table::Trashed>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match trashed {
                    ::core::option::Option::None => builder.filter(#deleted_at.is_null()),
                    ::core::option::Option::Some(::halogen::table::Trashed::With) => builder,
                    ::core::option::Option::Some(::halogen::table::Trashed::Only) => builder.filter(#deleted_at.is_not_null()),
                }
            }

            /// Puts `record` in the trash through the model's setter.
            async fn trash_record(mut record: ResourceModel) -> ::laravel::Result<()> {
                record.update().#column(::laravel::now()).await
            }

            /// Takes `record` out of the trash through the model's setter, and dispatches `RecordUpdated`.
            async fn restore_record(slug: &str, user: &#user, record: ResourceModel) -> ::laravel::Result<()> {
                let before = ::core::clone::Clone::clone(&record);
                let mut restored = record;
                ::halogen::macro_support::Trace::new(slug, "restore")
                    .write(restored.update().#column(::core::option::Option::None::<::laravel::time::Timestamp>))
                    .await?;
                let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                ::laravel::event::dispatch(::halogen::events::RecordUpdated {
                    panel,
                    resource: slug.into(),
                    key: key_value(&restored)?,
                    actor,
                    origin,
                    changes: changes(::core::option::Option::Some(&before), ::core::option::Option::Some(&restored))?,
                })
                .await
            }

            /// Deletes `record` from the database through the model, and dispatches `RecordDeleted`.
            async fn force_delete_record(slug: &str, user: &#user, record: ResourceModel) -> ::laravel::Result<()> {
                let changes = changes(::core::option::Option::Some(&record), ::core::option::Option::None)?;
                let key = key_value(&record)?;
                ::halogen::macro_support::Trace::new(slug, "force-delete").write(record.delete()).await?;
                let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                ::laravel::event::dispatch(::halogen::events::RecordDeleted {
                    panel,
                    resource: slug.into(),
                    key,
                    actor,
                    origin,
                    changes,
                })
                .await
            }
        },
        delete: quote!(trash_record(record)),
        model_resource: quote! {
            const SOFT_DELETES: bool = true;

            fn is_trashed(record: &ResourceModel) -> bool {
                record.#column.is_some()
            }
        },
        soft_deletes_impl: quote! {
            impl ::halogen::SoftDeletes for #resource {
                async fn restore(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    restore_record(&(#labels).slug, user, ::core::clone::Clone::clone(record)).await
                }

                async fn force_delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    force_delete_record(&(#labels).slug, user, ::core::clone::Clone::clone(record)).await
                }
            }
        },
        resource_methods: quote! {
            fn has_soft_deletes(&self) -> bool {
                true
            }

            fn untrashed(&self) -> ::core::option::Option<::laravel::db::Condition> {
                ::core::option::Option::Some(#deleted_at.is_null())
            }

            fn restorable<'a>(
                &'a self,
                user: &'a #user,
                keys: &'a [::std::string::String],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let wanted: ::std::vec::Vec<RouteKey> = keys
                        .iter()
                        .filter_map(|key| ::halogen::macro_support::parse_key::<RouteKey>(key).ok())
                        .collect();
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let records: ::std::vec::Vec<ResourceModel> = scoped(user, scope)
                        .filter(column(route_key_name).is_in(wanted))
                        .filter(#deleted_at.is_not_null())
                        .get()
                        .await?;
                    let mut restorable = ::std::vec::Vec::new();
                    for record in &records {
                        if allows(scope, user, record, ::halogen::RecordAbility::Restore).await?.allowed() {
                            restorable.push(route_key(&to_json(record)?)?);
                        }
                    }
                    ::core::result::Result::Ok(restorable)
                })
            }

            fn restore<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let record = find_locked(user, key, scope)
                        .await?
                        .filter(|record| record.#column.is_some())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    allows(scope, user, &record, ::halogen::RecordAbility::Restore).await?.authorize()?;
                    restore_record(&self.labels.slug, user, record).await
                })
            }
        },
        abilities: quote! {
            ::halogen::RecordAbility::Restore => #restore.await,
            ::halogen::RecordAbility::ForceDelete => #force_delete.await,
        },
        hidden_actions: quote!(::halogen::action::Actions::new().add::<::halogen::action::RestoreAction>()),
    }
}
