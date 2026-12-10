//! The `impl Resource` of a resource or a relation manager, which a nested resource emits again for
//! the resource bound to its parent record: its identity and sidebar item, its form, the options it
//! offers to other resources' relationships, its reads and its writes.

use proc_macro2::TokenStream;
use quote::quote;

use super::mode::Mode;
use super::navigation::Navigation;

/// What every `impl Resource` of the expansion shares.
pub(super) struct ResourceImpl<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) mode: &'a Mode,
    pub(super) navigation: &'a Navigation,
    /// `is_simple` and `cluster`, when the resource is simple or in a cluster.
    pub(super) simple_and_cluster: &'a TokenStream,
    pub(super) tenancy_methods: &'a TokenStream,
    /// The model each relationship of the form and filter of the table relates, by its name.
    pub(super) relationship_types: &'a [TokenStream],
    pub(super) link_types: &'a [TokenStream],
    pub(super) child_types: &'a [TokenStream],
    pub(super) title_column: &'a TokenStream,
    /// Fills the options of the table's relationship filters into the list's schema.
    pub(super) filter_relationship_options: &'a TokenStream,
    /// The methods of the capabilities that the resource has: its export and import, saved views,
    /// AI access, activity log, discussions, queued actions and global search.
    pub(super) capabilities: &'a TokenStream,
    pub(super) create_action_using: &'a TokenStream,
    /// The methods of the parts of the resource's pages (see `page_methods`).
    pub(super) page_methods: &'a TokenStream,
}

/// `impl_header`'s block, with the methods that its kind alone has, `methods`, the slug of `slug`
/// and the schema of `schema`.
pub(super) fn resource_impl(
    parts: &ResourceImpl,
    impl_header: &TokenStream,
    slug: &TokenStream,
    schema: &TokenStream,
    methods: &TokenStream,
) -> TokenStream {
    let navigation = navigation_methods(parts);
    let form = form_methods(parts);
    let options = option_methods(parts);
    let reads = read_methods(parts);
    let writes = write_methods(parts);
    quote! {
        #impl_header {
            fn slug(&self) -> &str {
                #slug
            }

            #methods

            #navigation

            fn schema(&self) -> ::halogen::schema::Resource {
                #schema
            }

            #form
            #options
            #reads
            #writes
        }
    }
}

/// The sidebar's item.
fn navigation_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        simple_and_cluster,
        navigation,
        ..
    } = parts;
    let Navigation {
        icon: navigation_icon,
        group: navigation_group,
        sort: navigation_sort,
        should_register: should_register_navigation,
        badge: navigation_badge,
    } = navigation;
    quote! {
        #simple_and_cluster

        fn navigation_label(&self) -> &str {
            &self.labels.navigation_label
        }

        fn navigation_icon(&self) -> ::core::option::Option<::halogen::Icon> {
            #navigation_icon
        }

        fn navigation_group(&self) -> ::core::option::Option<::std::string::String> {
            #navigation_group
        }

        fn navigation_sort(&self) -> ::core::option::Option<i32> {
            #navigation_sort
        }

        fn should_register_navigation(&self) -> bool {
            #should_register_navigation
        }

        fn navigation_badge<'a>(
            &'a self,
            user: &'a #user,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::Badge>>> {
            #navigation_badge
        }
    }
}

