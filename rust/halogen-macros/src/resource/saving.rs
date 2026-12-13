//! A record's create and update: the model's typed writes or the resource's replacements of them,
//! the relating of a relation manager's created record to its owner, the writes that an action's
//! `create_with` or `save_with` replaces, and `store_input` and `update_input`, which run them with
//! the form's validation, files, related records, hooks and events.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use super::Declaration;
use super::has_many::HasManyCode;
use super::lifecycle::Lifecycle;
use super::links::Links;
use super::transactions::Transactions;
use super::version::Version;
use super::writes::write;
use crate::relation_manager::Manager;

/// The writes of a create and an update.
pub(super) struct Saving {
    /// The body of the generated `create_record`: the model's create, or the resource's own `create_record`.
    pub(super) model_create: TokenStream,
    /// The body of `update_record`: the model's update, or the resource's `save_record`.
    pub(super) model_update: TokenStream,
    /// Puts the owner's key into a replaced create's data, for a relation manager's `foreign_key`.
    pub(super) relate_data: TokenStream,
    /// Attaches the record that a replaced create returns to a relation manager's owner.
    pub(super) relate_created: TokenStream,
    /// The `create_with` of a relation manager header's `CreateAction`, which replaces the create.
    pub(super) create_action_write: TokenStream,
    /// The `save_with` of an `EditAction` that edits in a modal, which replaces the update.
    pub(super) edit_action_write: TokenStream,
    /// The constructor's checks of the replaced writes.
    pub(super) write_checks: TokenStream,
    /// Whether the resource's `create_record` inserts, so that a create sets no column itself.
    pub(super) creates_itself: bool,
}

