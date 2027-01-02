use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;
use syn::ext::IdentExt;

use super::Declaration;
use super::has_many::HasManyCode;
use super::lifecycle::Lifecycle;
use super::links::Links;
use super::version::Version;
use super::writes::write;
use crate::relation_manager::{Link, Manager};

pub(super) struct Saving {
    pub(super) model_create: TokenStream,
    pub(super) model_update: TokenStream,
    // The update that writes a created record's translations.
    pub(super) model_translations: TokenStream,
    pub(super) relate_data: TokenStream,
    pub(super) relate_created: TokenStream,
    // The action's replaced write that a replaceable save writes through, if any.
    pub(super) create_using: TokenStream,
    pub(super) edit_using: TokenStream,
    pub(super) write_checks: TokenStream,
    pub(super) creates_itself: bool,
}

impl Saving {
    pub(super) fn of(
        declaration: &Declaration,
        columns: &[Ident],
        related: &[Ident],
        lifecycle: &Lifecycle,
        version: &Version,
    ) -> syn::Result<Self> {
        let Declaration {
            args,
            resource,
            user,
            manager,
            ..
        } = *declaration;
        let function = |name: &str| declaration.function(name);
        let (replaced_create, replaced_save) = (&lifecycle.replaced_create, &lifecycle.replaced_save);
        let (increment_saved, increment_version) = (&version.increment_saved, &version.increment);
        // A relation manager creates through its relation, which fills the owner's key in, and for a
        // `#[belongs_to_many]` relation, attaches the record to the owner. A nested resource creates under
        // the parent record that binds it, and the resource that none binds creates nothing.
        let fill_create = super::pageless::fill(declaration, &quote!(create));
        let create = match &manager {
            None => match &args.parent_relationship {
                Some(relation) => write(
                    quote!(create),
                    quote!(tenant_fill(ResourceModel::create().#relation(match scope.0 {
                        ::core::option::Option::Some(parent) => parent,
                        ::core::option::Option::None => return ::core::result::Result::Err(::laravel::abort(404)),
                    }))?),
                    columns,
                    related,
                    &fill_create,
                ),
                None => write(
                    quote!(create),
                    quote!(tenant_fill(ResourceModel::create())?),
                    columns,
                    related,
                    &fill_create,
                ),
            },
            Some(Manager { relation, .. }) => write(
                quote!(create),
                quote!(tenant_fill(OwnerModel::#relation(scope.owner).create())?),
                columns,
                related,
                &fill_create,
            ),
        };
        let fill_update = super::pageless::fill(declaration, &quote!(update));
        let update = write(quote!(update), quote!(record.update()), columns, related, &fill_update);
        let leave_out_held = (!columns.is_empty() && declaration.args.representation.is_none()).then(|| {
            quote! {
                let mut form = form;
                let held = ::halogen::macro_support::to_wire(::halogen::json::to_value(&*record)?);
                #( leave_out_held(&mut form, ResourceModel::#columns, &held); )*
            }
        });
        // A record that a replaced create returns in a relation manager is the owner's: the owner's key
        // goes into the data for the manager's `foreign_key`, and a `#[belongs_to_many]` relation, which
        // its manager attaches through, attaches it unless the replacement returned a record that the
        // owner has already, as a `#[morph_many]` relation's `morph_to` associates it. A manager with
        // none of them can't relate it, which `new` reports, unless its relation is a
        // `#[has_many_through]`, which relates nothing.
        let (relate_data, relate_created, relates_created) = match &manager {
            None => (TokenStream::new(), TokenStream::new(), quote!(true)),
            Some(Manager { uses, link, .. }) => match (uses.attach, link) {
                (Some(_), _) => (
                    TokenStream::new(),
                    quote! {
                        let key = model_facts().key_column().eq(key_of(&record));
                        let related = related_query(scope.owner).filter(key).exists().await?;
                        if !related {
                            attach(scope.owner, &record).await?;
                        }
                    },
                    quote!(true),
                ),
                (None, Some(Link::ForeignKey(column))) => (
                    quote! {
                        let mut values = ::halogen::macro_support::form_values(data);
                        values.insert(
                            ::std::string::String::from(::laravel::model::Column::name(&ResourceModel::#column)),
                            ::halogen::json::to_value(scope.owner)?[<OwnerModel as ::laravel::model::Model>::META.key.name()]
                                .clone(),
                        );
                        let data = ::halogen::macro_support::form_data::<ResourceModel>(values);
                    },
                    TokenStream::new(),
                    quote!(true),
                ),
                (None, Some(Link::MorphTo(_))) => (
                    TokenStream::new(),
                    quote! {
                        let key = model_facts().key_column().eq(key_of(&record));
                        let related = related_query(scope.owner).filter(key).exists().await?;
                        let mut record = record;
                        if !related {
                            associate(scope.owner, &mut record).await?;
                        }
                    },
                    quote!(true),
                ),
                (None, None) => (
                    TokenStream::new(),
                    quote! {
                        if !is_through() {
                            ::core::result::Result::<(), ::laravel::Error>::Err(::laravel::Error::msg(::std::format!(
                                "{} can't relate the record that its replaced create returns to the owner",
                                ::core::stringify!(#resource),
                            )))?;
                        }
                    },
                    quote!(is_through()),
                ),
            },
        };
        if let (Some(write), Some(_)) = (function("create_record"), &args.parent_relationship) {
            return Err(syn::Error::new_spanned(
                &write.sig.ident,
                "a nested resource creates its records under the parent record that binds them, so it takes no \
                 `create_record`",
            ));
        }
        // An action's `create_with` or `save_with` replaces the write where the action writes: a manager header's
        // `CreateAction`, and the `EditAction` of a manager's rows or a simple resource's list, which edit
        // in a modal. A resource's `EditAction` opens its edit page, whose save is the resource's own.
        let edits_in_modal = manager.is_some() || args.simple;
        let create_using = match &manager {
            Some(_) => quote! {
                if self.replaceable {
                    scope
                        .manager
                        .header_actions
                        .iter()
                        .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create)
                        .and_then(|entry| entry.replaced_create::<#user>())
                } else {
                    ::core::option::Option::None
                }
            },
            None => quote!({
                let _ = self.replaceable;
                ::core::option::Option::None
            }),
        };
        let edit_using = if edits_in_modal {
            quote! {
                if self.replaceable {
                    resource
                        .record_actions
                        .find(::halogen::schema::BuiltinActionName::Edit.as_str())
                        .ok()
                        .and_then(|action| action.replaced_save())
                } else {
                    ::core::option::Option::None
                }
            }
        } else {
            quote!({
                let _ = self.replaceable;
                ::core::option::Option::None
            })
        };
        let input = &lifecycle.input;
        let edit_write_check = if edits_in_modal {
            quote! {{
                let edit = record_actions.find(::halogen::schema::BuiltinActionName::Edit.as_str()).ok();
                let mismatch = edit
                    .and_then(|action| action.replaced_save())
                    .and_then(|write| write.mismatched_input::<#input>());
                if let ::core::option::Option::Some(taken) = mismatch {
                    problems.push(::std::format!(
                        "{}'s `EditAction::save_with` takes a `&{taken}`, but its form's extra input is `{}`",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#input),
                    ));
                }
            }}
        } else {
            quote! {
                let edit = ::halogen::schema::BuiltinActionName::Edit.as_str();
                let replaced = [&record_actions, &edit_actions, &view_actions]
                    .into_iter()
                    .any(|actions| actions.find(edit).is_ok_and(|action| action.replaced_save().is_some()));
                if replaced {
                    problems.push(::std::format!(
                        "{}'s `EditAction::save_with` replaces nothing: its `EditAction` opens the edit page, whose save \
                         the resource's `save_record` replaces",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        };
        let create_write_checks = manager.as_ref().map(|Manager { relation, .. }| {
            let replaces = replaced_create.is_some();
            let relation = relation.unraw().to_string();
            quote! {
                let create = header_actions
                    .iter()
                    .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create);
                if create.is_some_and(|entry| entry.has_replaced_write() && entry.replaced_create::<#user>().is_none()) {
                    problems.push(::std::format!(
                        "{}'s `CreateAction::create_with` takes another user than `{}`, the panel's",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#user),
                    ));
                }
                let mismatch = create
                    .and_then(|entry| entry.replaced_create::<#user>())
                    .and_then(|write| write.mismatched_input::<#input>());
                if let ::core::option::Option::Some(taken) = mismatch {
                    problems.push(::std::format!(
                        "{}'s `CreateAction::create_with` takes a `&{taken}`, but its form's extra input is `{}`",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#input),
                    ));
                }
                if !#relates_created && (#replaces || create.is_some_and(|entry| entry.has_replaced_write())) {
                    problems.push(::std::format!(
                        "{} can't relate the record that its replaced create returns to the owner: offer \
                         `AttachAction` for a `#[belongs_to_many]` relation, name the relation's `foreign_key` for a \
                         `#[has_many]` one, or its `morph_to` for a `#[morph_many]` one",
                        ::core::stringify!(#resource),
                    ));
                }
                if is_through() && !#replaces && create.is_some_and(|entry| !entry.has_replaced_write()) {
                    problems.push(::std::format!(
                        "{} can't create through `{}`, a `#[has_many_through]` relation, which only reads: replace the \
                         create with `CreateAction::create_with` or `create_record`, or leave `CreateAction` out of \
                         `header_actions`",
                        ::core::stringify!(#resource),
                        #relation,
                    ));
                }
            }
        });
        let write_checks = quote!(#edit_write_check #create_write_checks);
        let creates_itself = replaced_create.is_some();
        let model_create = match &replaced_create {
            Some(call) => quote! {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                #relate_data
                let data = tenant_data(data)?;
                let record = #call?;
                #relate_created
                ::core::result::Result::Ok(record)
            },
            None => quote! {
                #create
                create.await
            },
        };
        // A model that is one of the host's parameters has no setter for each column, so its resource's own
        // `save_record` writes the translations, as it writes a save.
        let model_translations = match (declaration.generic_model, replaced_save) {
            (true, Some(call)) => quote! {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                *record = #call?;
                ::core::result::Result::Ok(())
            },
            _ => {
                let translations = write(
                    quote!(update),
                    quote!(record.update()),
                    columns,
                    &[],
                    &TokenStream::new(),
                );
                quote! {
                    let _ = user;
                    #translations
                    update.await?;
                    ::core::result::Result::Ok(())
                }
            }
        };
        let model_update = match &replaced_save {
            Some(call) => quote! {
                let mut form = form;
                let data = form.take_data::<ResourceModel>();
                form.finish()?;
                *record = #call?;
                #increment_saved
                ::core::result::Result::Ok(())
            },
            None => quote! {
                #leave_out_held
                #update
                #increment_version
                update.await?;
                ::core::result::Result::Ok(())
            },
        };
        Ok(Self {
            model_create,
            model_update,
            model_translations,
            relate_data,
            relate_created,
            create_using,
            edit_using,
            write_checks,
            creates_itself,
        })
    }
}

pub(super) struct Facts<'a> {
    pub(super) generic_model: bool,
    pub(super) representation: Option<&'a syn::Path>,
    pub(super) declared_transactions: &'a TokenStream,
    pub(super) has_tree: bool,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) saving: &'a Saving,
    pub(super) version: &'a Version,
    pub(super) columns: &'a [Ident],
    pub(super) links: &'a Links,
    pub(super) children: &'a HasManyCode,
    pub(super) trash: &'a TokenStream,
}

// What the engine knows of the resource's writes.
pub(super) fn write_facts(facts: Facts) -> TokenStream {
    let Facts {
        generic_model,
        representation,
        declared_transactions,
        has_tree,
        lifecycle,
        saving,
        version,
        columns,
        links,
        children,
        trash,
    } = facts;
    let (has_form_locked, has_fill, creates_itself) =
        (lifecycle.has_form_locked, lifecycle.has_fill, saving.creates_itself);
    let (version_check, version_column) = (version.is_checked, &version.column);
    let (links, children) = (&links.facts, &children.facts);
    let representation = match representation {
        Some(representation) => quote!(::core::option::Option::Some(
            ::halogen::macro_support::represent::<ResourceModel, #representation>
        )),
        None => quote!(::core::option::Option::None),
    };
    let kept = super::engine::kept_facts(
        generic_model,
        quote!(::halogen::macro_support::WriteFacts),
        quote! {
            || ::halogen::macro_support::WriteFacts {
                database_transactions: #declared_transactions,
                has_tree: #has_tree,
                has_form_locked: #has_form_locked,
                has_fill: #has_fill,
                creates_itself: #creates_itself,
                version_check: #version_check,
                version_column: #version_column,
                // D25: a write event masks the values of the columns whose type keeps them secret.
                changed: ::std::vec![#(
                    (::laravel::model::Column::name(&ResourceModel::#columns), (&Mask(ResourceModel::#columns)).is_masked())
                ),*],
                links: ::std::vec![#(#links),*],
                children: ::std::vec![#(#children),*],
                trash: #trash,
                representation: #representation,
            }
        },
    );
    quote! {
        fn write_facts() -> &'static ::halogen::macro_support::WriteFacts {
            #[allow(unused_imports)]
            use ::halogen::macro_support::{Mask, PlainColumn as _, SecretColumn as _};
            #kept
        }
    }
}

// A save of one record, with the resource's hooks and the extra input that it took from the form.
pub(super) fn save_items(declaration: &Declaration, lifecycle: &Lifecycle, saving: &Saving) -> TokenStream {
    let Declaration { user, .. } = *declaration;
    let (model_field, _) = declaration.model_marker();
    let Lifecycle {
        input,
        before_create,
        after_create,
        before_save,
        after_save,
        mutate_before_create,
        mutate_before_save,
        ..
    } = lifecycle;
    let Saving {
        create_using,
        edit_using,
        creates_itself,
        ..
    } = saving;
    let hook = |call: &Option<TokenStream>, arguments: TokenStream| match call {
        Some(call) => quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move {
            #call(#arguments).await
        }))),
        None => quote!(::core::option::Option::None),
    };
    // A `mutate_before_*` hook changes the form's values, typed by the model, once they are valid and before the
    // model's setters take them.
    let mutate = |call: &Option<TokenStream>, arguments: TokenStream| match call {
        Some(call) => quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move {
            let mut data = form.take_data::<ResourceModel>();
            #call(&mut data, #arguments).await?;
            form.put_data(data);
            ::core::result::Result::Ok(())
        }))),
        None => quote!({
            let _ = form;
            ::core::option::Option::None
        }),
    };
    let typed = quote!(record.downcast_ref::<ResourceModel>()?);
    let before_create = hook(before_create, quote!(&self.input, self.user));
    let after_create = hook(after_create, quote!(#typed, &self.input, self.user));
    let before_save = hook(before_save, quote!(#typed, &self.input, self.user));
    let after_save = hook(after_save, quote!(#typed, &self.input, self.user));
    let mutate_before_create = mutate(mutate_before_create, quote!(&self.input, self.user));
    let mutate_before_save = mutate(mutate_before_save, quote!(#typed, &self.input, self.user));
    let unused_record = |hook: &Option<TokenStream>| hook.is_none().then(|| quote!(let _ = record;));
    let (after_create_record, before_save_record, after_save_record, mutate_save_record) = (
        unused_record(&lifecycle.after_create),
        unused_record(&lifecycle.before_save),
        unused_record(&lifecycle.after_save),
        unused_record(&lifecycle.mutate_before_save),
    );
    quote! {
        /// The save of one record by `user`, within `scope`.
        struct Save<'a> {
            resource: &'a ::halogen::macro_support::DeclaredResource<'a, #user>,
            slug: &'a str,
            user: &'a #user,
            scope: Scope<'a>,
            replaceable: bool,
            input: #input,
            #model_field
        }

        impl ::halogen::macro_support::RecordSave for Save<'_> {
            fn mutate_before_create<'a>(
                &'a self,
                form: &'a mut ::halogen::macro_support::FormInput,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                #mutate_before_create
            }

            fn before_create(&self) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'_, ()>> {
                #before_create
            }

            fn insert<'a>(
                &'a self,
                form: ::halogen::macro_support::FormInput,
                translations: ::core::option::Option<::halogen::macro_support::CreatedTranslations<'a>>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
                ::std::boxed::Box::pin(async move {
                    let (scope, user) = (self.scope, self.user);
                    let using = #create_using;
                    let mut record = create_record(form, &self.input, scope, user, using).await?;
                    if let ::core::option::Option::Some(translations) = translations {
                        let form = translations.input(&::halogen::ErasedRecord::new(self.slug, &record)).await?;
                        write_translations(&mut record, form, &self.input, user).await?;
                    }
                    tenant_created(&record, #creates_itself || using.is_some()).await?;
                    ::core::result::Result::Ok(::halogen::ErasedRecord::owned(self.slug, record))
                })
            }

            fn after_create<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                #after_create_record
                #after_create
            }

            fn mutate_before_save<'a>(
                &'a self,
                form: &'a mut ::halogen::macro_support::FormInput,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                #mutate_save_record
                #mutate_before_save
            }

            fn before_save<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                #before_save_record
                #before_save
            }

            fn update<'a>(
                &'a self,
                record: &'a mut ::halogen::ErasedRecord<'static>,
                form: ::halogen::macro_support::FormInput,
                version: ::core::option::Option<&'a Value>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Saved> {
                // A model's save checked the version under the row's lock before it.
                let _ = version;
                ::std::boxed::Box::pin(async move {
                    let (resource, user) = (self.resource, self.user);
                    let _ = resource;
                    let using = #edit_using;
                    let record = record.downcast_mut::<ResourceModel>()?;
                    update_record(record, form, &self.input, user, using).await?;
                    tenant_saved(record).await?;
                    ::core::result::Result::Ok(::halogen::macro_support::Saved::Written)
                })
            }

            fn after_save<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                #after_save_record
                #after_save
            }
        }
    }
}