/// The form, the table's actions and the boot's inspections.
fn form_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        tenancy_methods,
        relationship_types,
        link_types,
        child_types,
        ..
    } = parts;
    let Mode {
        table_actions_for,
        doctor,
        ..
    } = mode;
    quote! {
        fn form_for<'a>(
            &'a self,
            user: &'a #user,
        ) -> ::halogen::macro_support::BoxFuture<'a, (::halogen::schema::Form, ::halogen::form::FieldAccess)> {
            ::std::boxed::Box::pin(::halogen::macro_support::form_for(self, &self.form, user))
        }

        fn create_form_for<'a>(
            &'a self,
            user: &'a #user,
            fill: Map<String, Value>,
        ) -> ::halogen::macro_support::BoxFuture<'a, (::halogen::schema::Form, ::halogen::form::FieldAccess)> {
            ::std::boxed::Box::pin(::halogen::macro_support::fill_form(self, &self.form, user, fill, fill_value))
        }

        fn form_fields(&self) -> ::std::vec::Vec<&::halogen::form::Field> {
            self.form.fields().collect()
        }

        fn form_actions(&self) -> ::std::vec::Vec<&::halogen::macro_support::FormActionEntry> {
            self.form.actions().collect()
        }

        fn table_actions_for<'a>(
            &'a self,
            user: &'a #user,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::TableActions> {
            #table_actions_for
        }

        fn model(&self) -> ::core::any::TypeId {
            ::core::any::TypeId::of::<ResourceModel>()
        }

        fn problems(&self) -> &[::std::string::String] {
            &self.problems
        }

        #tenancy_methods

        fn doctor<'a>(
            &'a self,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Inspection>> {
            #doctor
        }

        fn relationships(&self) -> ::std::vec::Vec<(&'static str, ::core::any::TypeId)> {
            ::std::vec![#(#relationship_types,)* #(#link_types,)* #(#child_types,)*]
        }

        fn entry_relations(&self) -> ::std::vec::Vec<(&'static str, ::core::any::TypeId)> {
            entry_relations()
        }

        fn relationship_options<'a>(
            &'a self,
            user: &'a #user,
            field: &'a str,
            related: &'a dyn ::halogen::Resource<#user>,
            search: ::core::option::Option<&'a str>,
            record: ::core::option::Option<&'a str>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::SelectOption>> {
            ::std::boxed::Box::pin(async move {
                self.form.relationship_options(user, field, related, search, record).await
            })
        }

        fn relationship_options_for<'a>(
            &'a self,
            user: &'a #user,
            field: &'a str,
            related: &'a dyn ::halogen::Resource<#user>,
            values: &'a [Value],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::core::option::Option<::halogen::schema::SelectOption>>> {
            ::std::boxed::Box::pin(async move {
                self.form.relationship_options_for(user, field, related, values).await
            })
        }

        fn dependent_options<'a>(
            &'a self,
            field: &'a str,
            parent: Value,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::std::vec::Vec<::halogen::schema::SelectOption>>> {
            ::std::boxed::Box::pin(self.form.dependent_options(field, parent))
        }
    }
}

