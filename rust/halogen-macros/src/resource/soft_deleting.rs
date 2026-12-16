use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::Context;
use crate::args::Args;

pub(super) struct SoftDeleting {
    pub(super) items: TokenStream,
    pub(super) delete: TokenStream,
    pub(super) model_resource: TokenStream,
    pub(super) soft_deletes_impl: TokenStream,
    pub(super) resource_methods: TokenStream,
    pub(super) abilities: TokenStream,
    pub(super) hidden_actions: TokenStream,
    pub(super) trash: TokenStream,
}

pub(super) fn soft_deleting(
    args: &Args,
    context: &Context,
    policy_check: impl Fn(&str) -> TokenStream,
) -> SoftDeleting {
    let Context {
        resource, user, labels, ..
    } = *context;
    let deleted_at = args
        .soft_deletes
        .as_ref()
        .map(|column| quote_spanned!(column.span()=> ResourceModel::#column));
    let outside_trash = match &deleted_at {
        Some(deleted_at) => quote!(builder.filter(#deleted_at.is_null())),
        None => quote!(builder),
    };
    let untrashed = quote! {
        /// `builder` without the records in the trash.
        fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            #outside_trash
        }
    };
    let (Some(column), Some(deleted_at)) = (&args.soft_deletes, deleted_at) else {
        return SoftDeleting {
            items: untrashed,
            delete: quote!(record.delete()),
            model_resource: TokenStream::new(),
            soft_deletes_impl: TokenStream::new(),
            resource_methods: TokenStream::new(),
            abilities: quote! {
                ::halogen::RecordAbility::Restore | ::halogen::RecordAbility::ForceDelete => {
                    ::core::result::Result::Ok(::laravel::auth::Access::deny_as_not_found())
                }
            },
            hidden_actions: quote!(::halogen::macro_support::ActionsSpec::default()),
            trash: quote!(::core::option::Option::None),
        };
    };
    let (restore, force_delete) = (policy_check("restore"), policy_check("force_delete"));
    SoftDeleting {
        items: quote! {
            // The trash's column is a nullable time, which a delete sets and a restore clears.
            const _: fn() = || {
                let _: ::laravel::model::Column<ResourceModel, ::core::option::Option<::laravel::time::Timestamp>> =
                    #deleted_at;
            };

            #untrashed
        },
        delete: quote!(async move {
            let mut record = record;
            record.update().#column(::laravel::now()).await
        }),
        model_resource: quote! {
            const SOFT_DELETES: bool = true;

            fn is_trashed(record: &ResourceModel) -> bool {
                record.#column.is_some()
            }
        },
        soft_deletes_impl: quote! {
            impl ::halogen::SoftDeletes for #resource {
                async fn restore(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    let slug: &str = &(#labels).slug;
                    let record = ::halogen::ErasedRecord::owned(slug, ::core::clone::Clone::clone(record));
                    let deleting = ::halogen::macro_support::Deleting { slug, model: model_facts(), writes: write_facts() };
                    ::halogen::macro_support::restore(deleting, ::halogen::macro_support::written_by(user), record).await
                }

                async fn force_delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    let slug: &str = &(#labels).slug;
                    let record = ::halogen::ErasedRecord::owned(slug, ::core::clone::Clone::clone(record));
                    let deleting = ::halogen::macro_support::Deleting { slug, model: model_facts(), writes: write_facts() };
                    ::halogen::macro_support::force_delete(deleting, ::halogen::macro_support::written_by(user), record).await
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
                ::halogen::macro_support::restorable(self.engine(::core::option::Option::Some(user)), keys)
            }

            fn restore<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                let written_by = ::halogen::macro_support::written_by(user);
                ::halogen::macro_support::restore_key(self.engine(::core::option::Option::Some(user)), written_by, key)
            }
        },
        abilities: quote! {
            ::halogen::RecordAbility::Restore => #restore.await,
            ::halogen::RecordAbility::ForceDelete => #force_delete.await,
        },
        hidden_actions: quote!(::halogen::macro_support::ActionsSpec::from(
            ::halogen::action::Actions::<#resource>::new().add::<::halogen::action::RestoreAction>(),
        )),
        trash: quote!(::core::option::Option::Some(::halogen::macro_support::Trash::new::<ResourceModel>(
            |mut record: ResourceModel| -> ::halogen::macro_support::BoxFuture<'static, ResourceModel> {
                ::std::boxed::Box::pin(async move {
                    record.update().#column(::core::option::Option::None::<::laravel::time::Timestamp>).await?;
                    ::core::result::Result::Ok(record)
                })
            },
            |record: ResourceModel| -> ::halogen::macro_support::BoxFuture<'static, ()> {
                ::std::boxed::Box::pin(record.delete())
            },
        ))),
    }
}