impl Saving {
    /// The writes of the form's `columns`.
    pub(super) fn of(
        declaration: &Declaration,
        columns: &[Ident],
        lifecycle: &Lifecycle,
        version: &Version,
    ) -> syn::Result<Self> {
        let Declaration {
            args,
            resource,
            model_name,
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
        let create = match &manager {
            None => match &args.parent_relationship {
                Some(relation) => write(
                    quote!(create),
                    quote!(tenant_fill(ResourceModel::create().#relation(match scope.0 {
                        ::core::option::Option::Some(parent) => parent,
                        ::core::option::Option::None => return ::core::result::Result::Err(::laravel::abort(404)),
                    }))?),
                    columns,
                ),
                None => write(quote!(create), quote!(tenant_fill(ResourceModel::create())?), columns),
            },
            Some(Manager { relation, .. }) => write(
                quote!(create),
                quote!(tenant_fill(OwnerModel::#relation(scope.owner).create())?),
                columns,
            ),
        };
        let update = write(quote!(update), quote!(record.update()), columns);
        // A record that a replaced create returns in a relation manager is the owner's: the owner's key
        // goes into the data for the manager's `foreign_key`, and a `#[belongs_to_many]` relation, which
        // its manager attaches through, attaches it unless the replacement returned a record that the
        // owner has already. A manager with neither can't relate it, which `new` reports.
        let (relate_data, relate_created, relates_created) = match &manager {
            None => (TokenStream::new(), TokenStream::new(), true),
            Some(Manager { uses, foreign_key, .. }) => match (uses.attach, foreign_key) {
                (Some(_), _) => (
                    TokenStream::new(),
                    quote! {
                        let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                        let related = related_query(scope.owner).filter(column(key).eq(key_of(&record))).exists().await?;
                        if !related {
                            attach(scope.owner, &record).await?;
                        }
                    },
                    true,
                ),
                (None, Some(column)) => (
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
                    true,
                ),
                (None, None) => (
                    TokenStream::new(),
                    quote!(::core::result::Result::<(), ::laravel::Error>::Err(::laravel::abort(500))?;),
                    false,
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
        let create_action_write = match &manager {
            Some(_) => quote! {
                self.header_actions
                    .iter()
                    .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create)
                    .and_then(|entry| entry.replaced_create::<ResourceModel, #user>())
            },
            None => quote!(::core::option::Option::None),
        };
        let edit_action_write = match edits_in_modal {
            true => quote! {
                self.record_actions
                    .find(::halogen::schema::BuiltinActionName::Edit.as_str())
                    .ok()
                    .and_then(|action| action.replaced_save())
            },
            false => quote!(::core::option::Option::None),
        };
        let edit_write_check = (!edits_in_modal).then(|| {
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
        });
        let create_write_checks = manager.as_ref().map(|_| {
            let replaces = replaced_create.is_some();
            quote! {
                let create = header_actions
                    .iter()
                    .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create);
                if create.is_some_and(|entry| entry.has_replaced_write() && entry.replaced_create::<ResourceModel, #user>().is_none()) {
                    problems.push(::std::format!(
                        "{}'s `CreateAction::create_with` takes a `{}` and a `{}`, the related model and the panel's user",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#model_name),
                        ::core::stringify!(#user),
                    ));
                }
                if !#relates_created && (#replaces || create.is_some_and(|entry| entry.has_replaced_write())) {
                    problems.push(::std::format!(
                        "{} can't relate the record that its replaced create returns to the owner: offer \
                         `AttachAction` for a `#[belongs_to_many]` relation, or name the relation's `foreign_key`",
                        ::core::stringify!(#resource),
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
                #update
                #increment_version
                update.await?;
                ::core::result::Result::Ok(())
            },
        };
        Ok(Self {
            model_create,
            model_update,
            relate_data,
            relate_created,
            create_action_write,
            edit_action_write,
            write_checks,
            creates_itself,
        })
    }
}

/// What `store_input` and `update_input` run.
pub(super) struct Writes<'a> {
    pub(super) user: &'a syn::Path,
    /// Authorizes the create.
    pub(super) authorize_create: &'a TokenStream,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) links: &'a Links,
    pub(super) children: &'a HasManyCode,
    pub(super) transactions: &'a Transactions,
    pub(super) version: &'a Version,
    pub(super) saving: &'a Saving,
    /// Makes a save's changes and a conflict's record mutable, to take those of the related records.
    pub(super) extended_mut: &'a Option<TokenStream>,
    /// The check of the version that an update sends back.
    pub(super) check_version: &'a Option<TokenStream>,
}

/// `store_input` and `update_input` for `write_target`, the type that implements `Resource`.
pub(super) fn write_impl(write_target: &TokenStream, writes: &Writes) -> TokenStream {
    let Writes {
        user,
        authorize_create,
        lifecycle,
        links,
        children,
        transactions,
        version,
        saving,
        extended_mut,
        check_version,
    } = writes;
    let Lifecycle {
        take_extra_input,
        before_create,
        after_create,
        before_save,
        after_save,
        mutate_before_create,
        mutate_before_save,
        ..
    } = lifecycle;
    let Links {
        take: take_links,
        sync_create,
        sync_update,
        add_changes,
        ..
    } = links;
    let HasManyCode {
        keys: child_keys,
        keys_ref: child_keys_ref,
        stored: stored_children,
        take: take_children,
        write_create: write_create_children,
        write_update: write_update_children,
        add_changes: add_child_changes,
        ..
    } = children;
    let Transactions {
        store: store_transactions,
        update: update_transactions,
        check_form_locked,
        declare_checked,
        ..
    } = transactions;
    let take_version = &version.take;
    let edit_action_write = &saving.edit_action_write;
    quote! {
        impl #write_target {
            /// Creates a record from `input`, as the create page writes it, or an import's row with
            /// its columns, `imported`, through `declared`, the resource's form or a create option
            /// form's. The form writes an import's columns even when it shows them disabled or
            /// read-only.
            ///
            /// Boxed, as is `update_input`: on the `sync` queue an import's whole run nests inside the
            /// request that starts it, and each caller's stack would otherwise hold the write's future.
            #[allow(clippy::too_many_arguments)]
            fn store_input<'a>(
                &'a self,
                declared: &'a ::halogen::form::Form<ResourceModel>,
                user: &'a #user,
                input: Map<String, Value>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
                database_transactions: bool,
                imported: ::core::option::Option<&'a [&'a str]>,
                using: ::core::option::Option<&'a ::halogen::ReplacedCreate<ResourceModel, #user>>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SavedRecord> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let action = if imported.is_some() { "import" } else { "store" };
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), action);
                    let imported = imported.unwrap_or_default();
                    #authorize_create
                    let mut files = ::halogen::form::StoredFiles::default();
                    #child_keys
                    let saved = transaction(#store_transactions, async || {
                        let mut form = ::halogen::macro_support::boxed(|| {
                            trace.validate(validate(
                                declared,
                                ::halogen::form::Operation::Create,
                                user,
                                ::core::option::Option::None,
                                input,
                                related,
                                imported,
                            ))
                        })
                        .await?;
                        #take_extra_input
                        let child_keys = #child_keys_ref;
                        files = ::halogen::macro_support::boxed(|| {
                            form.store_files(declared, ::halogen::ResourceIdentity::<#user>::slug(self), ::core::option::Option::None, ::core::option::Option::None, child_keys)
                        })
                        .await?;
                        #take_links
                        #take_children
                        #mutate_before_create
                        #before_create
                        let record = ::halogen::macro_support::boxed(|| trace.write(create_record(form, scope, user, using))).await?;
                        tenant_created(&record).await?;
                        #sync_create
                        #write_create_children
                        let #extended_mut changes = changes(::core::option::Option::None, ::core::option::Option::Some(&record))?;
                        #add_changes
                        #add_child_changes
                        let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                        let key = key_value(&record)?;
                        ::halogen::macro_support::boxed(|| {
                            ::laravel::event::dispatch(::halogen::events::RecordCreated {
                                panel,
                                resource: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                                key,
                                actor,
                                origin,
                                changes,
                            })
                        })
                        .await?;
                        #after_create
                        ::halogen::macro_support::boxed(|| saved(user, &record, scope, true)).await
                    })
                    .await;
                    settle(files, saved.is_ok()).await?;
                    saved
                })
            }

            /// Updates the record whose route key is `key` from `input`, as `store_input` creates one.
            fn update_input<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                input: Map<String, Value>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
                database_transactions: bool,
                imported: ::core::option::Option<&'a [&'a str]>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Update> {
                ::std::boxed::Box::pin(async move {
                    // An import writes through the model, whatever the Edit action replaces.
                    let using = match imported {
                        ::core::option::Option::Some(_) => ::core::option::Option::None,
                        ::core::option::Option::None => #edit_action_write,
                    };
                    #take_version
                    let scope = self.current_scope();
                    let action = if imported.is_some() { "import" } else { "update" };
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), action);
                    let imported = imported.unwrap_or_default();
                    let mut record = trace.query(find(user, key, scope)).await?;
                    trace.authorize(allows(scope, user, &record, ::halogen::RecordAbility::Update)).await?.authorize()?;
                    if let ::core::option::Option::Some(reason) = form_locked(&record, user).await {
                        return ::core::result::Result::Err(::laravel::abort_with(409, reason));
                    }
                    let mut files = ::halogen::form::StoredFiles::default();
                    #child_keys
                    let updated = transaction(#update_transactions, async || {
                        #check_form_locked
                        #declare_checked
                        #check_version
                        ::halogen::macro_support::check_written_cell(&self.table, &record)?;
                        let mut form = ::halogen::macro_support::boxed(|| {
                            trace.validate(validate(
                                &self.form,
                                ::halogen::form::Operation::Edit,
                                user,
                                ::core::option::Option::Some(&record),
                                input,
                                related,
                                imported,
                            ))
                        })
                        .await?;
                        #take_extra_input
                        let stored = to_json(&record)?;
                        #stored_children
                        let key = key_value(&record)?;
                        let child_keys = #child_keys_ref;
                        files = ::halogen::macro_support::boxed(|| {
                            form.store_files(&self.form, ::halogen::ResourceIdentity::<#user>::slug(self), ::core::option::Option::Some(&stored), ::core::option::Option::Some(&key), child_keys)
                        })
                        .await?;
                        #take_links
                        #take_children
                        #mutate_before_save
                        #before_save
                        // Called as a function, so that a struct that isn't a model stays one error.
                        let before = ::core::clone::Clone::clone(&record);
                        ::halogen::macro_support::boxed(|| trace.write(update_record(&mut record, form, user, using))).await?;
                        tenant_saved(&record).await?;
                        #sync_update
                        #write_update_children
                        let #extended_mut changes = changes(::core::option::Option::Some(&before), ::core::option::Option::Some(&record))?;
                        #add_changes
                        #add_child_changes
                        if !changes.is_empty() {
                            let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
                            let key = key_value(&record)?;
                            ::halogen::macro_support::boxed(|| {
                                ::laravel::event::dispatch(::halogen::events::RecordUpdated {
                                    panel,
                                    resource: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                                    key,
                                    actor,
                                    origin,
                                    changes,
                                })
                            })
                            .await?;
                        }
                        #after_save
                        ::core::result::Result::Ok(::halogen::macro_support::Update::Saved(::halogen::macro_support::boxed(|| saved(user, &record, scope, false)).await?))
                    })
                    .await;
                    settle(files, updated.is_ok()).await?;
                    updated
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_create_writes_each_column_unless_the_resource_replaces_it() {
        let columns = [quote::format_ident!("title")];
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let saving = Saving::of(
                    declaration,
                    &columns,
                    &Lifecycle::of(declaration),
                    &Version::of(declaration, false),
                );
                let saving = saving.unwrap();
                assert!(
                    saving
                        .model_create
                        .to_string()
                        .contains("through (& ResourceModel :: title , create) . title (value)"),
                    "{}",
                    saving.model_create
                );
                assert!(!saving.creates_itself);
            },
        );
        let replaced = quote!(
            impl PostResource {
                fn create_record(data: FormData<Post>, user: &User) -> laravel::Result<Post> {
                    todo!()
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), replaced, |declaration| {
            let saving = Saving::of(
                declaration,
                &columns,
                &Lifecycle::of(declaration),
                &Version::of(declaration, false),
            );
            let saving = saving.unwrap();
            assert!(saving.creates_itself);
            assert!(
                saving
                    .model_create
                    .to_string()
                    .contains("PostResource :: create_record (data , user) ?")
            );
        });
    }

    #[test]
    fn a_nested_resource_creates_under_its_parent_record() {
        let replaced = quote!(
            impl AgendaItemResource {
                fn create_record(data: FormData<AgendaItem>, user: &User) -> laravel::Result<AgendaItem> {
                    todo!()
                }
            }
        );
        let args = quote!(
            model = AgendaItem,
            policy = AgendaItemPolicy,
            parent = MeetupResource,
            parent_relationship = AgendaItem::meetup
        );
        declared(args, replaced, |declaration| {
            let saving = Saving::of(
                declaration,
                &[],
                &Lifecycle::of(declaration),
                &Version::of(declaration, false),
            );
            let error = saving.err().unwrap().to_string();
            assert!(error.contains("so it takes no `create_record`"), "{error}");
        });
    }
}
