//! The parts of a model resource's expansion that a relation manager's differ from: how it reaches
//! its records, whose policy decides what a user may do, its actions and the `Resource` methods that
//! depend on them.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;

use super::Context;
use super::bulk::{RunReport, bulk_items, bulk_run};
use super::columns::title_name;
use super::doctor::doctor;
use super::nesting::{NestedImpl, Nesting, nesting};
use super::soft_deleting::{SoftDeleting, soft_deleting};
use crate::args::Args;

/// The parts of the expansion that differ between a resource and a relation manager: how they reach
/// their records (`Scope`, `scoped`), whose policy decides what a user may do (`allows`), their
/// actions, and the bodies of the `Resource` methods that depend on them. Each statement of a
/// `Resource` method runs with `scope`, the `Scope` of `self`, in hand.
pub(crate) struct Mode {
    /// The items of the expansion's `const` block that only this kind has.
    pub items: TokenStream,
    /// The methods of `impl Resource` that only this kind has, such as a resource's `url`.
    pub resource_items: TokenStream,
    /// The fields of the struct that hold its actions, and their names, which `new` builds it from.
    pub action_fields: TokenStream,
    pub construct_fields: TokenStream,
    /// The fields of `schema::Table` that hold its actions.
    pub table_actions_schema: TokenStream,
    /// The statements of `rows` that add what the record's actions are, to `states` and `bulk`.
    pub row_states: TokenStream,
    /// The end of `form_record`, which returns the record with its page's header actions.
    pub form_record_actions: TokenStream,
    /// Whether the policy lets `user` view `record`, in `abilities`, where `update` holds whether it
    /// lets them update it.
    pub can_view: TokenStream,
    /// The type that implements the capabilities.
    pub target: TokenStream,
    pub slug: TokenStream,
    pub schema: TokenStream,
    pub table_actions_for: TokenStream,
    pub can_view_any: TokenStream,
    pub can_create: TokenStream,
    pub authorize_view_any: TokenStream,
    pub authorize_create: TokenStream,
    pub run_bulk_action: TokenStream,
    pub run_action: TokenStream,
    pub relation_managers: TokenStream,
    pub owner: TokenStream,
    /// The bodies of `record` and `locked_record`: the record of `key` within the user's scope, which
    /// the policy isn't asked about, as it is and locked.
    pub record: TokenStream,
    pub locked_record: TokenStream,
    pub scope: TokenStream,
    pub access: TokenStream,
    /// The checks that `new` runs on the built resource.
    pub boot_checks: TokenStream,
    /// The body of `doctor`, which inspects the model's table for `halogen:doctor`.
    pub doctor: TokenStream,
    /// The methods of the `impl Resource` of the resource itself that only it has, as a nested
    /// resource's `nest`.
    pub resource_methods: TokenStream,
    /// A nested resource's `impl Resource` of the resource bound to its parent record.
    pub nested: Option<NestedImpl>,
}