/// The resource's records as the options of another resource's relationships.
fn option_methods(parts: &ResourceImpl) -> TokenStream {
    let user = parts.user;
    quote! {
        fn record_options<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::SelectOption>> {
            ::std::boxed::Box::pin(async move {
                let mut builder = offered(user, self.current_scope(), options)?;
                if let ::core::option::Option::Some(term) = options.search() {
                    let conditions = options
                        .search_columns()
                        .iter()
                        .map(|name| text_matches(&qualified(name), term, true, ::halogen::table::SearchMode::Contains))
                        .collect::<::laravel::Result<::std::vec::Vec<_>>>()?;
                    builder = builder.filter(::laravel::db::any(conditions));
                }
                let records: ::std::vec::Vec<ResourceModel> = builder
                    .order_by(column(options.title()).order(::laravel::db::Direction::Asc))
                    .limit(options.limit())
                    .get()
                    .await?;
                record_options(&records, options)
            })
        }

        fn record_options_for<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
            keys: &'a [Value],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::core::option::Option<::halogen::schema::SelectOption>>> {
            ::std::boxed::Box::pin(async move {
                type Key = <ResourceModel as ::laravel::model::Model>::Key;
                let decoded: ::std::vec::Vec<::core::option::Option<Key>> =
                    keys.iter().map(::halogen::macro_support::decode_key::<Key>).collect();
                let wanted: ::std::collections::HashSet<Key> = decoded.iter().flatten().cloned().collect();
                let mut found = ::std::collections::HashMap::new();
                if !wanted.is_empty() {
                    let column = <ResourceModel as ::laravel::model::Model>::META.key;
                    let records: ::std::vec::Vec<ResourceModel> = offered(user, self.current_scope(), options)?
                        .filter(column.is_in(wanted))
                        .get()
                        .await?;
                    let keys = ::laravel::model::ModelList::keys(records.as_slice());
                    found.extend(keys.into_iter().zip(record_options(&records, options)?));
                }
                ::core::result::Result::Ok(
                    decoded.iter().map(|key| key.as_ref().and_then(|key| found.get(key).cloned())).collect(),
                )
            })
        }

        fn can_choose<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
            keys: &'a [::std::string::String],
        ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                finds_every_key(offered(user, self.current_scope(), options)?, keys).await
            })
        }

        fn route_key_of<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::std::string::String>> {
            ::std::boxed::Box::pin(async move {
                type Key = <ResourceModel as ::laravel::model::Model>::Key;
                let ::core::result::Result::Ok(key) = ::halogen::macro_support::parse_key::<Key>(key) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                match find_by_key(user, key, self.current_scope()).await? {
                    ::core::option::Option::Some(record) => {
                        ::core::result::Result::Ok(::core::option::Option::Some(route_key(&to_json(&record)?)?))
                    }
                    ::core::option::Option::None => ::core::result::Result::Ok(::core::option::Option::None),
                }
            })
        }

        fn tree_node<'a>(
            &'a self,
            parent: &'a str,
            key: &'a Value,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<(::std::string::String, Value)>> {
            ::std::boxed::Box::pin(async move {
                type Key = <ResourceModel as ::laravel::model::Model>::Key;
                let ::core::option::Option::Some(key) = ::halogen::macro_support::decode_key::<Key>(key) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                match ResourceModel::query().lock_for_update().find(key).await? {
                    ::core::option::Option::Some(record) => {
                        let json = to_json(&record)?;
                        ::core::result::Result::Ok(::core::option::Option::Some((route_key(&json)?, json[parent].clone())))
                    }
                    ::core::option::Option::None => ::core::result::Result::Ok(::core::option::Option::None),
                }
            })
        }
    }
}

