//! The writes of a record: what the user may do to it, what a save returns, and the create, update
//! and delete through the resource's hooks, the action's replaced write or the model.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::lifecycle::{AfterSave, Lifecycle};
use super::saving::Saving;
use super::version::Version;

/// What a record's writes read: the resource's hooks, redirects and notifications.
pub(super) struct RecordWrites<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) after_save: &'a AfterSave,
    pub(super) saving: &'a Saving,
    pub(super) version: &'a Version,
    /// Whether the policy lets the user view the record, in `abilities`.
    pub(super) can_view: &'a TokenStream,
    /// The write that deletes the record without the action's replaced write.
    pub(super) delete_record_write: &'a TokenStream,
    pub(super) record_title_attribute: &'a TokenStream,
}

/// The write that deletes a record without the action's replaced write: the resource's `delete_record`, or
/// else `model_delete`, the model's, which a relation manager makes the related resource's.
pub(super) fn delete_record_write(
    declaration: &Declaration,
    lifecycle: &Lifecycle,
    model_delete: TokenStream,
) -> TokenStream {
    let user = declaration.user;
    let model_delete = match declaration.manager {
        None => model_delete,
        Some(_) => quote!(async {
            let related =
                ::halogen::relation_manager::related_resource::<#user>(::core::any::TypeId::of::<ResourceModel>()).await?;
            let erased = ::halogen::ErasedRecord::new(related.identity().slug(), &record);
            related.writes().ok_or_else(|| ::laravel::abort(500))?.delete_model(user, &erased).await
        }),
    };
    match &lifecycle.replaced_delete {
        Some(call) => quote!(async move { #call }),
        None => model_delete,
    }
}

/// The writes of a record: what a save returns, and the create, update and delete through the resource's hooks.
pub(super) fn record_writes(parts: RecordWrites) -> TokenStream {
    let RecordWrites {
        user,
        lifecycle,
        after_save,
        saving,
        version,
        can_view,
        delete_record_write,
        record_title_attribute,
    } = parts;
    let Lifecycle {
        before_delete,
        after_delete,
        keep_deleted,
        ..
    } = lifecycle;
    let AfterSave {
        create_page_redirect,
        edit_page_redirect,
        created_notification,
        saved_notification,
    } = after_save;
    let Saving {
        model_create,
        model_update,
        relate_data,
        relate_created,
        ..
    } = saving;
    let increment_saved = &version.increment_saved;
    quote! {
        /// What the user may do to the record: `view`, `update` and `delete`, as the policy allows.
        async fn abilities(
            user: ::core::option::Option<&#user>,
            record: &ResourceModel,
            scope: Scope<'_>,
        ) -> ::laravel::Result<::halogen::macro_support::Abilities> {
            let mut can = ::std::vec::Vec::new();
            let update = allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed();
            if #can_view {
                can.push("view");
            }
            if update {
                can.push("update");
            }
            if allows(scope, user, record, ::halogen::RecordAbility::Delete).await?.allowed() {
                can.push("delete");
            }
            ::core::result::Result::Ok(can)
        }

        /// The record that a create, when `created`, or an update saved: its route key, which the
        /// page redirects to, what the user may now do to it, its title, the one that the resource's
        /// `record_title` gives the record as saved or else its title attribute's value, and the page
        /// and the toast that the resource's hooks choose.
        async fn saved(
            user: &#user,
            record: &ResourceModel,
            scope: Scope<'_>,
            created: bool,
        ) -> ::laravel::Result<::halogen::macro_support::SavedRecord> {
            let attributes = to_json(record)?;
            let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
            let (redirect, notification) = match created {
                true => (#create_page_redirect, #created_notification),
                false => (#edit_page_redirect, #saved_notification),
            };
            ::core::result::Result::Ok(::halogen::macro_support::SavedRecord {
                key: route_key(&attributes)?,
                model_key: attributes[<ResourceModel as ::laravel::model::Model>::META.key.name()].clone(),
                can: abilities(::core::option::Option::Some(user), record, scope).await?,
                title: own_title(record)
                    .or_else(|| title.and_then(|title| ::halogen::macro_support::option_text(&attributes[title.as_str()]))),
                redirect,
                notification,
            })
        }

        /// Inserts the record that a create's input describes, through the model's setters,
        /// which run its hooks and dispatch its events, or through the action's replaced write or the
        /// resource's `create_record` in their place.
        async fn create_record(
            form: ::halogen::macro_support::FormInput,
            scope: Scope<'_>,
            user: &#user,
            using: ::core::option::Option<&::halogen::ReplacedCreate<ResourceModel, #user>>,
        ) -> ::laravel::Result<ResourceModel> {
            let _ = (scope, user);
            if let ::core::option::Option::Some(using) = using {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                #relate_data
                let data = tenant_data(data)?;
                let record = using.call(data, user).await?;
                #relate_created
                return ::core::result::Result::Ok(record);
            }
            #model_create
        }

        /// Writes an update's input to `record`, as `create_record` does.
        async fn update_record(
            record: &mut ResourceModel,
            form: ::halogen::macro_support::FormInput,
            user: &#user,
            using: ::core::option::Option<&::halogen::ReplacedSave<ResourceModel, #user>>,
        ) -> ::laravel::Result<()> {
            let _ = user;
            if let ::core::option::Option::Some(using) = using {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                *record = using.call(::core::clone::Clone::clone(&*record), data, user).await?;
                #increment_saved
                return ::core::result::Result::Ok(());
            }
            #model_update
        }

        /// Deletes the record of the resource at `slug` between the `before_delete` and
        /// `after_delete` hooks, through the action's replaced write, the resource's `delete_record` or the
        /// model, and dispatches `RecordDeleted`.
        async fn delete_record(
            slug: &str,
            user: &#user,
            record: ResourceModel,
            using: ::core::option::Option<&::halogen::ReplacedDelete<ResourceModel, #user>>,
        ) -> ::laravel::Result<()> {
            #before_delete
            let changes = changes(::core::option::Option::Some(&record), ::core::option::Option::None)?;
            let key = key_value(&record)?;
            #keep_deleted
            let trace = ::halogen::macro_support::Trace::new(slug, "delete");
            match using {
                ::core::option::Option::Some(using) => trace.write(using.call(record, user)).await?,
                ::core::option::Option::None => {
                    trace.write(#delete_record_write).await?;
                }
            }
            let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
            ::laravel::event::dispatch(::halogen::events::RecordDeleted {
                panel,
                resource: slug.into(),
                key,
                actor,
                origin,
                changes,
            })
            .await?;
            #after_delete
            ::core::result::Result::Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn the_writes_run_the_resources_hooks() {
        let hooks = quote!(
            impl PostResource {
                fn before_delete(post: &Post, user: &User) -> laravel::Result<()> {
                    Ok(())
                }

                async fn after_delete(post: &Post, user: &User) -> laravel::Result<()> {
                    Ok(())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let lifecycle = Lifecycle::of(declaration);
            let version = Version::of(declaration, false);
            let none = quote!();
            let code = record_writes(RecordWrites {
                user: declaration.user,
                lifecycle: &lifecycle,
                after_save: &AfterSave::of(declaration, &none).unwrap(),
                saving: &Saving::of(declaration, &[], &lifecycle, &version).unwrap(),
                version: &version,
                can_view: &quote!(true),
                delete_record_write: &none,
                record_title_attribute: &none,
            })
            .to_string();
            assert!(code.contains("async fn delete_record"), "{code}");
            assert!(
                code.contains("PostResource :: before_delete (& record , user) ? ;"),
                "{code}"
            );
            assert!(
                code.contains("let deleted = :: core :: clone :: Clone :: clone (& record) ;"),
                "{code}"
            );
            assert!(
                code.contains("PostResource :: after_delete (& deleted , user) . await ? ;"),
                "{code}"
            );
        });
    }

    #[test]
    fn a_resources_delete_using_deletes_in_place_of_the_model() {
        let hooks = quote!(
            impl PostResource {
                async fn delete_record(post: Post, user: &User) -> laravel::Result<()> {
                    Ok(())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let write = delete_record_write(declaration, &Lifecycle::of(declaration), quote!(record.delete()));
            assert_eq!(
                write.to_string(),
                "async move { PostResource :: delete_record (record , user) . await }"
            );
        });
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let write = delete_record_write(declaration, &Lifecycle::of(declaration), quote!(record.delete()));
                assert_eq!(write.to_string(), "record . delete ()");
            },
        );
    }
}
