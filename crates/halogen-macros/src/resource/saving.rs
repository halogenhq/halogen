//! A record's create and update: the model's typed writes or the resource's replacements of them,
//! the relating of a relation manager's created record to its owner, the writes that an action's
//! `using` replaces, and `store_input` and `update_input`, which run them with the form's
//! validation, files, related records, hooks and events.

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
    /// The body of `create_record`: the model's create, or the resource's `create_using`.
    pub(super) model_create: TokenStream,
    /// The body of `update_record`: the model's update, or the resource's `save_using`.
    pub(super) model_update: TokenStream,
    /// Puts the owner's key into a replaced create's data, for a relation manager's `foreign_key`.
    pub(super) relate_data: TokenStream,
    /// Attaches the record that a replaced create returns to a relation manager's owner.
    pub(super) relate_created: TokenStream,
    /// The `using` of a relation manager header's `CreateAction`, which replaces the create.
    pub(super) create_action_using: TokenStream,
    /// The `using` of an `EditAction` that edits in a modal, which replaces the update.
    pub(super) edit_action_using: TokenStream,
    /// The constructor's checks of the replaced writes.
    pub(super) write_checks: TokenStream,
    /// Whether the resource's `create_using` inserts, so that a create sets no column itself.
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
        let (create_using, save_using) = (&lifecycle.create_using, &lifecycle.save_using);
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
        if let (Some(write), Some(_)) = (function("create_using"), &args.parent_relationship) {
            return Err(syn::Error::new_spanned(
                &write.sig.ident,
                "a nested resource creates its records under the parent record that binds them, so it takes no \
                 `create_using`",
            ));
        }
        // An action's `using` replaces the write where the action writes: a manager header's
        // `CreateAction`, and the `EditAction` of a manager's rows or a simple resource's list, which edit
        // in a modal. A resource's `EditAction` opens its edit page, whose save is the resource's own.
        let edits_in_modal = manager.is_some() || args.simple;
        let create_action_using = match &manager {
            Some(_) => quote! {
                self.header_actions
                    .iter()
                    .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create)
                    .and_then(|entry| entry.create_using::<ResourceModel, #user>())
            },
            None => quote!(::core::option::Option::None),
        };
        let edit_action_using = match edits_in_modal {
            true => quote! {
                self.record_actions
                    .find(::halogen::schema::BuiltinActionName::Edit.as_str())
                    .ok()
                    .and_then(|action| action.save_using())
            },
            false => quote!(::core::option::Option::None),
        };
        let edit_using_check = (!edits_in_modal).then(|| {
            quote! {
                let edit = ::halogen::schema::BuiltinActionName::Edit.as_str();
                let replaced = [&record_actions, &edit_actions, &view_actions]
                    .into_iter()
                    .any(|actions| actions.find(edit).is_ok_and(|action| action.save_using().is_some()));
                if replaced {
                    problems.push(::std::format!(
                        "{}'s `EditAction::using` replaces nothing: its `EditAction` opens the edit page, whose save \
                         the resource's `save_using` replaces",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        });
        let create_using_checks = manager.as_ref().map(|_| {
            let replaces = create_using.is_some();
            quote! {
                let create = header_actions
                    .iter()
                    .find(|entry| entry.action() == ::halogen::relation_manager::ManagerAction::Create);
                if create.is_some_and(|entry| entry.replaces_write() && entry.create_using::<ResourceModel, #user>().is_none()) {
                    problems.push(::std::format!(
                        "{}'s `CreateAction::using` takes a `{}` and a `{}`, the related model and the panel's user",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#model_name),
                        ::core::stringify!(#user),
                    ));
                }
                if !#relates_created && (#replaces || create.is_some_and(|entry| entry.replaces_write())) {
                    problems.push(::std::format!(
                        "{} can't relate the record that its replaced create returns to the owner: offer \
                         `AttachAction` for a `#[belongs_to_many]` relation, or name the relation's `foreign_key`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        });
        let write_checks = quote!(#edit_using_check #create_using_checks);
        let creates_itself = create_using.is_some();
        let model_create = match &create_using {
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
        let model_update = match &save_using {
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
            create_action_using,
            edit_action_using,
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
    let edit_action_using = &saving.edit_action_using;
    quote! {
        impl #write_target {
            /// Creates a record from `input`, as the create page writes it, or an import's row with
            /// its columns, `imported`. The form writes an import's columns even when it shows them
            /// disabled or read-only.
            ///
            /// Boxed, as is `update_input`: on the `sync` queue an import's whole run nests inside the
            /// request that starts it, and each caller's stack would otherwise hold the write's future.
            fn store_input<'a>(
                &'a self,
                user: &'a #user,
                input: Map<String, Value>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
                database_transactions: bool,
                imported: ::core::option::Option<&'a [&'a str]>,
                using: ::core::option::Option<&'a ::halogen::CreateUsing<ResourceModel, #user>>,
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
                        let mut form = trace
                            .validate(validate(
                                &self.form,
                                ::halogen::form::Operation::Create,
                                user,
                                ::core::option::Option::None,
                                input,
                                related,
                                imported,
                            ))
                            .await?;
                        #take_extra_input
                        files = form
                            .store_files(&self.form, ::halogen::ResourceIdentity::<#user>::slug(self), ::core::option::Option::None, ::core::option::Option::None)
                            .await?;
                        #take_links
                        #take_children
                        #mutate_before_create
                        #before_create
                        let record = trace.write(create_record(form, scope, user, using)).await?;
                        tenant_created(&record).await?;
                        #sync_create
                        #write_create_children
                        let #extended_mut changes = changes(::core::option::Option::None, ::core::option::Option::Some(&record))?;
                        #add_changes
                        #add_child_changes
                        let (panel, actor) = ::halogen::macro_support::origin(user)?;
                        ::laravel::event::dispatch(::halogen::events::RecordCreated {
                            panel,
                            resource: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                            key: key_value(&record)?,
                            actor,
                            changes,
                        })
                        .await?;
                        #after_create
                        saved(user, &record, scope, true).await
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
                        ::core::option::Option::None => #edit_action_using,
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
                        let mut form = trace
                            .validate(validate(
                                &self.form,
                                ::halogen::form::Operation::Edit,
                                user,
                                ::core::option::Option::Some(&record),
                                input,
                                related,
                                imported,
                            ))
                            .await?;
                        #take_extra_input
                        let stored = to_json(&record)?;
                        files = form
                            .store_files(&self.form, ::halogen::ResourceIdentity::<#user>::slug(self), ::core::option::Option::Some(&stored), ::core::option::Option::Some(&key_value(&record)?))
                            .await?;
                        #take_links
                        #take_children
                        #mutate_before_save
                        #before_save
                        // Called as a function, so that a struct that isn't a model stays one error.
                        let before = ::core::clone::Clone::clone(&record);
                        trace.write(update_record(&mut record, form, user, using)).await?;
                        tenant_saved(&record).await?;
                        #sync_update
                        #write_update_children
                        let #extended_mut changes = changes(::core::option::Option::Some(&before), ::core::option::Option::Some(&record))?;
                        #add_changes
                        #add_child_changes
                        if !changes.is_empty() {
                            let (panel, actor) = ::halogen::macro_support::origin(user)?;
                            ::laravel::event::dispatch(::halogen::events::RecordUpdated {
                                panel,
                                resource: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                                key: key_value(&record)?,
                                actor,
                                changes,
                            })
                            .await?;
                        }
                        #after_save
                        ::core::result::Result::Ok(::halogen::macro_support::Update::Saved(saved(user, &record, scope, false).await?))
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
                fn create_using(data: FormData<Post>, user: &User) -> laravel::Result<Post> {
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
                    .contains("PostResource :: create_using (data , user) ?")
            );
        });
    }

    #[test]
    fn a_nested_resource_creates_under_its_parent_record() {
        let replaced = quote!(
            impl AgendaItemResource {
                fn create_using(data: FormData<AgendaItem>, user: &User) -> laravel::Result<AgendaItem> {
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
            assert!(error.contains("so it takes no `create_using`"), "{error}");
        });
    }
}