/// The list, the records and the abilities that the reads check.
fn read_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        title_column,
        filter_relationship_options,
        capabilities,
        ..
    } = parts;
    let Mode {
        can_view_any,
        can_create,
        authorize_view_any,
        ..
    } = mode;
    quote! {
        fn can_view_any<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
        ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #can_view_any
            })
        }

        fn can_create<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #can_create
            })
        }

        fn index<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            query: ::halogen::macro_support::TableQuery,
            narrowing: ::halogen::macro_support::Narrowing,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::IndexRecords> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "index");
                #authorize_view_any
                let query = ::halogen::macro_support::validate_filters(&self.table, query).await?;
                trace.query(paginate(self, query, &narrowing, user, scope)).await
            })
        }

        fn index_schema<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::Resource> {
            ::std::boxed::Box::pin(async move {
                let table = self.table.visible_to(user).await?;
                // A guest runs no action.
                let actions = match user {
                    ::core::option::Option::Some(user) => ::halogen::Resource::<#user>::table_actions_for(self, user).await?,
                    ::core::option::Option::None => ::core::default::Default::default(),
                };
                let mut schema = ::halogen::Resource::<#user>::schema(self);
                schema.table = ::halogen::schema::Table {
                    record_actions: actions.record_actions,
                    toolbar_actions: actions.toolbar_actions,
                    importer: self.import.as_ref().map(|import| import.to_schema(&self.form)),
                    exporter: self.export.as_ref().map(|export| export.to_schema(&table)),
                    ..::halogen::macro_support::resource_table(&table, #title_column)
                };
                if let ::core::option::Option::Some(infolist) = &self.infolist {
                    schema.infolist = ::core::option::Option::Some(infolist.to_schema_for(&infolist.access(user).await?));
                }
                #filter_relationship_options
                ::core::result::Result::Ok(schema)
            })
        }

        fn count<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            query: ::halogen::macro_support::TableQuery,
        ) -> ::halogen::macro_support::BoxFuture<'a, u64> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "index");
                #authorize_view_any
                let table = self.table.visible_to(user).await?;
                let query = ::halogen::macro_support::validate_filters(&table, client_query(&table, query)).await?;
                let (matching, _) = filtered(&table, &query, user, scope).await?;
                trace.query(matching.count()).await
            })
        }

        fn matching_keys<'a>(
            &'a self,
            user: &'a #user,
            query: ::halogen::macro_support::TableQuery,
            except: ::std::vec::Vec<::std::string::String>,
            limit: u64,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "index");
                #authorize_view_any
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let table = self.table.visible_to(::core::option::Option::Some(user)).await?;
                let query = ::halogen::macro_support::validate_filters(&table, query).await?;
                let query = client_query(&table, query);
                let (matching, _) = filtered(&table, &query, user, scope).await?;
                let records = without_keys(matching, &except, table.selection_limit())
                    .order_by(column(meta.key.name()).order(::laravel::db::Direction::Asc))
                    .limit(limit)
                    .get();
                let records = trace.query(records).await?;
                route_keys(records)
            })
        }

                #capabilities

        fn find_key<'a>(
            &'a self,
            user: &'a #user,
            name: &'a str,
            value: Value,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<Value>> {
            ::std::boxed::Box::pin(async move {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let ::core::option::Option::Some(value) = meta
                    .columns
                    .iter()
                    .any(|column| column.name == name)
                    .then(|| lookup_literal(name, value))
                    .flatten()
                else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let scope = self.current_scope();
                match first(scoped(user, scope).filter(column(name).eq(value))).await? {
                    ::core::option::Option::Some(record) => {
                        ::core::result::Result::Ok(::core::option::Option::Some(key_value(&record)?))
                    }
                    ::core::option::Option::None => ::core::result::Result::Ok(::core::option::Option::None),
                }
            })
        }

        fn view_record<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            key: &'a str,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::FormRecord> {
            ::std::boxed::Box::pin(async move {
                // A guest's View page shows the infolist, whose entries say what a guest may see.
                if user.is_none() && self.infolist.is_none() {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "view");
                let mut model = trace.query(find(user, key, scope)).await?;
                trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::View)).await?.authorize()?;
                if let ::core::option::Option::Some(infolist) = &self.infolist {
                    load_entry_relations(&mut model, infolist, ::core::option::Option::None, user, related).await?;
                }
                match user {
                    ::core::option::Option::Some(user) => {
                        form_record(self, user, &model, ::halogen::form::Operation::View, true).await
                    }
                    ::core::option::Option::None => guest_record(self, &model).await,
                }
            })
        }

        fn expansion<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::EntryStates>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                // The expansion belongs to the list, so it shows what the list may.
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "index");
                #authorize_view_any
                let table = self.table.visible_to(user).await?;
                let model = trace.query(find(user, key, scope)).await?;
                let Value::Object(attributes) = to_json(&model)? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                table.expansion_states(user, &model, &attributes).await
            })
        }

        fn is_table_read_only<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(self.table.visible_to(::core::option::Option::Some(user)).await?.is_read_only())
            })
        }

        fn lazy_entries<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            key: &'a str,
            section: &'a str,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::EntryStates> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "view");
                let mut model = trace.query(find(user, key, scope)).await?;
                trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::View)).await?.authorize()?;
                let ::core::option::Option::Some(infolist) = &self.infolist else {
                    return ::core::result::Result::Ok(::halogen::schema::EntryStates::default());
                };
                load_entry_relations(&mut model, infolist, ::core::option::Option::Some(section), user, related)
                    .await?;
                let Value::Object(attributes) = to_json(&model)? else {
                    return ::core::result::Result::Ok(::halogen::schema::EntryStates::default());
                };
                let access = infolist.access_to(user, &model).await?;
                infolist.lazy_entry_states(section, &model, &attributes, &access).await
            })
        }

        fn edit_record<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::FormRecord> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "edit");
                let model = trace.query(find(user, key, scope)).await?;
                trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::Update)).await?.authorize()?;
                let can_view = trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::View)).await?.allowed();
                form_record(self, user, &model, ::halogen::form::Operation::Edit, can_view).await
            })
        }
    }
}