/// A resource reaches the records of its `query`, under its policy, whose methods the macro calls
/// directly.
pub(super) fn resource_mode(args: &Args, context: &Context, narrow: &TokenStream) -> Mode {
    let Context {
        resource,
        model,
        user,
        labels,
        database_transactions,
        ..
    } = *context;
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a resource's policy");
    // A method that the policy lacks resolves to its namesake in `PolicyFallback`, since the
    // policy's own methods come first, and that one's bound fails with a message that names them
    // all, rather than a list of unrelated traits that have a method of the name. The trait is in
    // scope in these paths alone, so that it never stands in for another type's function.
    // The checks share the policy's span too, so that the bound that a missing method fails is one
    // error at the policy rather than another at each check.
    // Each check asks the panel's `authorize_with` hooks first, under the ability's name, which
    // `abilities` lists.
    let policy_name = policy_name(policy);
    let policy_ability = |method: &str, takes_record: bool| {
        if takes_record {
            quote!(::halogen::PolicyAbility::of_record(#policy_name, #method))
        } else {
            quote!(::halogen::PolicyAbility::new(#policy_name, #method))
        }
    };
    let policy_check = |method: &str, takes_record: bool| {
        let ability = policy_ability(method, takes_record);
        let method = format_ident!("{method}", span = policy.span());
        let check = if takes_record {
            quote_spanned!(policy.span()=> check_record)
        } else {
            quote_spanned!(policy.span()=> check)
        };
        let record = takes_record.then(|| quote!(, record));
        quote_spanned!(policy.span()=> ::halogen::macro_support::hooked(
            #ability,
            ::core::convert::Into::<::core::option::Option<&#user>>::into(user),
            #check({
                #[allow(unused_imports)]
                use policy_fallback::PolicyFallback as _;
                #policy::#method
            }, user #record),
        ))
    };
    let export_ability = policy_ability("export", false);
    let import_ability = policy_ability("import", false);
    let reorder_ability = policy_ability("reorder", false);
    let abilities_method = {
        let view = args.view.then(|| {
            let view = policy_ability("view", true);
            quote!(#view,)
        });
        let trash = args
            .soft_deletes
            .is_some()
            .then(|| [policy_ability("restore", true), policy_ability("force_delete", true)]);
        let trash = trash.into_iter().flatten();
        let [view_any, create, update, delete] = [
            policy_ability("view_any", false),
            policy_ability("create", false),
            policy_ability("update", true),
            policy_ability("delete", true),
        ];
        quote! {
            fn abilities(&self) -> ::std::vec::Vec<::halogen::PolicyAbility> {
                let mut abilities = ::std::vec![#view_any, #create, #view #update, #delete #(, #trash)*];
                if self.export.is_some() {
                    abilities.push(#export_ability);
                }
                if self.import.is_some() {
                    abilities.push(#import_ability);
                }
                if self.table.is_reorderable() {
                    abilities.push(#reorder_ability);
                }
                abilities
            }
        }
    };
    let [view_any, create_ability, update_ability, delete_ability, view_ability] = [
        ("view_any", false),
        ("create", false),
        ("update", true),
        ("delete", true),
        ("view", true),
    ]
    .map(|(method, takes_record)| policy_check(method, takes_record));
    let SoftDeleting {
        delete: delete_write,
        model_resource: trash_model_resource,
        soft_deletes_impl,
        resource_methods: trash_methods,
        abilities: trash_abilities,
        hidden_actions,
        ..
    } = soft_deleting(args, context, |method| policy_check(method, true));
    let delete_model_write = match context.replaced_delete {
        Some(call) => quote!(async move { #call }),
        None => delete_write.clone(),
    };
    // Without `view = true`, the View page falls back to `update`.
    let (view_ability, can_view) = if args.view {
        let can_view = quote!(
            allows(scope, user, record, ::halogen::RecordAbility::View)
                .await?
                .allowed()
        );
        (view_ability, can_view)
    } else {
        (update_ability.clone(), quote!(update))
    };
    let share_views_items = crate::saved_view::share_views_items(policy, user, &view_any);
    let activity_items = (!args.without_activity_log).then(|| crate::activity_log::resource_items(policy, user));
    let revoke_ai_access_items = crate::access_token::revoke_ai_access_items(policy, user);
    let discussion_items = args
        .discussions
        .then(|| crate::discussion::resource_items(policy, user));
    let title_name = title_name(args.record_title_attribute.as_ref());
    let bulk_items = bulk_items(
        context,
        quote!(true),
        quote!(trace.write(run.run(user, &mut record)).await?;),
        title_name,
        RunReport {
            version: quote!(current_version(resource, record)),
            changes: quote!(changes(
                ::core::option::Option::Some(before),
                ::core::option::Option::Some(record)
            )?),
        },
    );
    let Nesting {
        scope_items,
        urls,
        record_urls,
        resource_methods,
        boot_checks,
        bound,
    } = nesting(args, context);
    let narrow_items = narrow_items(args, user, narrow);
    let Configured {
        urls: configured_urls,
        creates,
        methods: configured_methods,
    } = Configured::of(args, context);
    let creates_and = creates.as_ref().map(|creates| quote!(#creates &&));
    let refuse_create = creates.as_ref().map(|creates| {
        quote! {
            if !#creates {
                return ::core::result::Result::Err(::laravel::abort(404));
            }
        }
    });
    let items = quote! {
        impl ::halogen::ModelResource for #resource {
            type Model = #model;
            type User = #user;

            async fn check(
                user: &#user,
                record: &ResourceModel,
                ability: ::halogen::RecordAbility,
            ) -> ::laravel::Result<::laravel::auth::Access> {
                allows(::core::default::Default::default(), user, record, ability).await
            }

            async fn check_create(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                #create_ability.await
            }

            async fn check_export(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                resource_access(user, ::halogen::ResourceAbility::Export, false).await
            }

            #record_urls

            async fn delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                delete_record(&#labels.slug, user, ::core::clone::Clone::clone(record), ::core::option::Option::None).await
            }

            #trash_model_resource
        }

        #soft_deletes_impl

        mod policy_fallback {
            #[allow(dead_code)]
            pub trait PolicyFallback<U, R> {
                fn view_any(_: &U) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn create(_: &U) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn view(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn update(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn delete(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn restore(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn force_delete(_: &U, _: &R) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }

                fn reorder(_: &U) -> bool
                where
                    Self: ::halogen::macro_support::ResourcePolicy,
                {
                    false
                }
            }
        }

        impl<U, R> policy_fallback::PolicyFallback<U, R> for #policy {}

        // The policy's optional `export` and `import`: a method of the policy's own comes first, and
        // without one, the path names the constant of `PolicyDefaults`, which stands for the
        // ability's default. The trait is in scope in `resource_access` alone.
        mod policy_defaults {
            #[derive(Clone, Copy)]
            pub struct UseDefault;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait PolicyDefaults {
                const export: UseDefault = UseDefault;
                const import: UseDefault = UseDefault;
            }
        }

        impl policy_defaults::PolicyDefaults for #policy {}

        #share_views_items
        #activity_items
        #revoke_ai_access_items
        #discussion_items

        /// A policy method that takes no record, or the default that stands for a missing one. A
        /// method's marker is `(M,)`, which no default's marker is: over a user that is a generic
        /// parameter, another crate could implement `Ability` for the default, and the two impls
        /// would overlap.
        trait PickAbility<M> {
            fn pick<'a>(
                self,
                user: &'a #user,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A: ::laravel::auth::Ability<#user, (), M> + 'static, M: 'static> PickAbility<(M,)> for A {
            fn pick<'a>(
                self,
                user: &'a #user,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = default;
                check(self, user)
            }
        }

        impl PickAbility<policy_defaults::ByDefault> for policy_defaults::UseDefault {
            fn pick<'a>(
                self,
                user: &'a #user,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = user;
                default
            }
        }

        /// What the policy says of `ability` on the resource: `view_any` and `create` are its methods of
        /// those names, an export needs `view_any`, then the policy's `export`, if any; an import needs
        /// the policy's `import`, or else its `create`, or its `view_any` for an import that only
        /// updates records, whose rows `update` authorizes.
        async fn resource_access(
            user: &#user,
            ability: ::halogen::ResourceAbility,
            is_update_only: bool,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            use policy_defaults::PolicyDefaults as _;
            match ability {
                ::halogen::ResourceAbility::ViewAny => #view_any.await,
                ::halogen::ResourceAbility::Create => #create_ability.await,
                ::halogen::ResourceAbility::Export => {
                    let listed = #view_any.await?;
                    if !listed.allowed() {
                        return ::core::result::Result::Ok(listed);
                    }
                    let allowed = ::std::boxed::Box::pin(async {
                        ::core::result::Result::Ok(::laravel::auth::Access::allow())
                    });
                    ::halogen::macro_support::hooked(#export_ability, ::core::option::Option::Some(user), PickAbility::pick(#policy::export, user, allowed)).await
                }
                ::halogen::ResourceAbility::Import => {
                    let default = if is_update_only { #view_any } else { #create_ability };
                    ::halogen::macro_support::hooked(#import_ability, ::core::option::Option::Some(user), PickAbility::pick(#policy::import, user, default)).await
                }
            }
        }

        /// What the policy says of exporting or importing the records that `scope` reaches.
        async fn exchange_access(
            user: &#user,
            scope: Scope<'_>,
            ability: ::halogen::ResourceAbility,
            is_update_only: bool,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            let _ = scope;
            resource_access(user, ability, is_update_only).await
        }

        // The policy checks return a named type, so that a missing policy method is one error
        // rather than one more for each use of its result.

        /// Runs a policy method that takes no record, such as `create`, for a user or, with `None`, a
        /// guest, whom a method that takes `&User` denies without running.
        fn check<'a, A: ::laravel::auth::Ability<#user, (), M> + 'a, M: 'a>(
            ability: A,
            user: impl ::core::convert::Into<::core::option::Option<&'a #user>>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(ability.check(user.into(), ()))
        }

        /// Runs a policy method that takes the record, such as `update`, for a user or a guest.
        fn check_record<'a, A: ::laravel::auth::Ability<#user, &'a ResourceModel, M> + 'a, M: 'a>(
            ability: A,
            user: impl ::core::convert::Into<::core::option::Option<&'a #user>>,
            record: &'a ResourceModel,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(ability.check(user.into(), record))
        }

        /// What the policy says of `ability` on `record`, for a user or a guest.
        async fn allows<'u>(
            scope: Scope<'_>,
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            record: &ResourceModel,
            ability: ::halogen::RecordAbility,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            let _ = scope;
            let user = user.into();
            match ability {
                ::halogen::RecordAbility::View => #view_ability.await,
                ::halogen::RecordAbility::Update => #update_ability.await,
                ::halogen::RecordAbility::Delete => #delete_ability.await,
                #trash_abilities
            }
        }

        #scope_items

        #narrow_items

        /// Runs `action` on `record`, which the user may run it on, and dispatches `ActionRan`
        /// with what the action changed in the form's columns, keeping the version that the run left
        /// the record at for an undoable run's undo. The files that the run stored settle once the
        /// run's transaction commits, as a save's do.
        async fn run_record_action(
            resource: &#resource,
            user: &#user,
            action: &::halogen::action::RecordAction<#resource>,
            record: &mut ResourceModel,
            input: Map<String, Value>,
            relationships: &::halogen::action::Relationships<'_, #user>,
        ) -> ::laravel::Result<::halogen::ActionResult> {
            let before = ::core::clone::Clone::clone(&*record);
            // `DeleteAction::delete_with` deletes through the resource's path, with the action's write.
            let (result, files) = match action.replaced_delete() {
                ::core::option::Option::Some(using) => {
                    delete_record(&resource.labels.slug, user, ::core::clone::Clone::clone(&*record), ::core::option::Option::Some(using)).await?;
                    (
                        ::halogen::action::DeleteAction::deleted::<#resource>().await?,
                        ::halogen::form::StoredFiles::default(),
                    )
                }
                ::core::option::Option::None => action.run(user, record, input, relationships).await?,
            };
            // A download action's first request checked the run, which its link makes.
            if result.is_pending_download() {
                return ::core::result::Result::Ok(result);
            }
            let ran = async {
                let (panel, actor) = ::halogen::macro_support::origin(user)?;
                let key = key_value(record)?;
                ::halogen::macro_support::keep_undo_version(&resource.labels.slug, &key, || current_version(resource, record))?;
                ::laravel::event::dispatch(::halogen::events::ActionRan {
                    panel,
                    resource: resource.labels.slug.clone(),
                    key,
                    actor,
                    action: action.name().into(),
                    changes: changes(::core::option::Option::Some(&before), ::core::option::Option::Some(record))?,
                })
                .await
            }
            .await;
            settle(files, ran.is_ok()).await?;
            ran.map(|()| result)
        }

        #bulk_items

        /// What `user` may see of the View page's infolist on `model`, whose entries' suffix actions
        /// are among the resource's record actions and its View page's header's.
        async fn infolist_access(
            resource: &#resource,
            user: &#user,
            model: &ResourceModel,
            infolist: &::halogen::entries::Infolist<ResourceModel>,
        ) -> ::laravel::Result<::halogen::entries::InfolistAccess> {
            let version = current_version(resource, model)?;
            infolist
                .access_on(user, model, &[&resource.record_actions, &resource.view_actions], version.as_ref())
                .await
        }
    };
    Mode {
        items,
        resource_items: quote!(#urls #configured_urls),
        action_fields: quote! {
            record_actions: ::halogen::action::Actions<#resource>,
            toolbar_actions: ::halogen::action::BulkActions<#resource>,
            /// The list's header actions.
            index_actions: ::halogen::action::Actions<#resource>,
            /// The create page's header actions.
            create_actions: ::halogen::action::Actions<#resource>,
            /// The edit page's header actions.
            edit_actions: ::halogen::action::Actions<#resource>,
            /// The View page's header actions.
            view_actions: ::halogen::action::Actions<#resource>,
            relation_managers: ::std::vec::Vec<::halogen::relation_manager::RelationManager<#user>>,
            header_widgets: ::std::vec::Vec<::halogen::widgets::WidgetConfiguration<#user>>,
            footer_widgets: ::std::vec::Vec<::halogen::widgets::WidgetConfiguration<#user>>,
            /// The pages of a record's sub-navigation.
            sub_navigation: ::std::vec::Vec<::halogen::SubNavigationPage<#user>>,
            /// The built-in actions that run without a place of their own, such as the Restore under
            /// a delete's toast.
            hidden_actions: ::halogen::action::Actions<#resource>,
        },
        construct_fields: quote!(
            record_actions,
            toolbar_actions,
            index_actions,
            create_actions,
            edit_actions,
            view_actions,
            relation_managers,
            header_widgets,
            footer_widgets,
            sub_navigation,
            hidden_actions: #hidden_actions,
        ),
        table_actions_schema: quote! {
            record_actions: resource.record_actions.to_schema(),
            toolbar_actions: resource.toolbar_actions.to_schema(),
        },
        row_states: quote! {
            let mut actions = resource.record_actions.states(user, model).await?;
            if resource.record_actions.requires_version() {
                if let ::core::option::Option::Some(version) = &current_version(resource, model)? {
                    resource.record_actions.with_version(&mut actions, version);
                }
            }
            states.insert(key.clone(), actions);
            let allowed = resource.toolbar_actions.allowed(user, model).await?;
            if !allowed.is_empty() {
                bulk.insert(key.clone(), allowed);
            }
        },
        form_record_actions: quote! {
            let actions = match operation {
                ::halogen::form::Operation::View => &resource.view_actions,
                _ => &resource.edit_actions,
            };
            let mut action_states = actions.states(user, model).await?;
            if actions.requires_version() {
                if let ::core::option::Option::Some(version) = &current_version(resource, model)? {
                    actions.with_version(&mut action_states, version);
                }
            }
            ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                key,
                record,
                entry_urls,
                header_actions: actions.to_schema_for(user).await?,
                action_states,
                can_view,
                locked_form,
                infolist,
            })
        },
        can_view,
        target: quote!(#resource),
        slug: quote!(&self.labels.slug),
        schema: quote!(resource_schema(self)),
        table_actions_for: quote! {
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(::halogen::macro_support::TableActions {
                    record_actions: self.record_actions.to_schema_for(user).await?,
                    toolbar_actions: self.toolbar_actions.to_schema_for(user).await?,
                })
            })
        },
        can_view_any: quote!({
            let _ = scope;
            ::core::result::Result::Ok(#view_any.await?.allowed())
        }),
        can_create: quote!({
            let _ = scope;
            ::core::result::Result::Ok(#creates_and #create_ability.await?.allowed())
        }),
        authorize_view_any: quote!(trace.authorize(#view_any).await?.authorize()?;),
        authorize_create: quote! {
            #refuse_create
            trace.authorize(#create_ability).await?.authorize()?;
        },
        run_bulk_action: bulk_run(database_transactions, user, &quote!(true)),
        run_action: quote! {
            let name = action;
            // The pages' header actions run here too, such as the edit page's Delete.
            let action = self
                .record_actions
                .find(action)
                .or_else(|_| self.edit_actions.find(action))
                .or_else(|_| self.view_actions.find(action))
                .or_else(|_| self.hidden_actions.find(action))?;
            let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), action.name());
            let record = trace.query(find(user, key, scope)).await?;
            trace.authorize(action.authorize(user, &record)).await?;
            action.throttle(user, &self.labels.slug, key).await?;
            if let ::core::option::Option::Some(replica) = action.replica() {
                // The copy is created as the create page creates a record, from the values of the
                // record's edit page, with the create's own transaction and `RecordCreated`.
                let Value::Object(values) = edit_record(self, &record)? else {
                    return ::core::result::Result::Err(::laravel::abort(500));
                };
                let input = replica.input(values, &record);
                let saved = self.store_input(&self.form, user, input, related, database_transactions, ::core::option::Option::None, ::core::option::Option::None).await?;
                return ::halogen::macro_support::replicated(self, saved).await;
            }
            let relationships = ::halogen::action::Relationships::new(self, related).for_action(name);
            let mut input = input;
            // The selected records' keys reach the action only for the records in the scope.
            if let ::core::option::Option::Some(field) = action.selected_records_field() {
                let wanted: ::std::vec::Vec<RouteKey> =
                    ::halogen::macro_support::selected_keys(input.remove(field), self.table.selection_limit())?;
                let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                let records: ::std::vec::Vec<ResourceModel> =
                    trace.query(scoped(user, scope).filter(column(route_key_name).is_in(wanted)).get()).await?;
                let mut keys = ::std::vec::Vec::with_capacity(records.len());
                for selected in &records {
                    keys.push(to_json(selected)?[route_key_name].clone());
                }
                input.insert(field.to_owned(), Value::Array(keys));
            }
            transaction(#database_transactions, async || {
                // Inside the run's transaction, the row stays locked until it ends, and
                // the locked row is authorized again, since a run that came first, such
                // as a change of author, may have taken it out of the user's reach.
                let mut record = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
                trace.authorize(action.authorize(user, &record)).await?;
                if action.requires_version() {
                    let current = current_version(self, &record)?;
                    action.check_version(version, current.as_ref(), &self.labels.model_label.text()).await?;
                }
                trace.write(run_record_action(self, user, action, &mut record, input, &relationships)).await
            })
            .await
        },
        relation_managers: quote!(&self.relation_managers),
        owner: quote! {
            let model = find(user, key, scope).await?;
            let ability = match page {
                ::halogen::macro_support::RecordPage::Edit => ::halogen::RecordAbility::Update,
                ::halogen::macro_support::RecordPage::View => ::halogen::RecordAbility::View,
            };
            allows(scope, user, &model, ability).await?.authorize()?;
            ::core::result::Result::Ok(::halogen::relation_manager::Owner::new(model))
        },
        record: quote! {
            let model = find(user, key, scope).await?;
            ::core::result::Result::Ok(::halogen::relation_manager::Owner::new(model))
        },
        locked_record: quote! {
            let model = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
            ::core::result::Result::Ok(::halogen::relation_manager::Owner::new(model))
        },
        scope: quote! {
            ::halogen::relation_manager::ModelQuery::new(untrashed(scoped_query_of(query.downcast(), user, scope)))
        },
        access: quote! {
            let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
            allows(scope, user, record, ability).await
        },
        boot_checks,
        resource_methods: quote! {
            #resource_methods
            #trash_methods
            #abilities_method
            #configured_methods

            fn policy_allows<'a>(
                &'a self,
                user: &'a #user,
                ability: ::halogen::ResourceAbility,
                is_update_only: bool,
            ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
                ::std::boxed::Box::pin(async move {
                    ::core::result::Result::Ok(resource_access(user, ability, is_update_only).await?.allowed())
                })
            }

            fn delete_model<'a>(
                &'a self,
                user: &'a #user,
                record: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let _ = user;
                    let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
                    let record = ::core::clone::Clone::clone(record);
                    #delete_model_write.await?;
                    ::core::result::Result::Ok(())
                })
            }

            fn undo_offer<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                undo: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::NotificationAction>> {
                ::std::boxed::Box::pin(async move {
                    let action = self
                        .record_actions
                        .find(undo)
                        .or_else(|_| self.edit_actions.find(undo))
                        .or_else(|_| self.view_actions.find(undo))
                        .or_else(|_| self.hidden_actions.find(undo))?;
                    let record = find(user, key, self.current_scope()).await?;
                    action.undo_offer(user, &record).await
                })
            }

            fn record_version(
                &self,
                record: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ) -> ::laravel::Result<::core::option::Option<Value>> {
                let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
                current_version(self, record)
            }

            fn locked_owner<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::relation_manager::Owner> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let model = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
                    allows(scope, user, &model, ::halogen::RecordAbility::View).await?.authorize()?;
                    ::core::result::Result::Ok(::halogen::relation_manager::Owner::new(model))
                })
            }
        },
        nested: bound,
        doctor: doctor(args),
    }
}

/// `narrow`, which narrows a query to the records that the user, or a guest with `None`, may reach
/// through the resource: the request's tenant's, when a tenant owns them, of its `query`, which
/// `narrow_hook` calls. A configurable resource's `narrow_in` narrows it for the registration of a
/// `Scope`, and its `narrow` for the configuration's `Default`. `scoped_query_of` narrows a query in
/// a `Scope`, as a related resource's scope bounds the records that a write may choose and a widget on
/// a nested resource's page counts its parent record's records alone.
fn narrow_items(args: &Args, user: &syn::Path, narrow_hook: &TokenStream) -> TokenStream {
    match &args.configuration {
        None => {
            let scoped = match (&args.parent, &args.parent_relationship) {
                (Some(_), Some(_)) => quote! {
                    match scope.0 {
                        ::core::option::Option::Some(parent) => under_parent(narrow(query, user), parent),
                        ::core::option::Option::None => narrow(query, user),
                    }
                },
                _ => quote! {
                    let _ = scope;
                    narrow(query, user)
                },
            };
            quote! {
                fn narrow(
                    query: ::laravel::db::Builder<ResourceModel>,
                    user: ::core::option::Option<&#user>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    let query = tenant_scope(query);
                    #narrow_hook
                }

                fn scoped_query_of(
                    query: ::laravel::db::Builder<ResourceModel>,
                    user: ::core::option::Option<&#user>,
                    scope: Scope<'_>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    #scoped
                }
            }
        }
        Some(configuration) => quote! {
            fn narrow(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                narrow_in(query, user, ::core::default::Default::default())
            }

            fn narrow_in(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let query = tenant_scope(query);
                let declared: #configuration = ::core::default::Default::default();
                let configuration = scope.0.unwrap_or(&declared);
                let _ = configuration;
                #narrow_hook
            }

            fn scoped_query_of(
                query: ::laravel::db::Builder<ResourceModel>,
                user: ::core::option::Option<&#user>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                narrow_in(query, user, scope)
            }
        },
    }
}

/// What a resource's `configuration` adds: the URLs of a registration's pages, whether the
/// registration creates records, and its `has_create_page`, which a simple resource's says no to
/// already.
struct Configured {
    urls: TokenStream,
    /// Whether the registration of `self` creates records, for a configurable resource.
    creates: Option<TokenStream>,
    methods: TokenStream,
}

impl Configured {
    fn of(args: &Args, context: &Context) -> Self {
        let Context { user, labels, .. } = *context;
        let Some(configuration) = &args.configuration else {
            return Self {
                urls: TokenStream::new(),
                creates: None,
                methods: TokenStream::new(),
            };
        };
        let page_url = match args.simple {
            true => quote!(simple_url),
            false => quote!(url),
        };
        let has_create_page = (!args.simple).then(|| {
            quote! {
                fn has_create_page(&self) -> bool {
                    ::halogen::ResourceConfiguration::has_create_page(&self.configuration)
                }
            }
        });
        Self {
            urls: quote! {
                /// The URL of one of the pages of the resource's registration that `configuration`
                /// configures, in the panel `Admin`, as in
                /// `PostResource::configured_url(&Shelf::Archived, ResourcePage::Edit(&post.id))`.
                pub fn configured_url(
                    configuration: &#configuration,
                    page: ::halogen::ResourcePage<'_, RouteKey>,
                ) -> ::laravel::Result<::std::string::String> {
                    Self::configured_url_in::<::halogen::Admin>(configuration, page)
                }

                /// The URL of one of the pages of the resource's registration that `configuration`
                /// configures, in the panel `W`.
                pub fn configured_url_in<W: ::halogen::PanelId>(
                    configuration: &#configuration,
                    page: ::halogen::ResourcePage<'_, RouteKey>,
                ) -> ::laravel::Result<::std::string::String> {
                    page.#page_url::<#user, W>(&labels_of(configuration).slug)
                }
            },
            creates: Some(quote!(::halogen::ResourceConfiguration::has_create_page(
                &self.configuration
            ))),
            methods: quote! {
                #has_create_page

                fn default_registration_slug(&self) -> ::core::option::Option<::std::string::String> {
                    ::core::option::Option::Some(#labels.slug)
                }
            },
        }
    }
}

/// The name of `policy`, a path to its type as the resource names it, by which
/// `halogen::PolicyAbility` tells its abilities apart: `PostPolicy` for `crate::models::PostPolicy`.
pub(super) fn policy_name(policy: &syn::Path) -> String {
    policy
        .segments
        .last()
        .map_or_else(String::new, |segment| segment.ident.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn methods(args: TokenStream) -> String {
        let none = quote!();
        let value = quote!(::core::default::Default::default());
        let user: syn::Path = syn::parse_quote!(User);
        let args = Args::parse(args).unwrap();
        let context = Context {
            resource: &format_ident!("PostResource"),
            model: &args.model,
            user: &user,
            labels: &value,
            database_transactions: &value,
            navigation_icon: &value,
            replaced_delete: None,
        };
        resource_mode(&args, &context, &none).resource_methods.to_string()
    }

    #[test]
    fn the_resource_lists_the_abilities_that_it_checks_by_its_policys_name() {
        let code = methods(quote!(model = Post, policy = crate::models::PostPolicy));
        assert!(
            code.contains(
                ":: std :: vec ! [:: halogen :: PolicyAbility :: new (\"PostPolicy\" , \"view_any\") , :: halogen :: \
                 PolicyAbility :: new (\"PostPolicy\" , \"create\") , :: halogen :: PolicyAbility :: of_record \
                 (\"PostPolicy\" , \"update\") , :: halogen :: PolicyAbility :: of_record (\"PostPolicy\" , \"delete\")]"
            ),
            "{code}"
        );
        assert!(code.contains("if self . export . is_some ()"), "{code}");

        let code = methods(quote!(
            model = Post,
            policy = PostPolicy,
            view = true,
            soft_deletes = Post::deleted_at
        ));
        for ability in [
            "PolicyAbility :: of_record (\"PostPolicy\" , \"view\") ,",
            "PolicyAbility :: of_record (\"PostPolicy\" , \"restore\")",
            "PolicyAbility :: of_record (\"PostPolicy\" , \"force_delete\")",
        ] {
            assert!(code.contains(ability), "{ability} in {code}");
        }
    }
}
