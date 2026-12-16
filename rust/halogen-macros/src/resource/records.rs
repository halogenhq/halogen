use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use super::Declaration;
use super::lifecycle::Lifecycle;
use super::saving::Saving;
use super::version::Version;

pub(super) struct RecordWrites<'a> {
    pub(super) resource: &'a Ident,
    pub(super) user: &'a syn::Path,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) saving: &'a Saving,
    pub(super) version: &'a Version,
    pub(super) can_view: &'a TokenStream,
    pub(super) delete_record_write: &'a TokenStream,
}

pub(super) fn delete_record_write(
    declaration: &Declaration,
    lifecycle: &Lifecycle,
    model_delete: TokenStream,
) -> TokenStream {
    let user = declaration.user;
    let model_delete = match declaration.manager {
        None => model_delete,
        Some(_) => quote!(async move {
            let related =
                ::halogen::relation_manager::related_resource::<#user>(::core::any::TypeId::of::<ResourceModel>()).await?;
            let erased = ::halogen::ErasedRecord::new(related.identity().slug(), &record);
            let writes = related.writes().ok_or_else(|| {
                ::laravel::Error::msg(::std::format!(
                    "the related resource `{}` deletes no records, which its relation manager deletes through",
                    related.identity().slug()
                ))
            })?;
            writes.delete_model(user, &erased).await
        }),
    };
    match &lifecycle.replaced_delete {
        Some(call) => quote!(async move { #call }),
        None => model_delete,
    }
}

pub(super) fn record_writes(parts: RecordWrites) -> TokenStream {
    let RecordWrites {
        resource,
        user,
        lifecycle,
        saving,
        version,
        can_view,
        delete_record_write,
    } = parts;
    let hook = |call: &Option<TokenStream>, record: TokenStream| match call {
        Some(call) => quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move {
            match &#record {
                ::core::option::Option::Some(record) => #call(record, self.user).await,
                ::core::option::Option::None => ::core::result::Result::Ok(()),
            }
        }))),
        None => quote!(::core::option::Option::None),
    };
    let before_delete = hook(&lifecycle.before_delete, quote!(self.record));
    // The model's `delete` takes the record, so `after_delete` gets a copy.
    let after_delete = hook(&lifecycle.after_delete, quote!(self.deleted));
    let keep_deleted = lifecycle
        .after_delete
        .is_some()
        .then(|| quote!(self.deleted = ::core::option::Option::Some(::core::clone::Clone::clone(&record));));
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

        /// Inserts the record that a create's input describes, through the model's setters,
        /// which run its hooks and dispatch its events, or through the action's replaced write or the
        /// resource's `create_record` in their place.
        async fn create_record(
            form: ::halogen::macro_support::FormInput,
            scope: Scope<'_>,
            user: &#user,
            using: ::core::option::Option<&::halogen::ReplacedCreate<#user>>,
        ) -> ::laravel::Result<ResourceModel> {
            let _ = (scope, user);
            if let ::core::option::Option::Some(using) = using {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                #relate_data
                let data = tenant_data(data)?;
                let values = ::halogen::macro_support::form_values(data);
                let record: ResourceModel = using.call(::core::stringify!(#resource), values, user).await?.downcast()?;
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
            using: ::core::option::Option<&::halogen::ReplacedSave<#user>>,
        ) -> ::laravel::Result<()> {
            let _ = user;
            if let ::core::option::Option::Some(using) = using {
                let mut form = form;
                let values = ::halogen::macro_support::form_values(form.take_data::<ResourceModel>());
                form.finish()?;
                let saved = ::halogen::ErasedRecord::owned(::core::stringify!(#resource), ::core::clone::Clone::clone(&*record));
                *record = using.call(saved, values, user).await?.downcast()?;
                #increment_saved
                return ::core::result::Result::Ok(());
            }
            #model_update
        }

        /// The delete of one record by `user`, through the action's replaced write, the resource's
        /// `delete_record` or the model.
        // Generic over the model, which stays unknown for a struct that isn't a `#[model]`, so that the struct's
        // fields add no error of their own.
        struct Delete<'a, M> {
            slug: &'a str,
            user: &'a #user,
            write: ::core::option::Option<::halogen::macro_support::DeleteWrite<'a>>,
            record: ::core::option::Option<M>,
            deleted: ::core::option::Option<M>,
        }

        impl ::halogen::macro_support::RecordDelete for Delete<'_, ResourceModel> {
            fn record(&self) -> ::core::option::Option<::halogen::ErasedRecord<'_>> {
                self.record.as_ref().map(|record| ::halogen::ErasedRecord::new(self.slug, record))
            }

            fn before_delete(&self) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'_, ()>> {
                #before_delete
            }

            fn delete(&mut self) -> ::halogen::macro_support::BoxFuture<'_, ()> {
                let ::core::option::Option::Some(record) = self.record.take() else {
                    return ::halogen::macro_support::deleted_twice(self.slug);
                };
                #keep_deleted
                let user = self.user;
                match self.write.take() {
                    ::core::option::Option::Some(write) => write(::halogen::ErasedRecord::owned(self.slug, record)),
                    ::core::option::Option::None => ::std::boxed::Box::pin(#delete_record_write),
                }
            }

            fn after_delete(&self) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'_, ()>> {
                #after_delete
            }
        }

        /// Deletes `record` of the resource at `slug` between the `before_delete` and `after_delete`
        /// hooks, and dispatches `RecordDeleted`.
        async fn delete_record(
            slug: &str,
            user: &#user,
            record: ResourceModel,
        ) -> ::laravel::Result<()> {
            let mut hooks = Delete {
                slug,
                user,
                write: ::core::option::Option::None,
                record: ::core::option::Option::Some(record),
                deleted: ::core::option::Option::None,
            };
            let deleting = ::halogen::macro_support::Deleting { slug, model: model_facts(), writes: write_facts() };
            ::halogen::macro_support::delete(deleting, ::halogen::macro_support::written_by(user), &mut hooks).await
        }
    }
}