/// The writes, the actions' runs and what a record's relation managers reach.
fn write_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        create_action_using,
        page_methods,
        ..
    } = parts;
    let Mode {
        run_bulk_action,
        run_action,
        relation_managers,
        owner,
        scope,
        access,
        ..
    } = mode;
    let widget_methods = page_methods;
    quote! {
        fn store<'a>(
            &'a self,
            user: &'a #user,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SavedRecord> {
            self.store_input(user, input, related, database_transactions, ::core::option::Option::None, #create_action_using)
        }

        fn update<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Update> {
            self.update_input(user, key, input, related, database_transactions, ::core::option::Option::None)
        }

        fn transaction<'a>(
            &'a self,
            write: ::halogen::macro_support::BoxFuture<'a, ()>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
            ::std::boxed::Box::pin(transaction(true, async move || write.await))
        }

        fn run_bulk_action<'a>(
            &'a self,
            user: &'a #user,
            action: &'a str,
            keys: &'a [::std::string::String],
            versions: ::std::collections::BTreeMap<::std::string::String, ::std::string::String>,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::BulkOutcome> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #run_bulk_action
            })
        }

        fn run_action<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
            action: &'a str,
            input: Map<String, Value>,
            version: ::core::option::Option<&'a str>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ActionResult> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #run_action
            })
        }

        fn relation_managers(&self) -> &[::halogen::relation_manager::RelationManager<#user>] {
            #relation_managers
        }

        #widget_methods

        fn owner<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
            page: ::halogen::macro_support::RecordPage,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::relation_manager::Owner> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #owner
            })
        }

        fn scope(
            &self,
            user: ::core::option::Option<&#user>,
            query: ::halogen::relation_manager::ModelQuery,
        ) -> ::halogen::relation_manager::ModelQuery {
            let scope = self.current_scope();
            #scope
        }

        fn access<'a>(
            &'a self,
            user: &'a #user,
            record: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ability: ::halogen::RecordAbility,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #access
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::Args;
    use crate::resource::Context;
    use crate::resource::mode::resource_mode;

    #[test]
    fn the_impl_holds_the_methods_of_its_kind_and_of_every_resource() {
        let none = quote!();
        let user: syn::Path = syn::parse_quote!(User);
        let args = Args::parse(quote!(model = Post, policy = PostPolicy)).unwrap();
        let context = Context {
            resource: &quote::format_ident!("PostResource"),
            model: &args.model,
            user: &user,
            labels: &none,
            database_transactions: &none,
            navigation_icon: &none,
            delete_using: None,
        };
        let mode = resource_mode(&args, &context, &none);
        let navigation = Navigation {
            icon: none.clone(),
            group: none.clone(),
            sort: none.clone(),
            should_register: true,
            badge: none.clone(),
        };
        let parts = ResourceImpl {
            user: &user,
            mode: &mode,
            navigation: &navigation,
            simple_and_cluster: &none,
            tenancy_methods: &none,
            relationship_types: &[],
            link_types: &[],
            child_types: &[],
            title_column: &none,
            filter_relationship_options: &none,
            capabilities: &quote!(
                fn exported_capability() {}
            ),
            create_action_using: &none,
            page_methods: &quote!(
                fn page_method() {}
            ),
        };
        let code = resource_impl(
            &parts,
            &quote!(impl ::halogen::Resource<User> for PostResource),
            &quote!("posts"),
            &none,
            &quote!(
                fn kind_method() {}
            ),
        )
        .to_string();
        for expected in [
            "impl :: halogen :: Resource < User > for PostResource { fn slug (& self) -> & str { \"posts\" } fn kind_method () { }",
            "fn should_register_navigation (& self) -> bool { true }",
            "fn record_options < 'a >",
            "fn exported_capability () { } fn find_key",
            "fn relation_managers",
            "fn page_method () { } fn owner",
        ] {
            assert!(code.contains(expected), "{expected} in {code}");
        }
    }
}
