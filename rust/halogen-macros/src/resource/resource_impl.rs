//! The capabilities of a resource or a relation manager, which a nested resource emits again for the
//! resource bound to its parent record: its identity and sidebar item, its form, the options it
//! offers to other resources' relationships, its reads and its writes, each method in the impl of the
//! trait of the capability that holds it, and the `impl Resource` that hands the panel one erased
//! object per capability that the resource has.

use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::{ImplItem, ItemImpl};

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
    pub(super) create_action_write: &'a TokenStream,
    /// The methods of the parts of the resource's pages (see `page_methods`).
    pub(super) page_methods: &'a TokenStream,
}

/// A capability of a resource: the accessor of `halogen::Resource` that hands it out, the trait of
/// `halogen` that it implements, and that trait's methods.
struct Capability {
    accessor: &'static str,
    name: &'static str,
    /// Whether the resource may lack it, so that its accessor answers an `Option`.
    is_optional: bool,
    /// Whether the trait takes the panel's user.
    is_by_user: bool,
    methods: &'static [&'static str],
}

impl Capability {
    const fn of(accessor: &'static str, name: &'static str, methods: &'static [&'static str]) -> Self {
        Self {
            accessor,
            name,
            is_optional: false,
            is_by_user: true,
            methods,
        }
    }

    const fn optional(self) -> Self {
        Self {
            is_optional: true,
            ..self
        }
    }
}

/// A resource's capabilities, in the order of `halogen::Resource`'s accessors.
const CAPABILITIES: [Capability; 13] = [
    Capability::of(
        "identity",
        "ResourceIdentity",
        &[
            "slug",
            "labels",
            "model",
            "problems",
            "doctor",
            "relationships",
            "entry_relations",
            "route_key_of",
            "record_title",
            "record_key",
            "transaction",
            "parent_model",
            "cluster",
            "is_simple",
            "default_registration_slug",
        ],
    ),
    Capability::of(
        "navigation",
        "ResourceNavigation",
        &[
            "navigation_label",
            "navigation_icon",
            "navigation_group",
            "navigation_sort",
            "should_register_navigation",
            "navigation_badge",
            "navigation_parent_item",
            "navigation_active_icon",
            "sub_navigation",
            "page_heading",
            "has_record_headings",
        ],
    ),
    Capability::of(
        "schema",
        "ResourceSchema",
        &[
            "declared",
            "index_schema",
            "form_for",
            "create_form_for",
            "create_option_form_for",
            "create_option_form_problems",
            "form_fields",
            "form_actions",
            "table_actions_for",
            "is_table_read_only",
            "page_header_for",
            "page_headers",
            "offers_impersonation",
            "relation_managers",
            "header_widgets",
            "footer_widgets",
            "live_events",
            "mcp_access",
            "api_access",
            "exposed_schema",
        ],
    ),
    Capability::of(
        "reads",
        "ResourceReads",
        &[
            "index",
            "count",
            "matching_keys",
            "view_record",
            "edit_record",
            "lazy_entries",
            "expansion",
            "record_version",
            "record_attributes",
            "find_key",
            "existing_keys",
            "relationship_options",
            "relationship_options_for",
            "relationship_filter_options",
            "relationship_column_options",
            "dependent_options",
            "record_options",
            "record_options_for",
            "can_choose",
            "tree_node",
        ],
    ),
    Capability::of(
        "authorization",
        "ResourceAuthorization",
        &[
            "can_view_any",
            "can_create",
            "has_create_page",
            "can",
            "policy_allows",
            "can_share_views",
            "can_reorder",
            "owner",
            "locked_owner",
            "record",
            "locked_record",
            "scope",
            "access",
            "revoke_ai_access",
            "abilities",
        ],
    ),
    Capability::of(
        "actions",
        "ResourceActions",
        &[
            "run_action",
            "run_record_less_action",
            "action_modal",
            "action_upload",
            "run_bulk_action",
            "undo_offer",
            "queue_run",
        ],
    ),
    Capability::of(
        "writes",
        "ResourceWrites",
        &[
            "store",
            "store_with_form",
            "update",
            "delete_model",
            "has_soft_deletes",
            "untrashed",
            "changes",
            "restorable",
            "restore",
            "reorder",
        ],
    )
    .optional(),
    Capability::of(
        "exports",
        "ResourceExports",
        &[
            "export",
            "queue_export",
            "queue_export_batch",
            "export_chunk",
            "export_file_disk",
            "export_content_type",
            "has_queued_export",
        ],
    )
    .optional(),
    Capability::of(
        "imports",
        "ResourceImports",
        &[
            "importer",
            "import_row",
            "imported_lines",
            "prune_imported_rows",
            "queue_import",
            "has_imported_rows_table",
            "imported_rows_connection",
        ],
    )
    .optional(),
    Capability::of(
        "global_search",
        "ResourceGlobalSearch",
        &["global_search_sort", "search", "search_nested", "search_records"],
    )
    .optional(),
    Capability {
        is_by_user: false,
        ..Capability::of(
            "tenancy",
            "ResourceTenancy",
            &["tenant_ownership", "requires_tenant_subscription"],
        )
        .optional()
    },
    Capability::of(
        "activity_log",
        "ResourceActivityLog",
        &["activity_subject", "activity_reach"],
    )
    .optional(),
    Capability::of("discussions", "ResourceDiscussions", &["discussion"]).optional(),
];

/// The methods of `halogen::Resource` itself, beside its accessors.
const RESOURCE_METHODS: [&str; 1] = ["nest"];

/// The capabilities of `target`, a resource's type, with the methods that its kind alone has,
/// `methods`, the slug of `slug` and the schema of `schema`: one impl of each capability's trait
/// that holds its methods, and the `impl Resource` that hands out each of them.
pub(super) fn resource_impl(
    parts: &ResourceImpl,
    target: &TokenStream,
    slug: &TokenStream,
    schema: &TokenStream,
    methods: &TokenStream,
) -> TokenStream {
    let navigation = navigation_methods(parts);
    let form = form_methods(parts);
    let options = option_methods(parts);
    let reads = read_methods(parts);
    let writes = write_methods(parts);
    let items = quote! {
        fn slug(&self) -> &str {
            #slug
        }

        fn labels(&self) -> &::halogen::macro_support::Labels {
            &self.labels
        }

        #methods

        #navigation

        fn declared(&self) -> ::halogen::schema::Resource {
            #schema
        }

        #form
        #options
        #reads
        #writes
    };
    capability_impls(parts.user, target, items)
}

/// `items`, the methods of a resource's capabilities, each in the impl for `target` of the trait of
/// the capability that holds it, and the `impl Resource` that hands out every capability that the
/// resource has: an optional one when it has a method.
fn capability_impls(user: &syn::Path, target: &TokenStream, items: TokenStream) -> TokenStream {
    let block: ItemImpl = syn::parse2(quote!(impl Capabilities { #items })).expect("a resource's methods parse");
    let mut held: Vec<Vec<ImplItem>> = CAPABILITIES.iter().map(|_| Vec::new()).collect();
    let mut own = Vec::new();
    for item in block.items {
        let ImplItem::Fn(function) = &item else {
            panic!("a resource's capabilities hold methods alone");
        };
        let name = function.sig.ident.to_string();
        if RESOURCE_METHODS.contains(&name.as_str()) {
            own.push(item);
            continue;
        }
        let index = CAPABILITIES
            .iter()
            .position(|capability| capability.methods.contains(&name.as_str()))
            .unwrap_or_else(|| panic!("`{name}` is no method of a resource's capabilities"));
        held[index].push(item);
    }
    let mut impls = TokenStream::new();
    let mut accessors = Vec::new();
    for (capability, items) in CAPABILITIES.iter().zip(held) {
        if items.is_empty() && capability.is_optional {
            continue;
        }
        let name = Ident::new(capability.name, Span::call_site());
        let accessor = Ident::new(capability.accessor, Span::call_site());
        let by_user = capability.is_by_user.then(|| quote!(<#user>));
        impls.extend(quote! {
            impl ::halogen::#name #by_user for #target {
                #(#items)*
            }
        });
        accessors.push(match capability.is_optional {
            true => quote! {
                fn #accessor(&self) -> ::core::option::Option<&dyn ::halogen::#name #by_user> {
                    ::core::option::Option::Some(self)
                }
            },
            false => quote! {
                fn #accessor(&self) -> &dyn ::halogen::#name #by_user {
                    self
                }
            },
        });
    }
    quote! {
        impl ::halogen::Resource<#user> for #target {
            #(#accessors)*
            #(#own)*
        }

        #impls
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
        parent: navigation_parent_item,
        active_icon: navigation_active_icon,
        should_register: should_register_navigation,
        badge: navigation_badge,
    } = navigation;
    quote! {
        #simple_and_cluster

        fn navigation_label(&self) -> ::std::string::String {
            self.labels.navigation_label.text()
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

        fn navigation_parent_item(&self) -> ::core::option::Option<::halogen::NavigationParent> {
            #navigation_parent_item
        }

        fn navigation_active_icon(&self) -> ::core::option::Option<::halogen::Icon> {
            #navigation_active_icon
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

        fn create_option_form_for<'a>(
            &'a self,
            user: &'a #user,
            form: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
        ) -> ::halogen::macro_support::BoxFuture<'a, (::halogen::schema::Form, ::halogen::form::FieldAccess)> {
            ::std::boxed::Box::pin(async move {
                let form = ::halogen::macro_support::form_of::<ResourceModel>(form)?;
                ::halogen::macro_support::form_for(self, form, user).await
            })
        }

        fn create_option_form_problems(
            &self,
            form: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
        ) -> ::std::vec::Vec<::std::string::String> {
            let ::core::result::Result::Ok(form) = ::halogen::macro_support::form_of::<ResourceModel>(form) else {
                return ::std::vec![::std::string::String::from("it is a form of another model")];
            };
            let mut problems: ::std::vec::Vec<::std::string::String> = form
                .fields()
                .filter(|field| !self.form.fields().any(|own| own.name() == field.name()))
                .map(|field| ::std::format!("the resource's own form has no field `{}`, which it could save", field.name()))
                .collect();
            if let ::core::result::Result::Err(error) = form.check(&required()) {
                problems.push(error.to_string());
            }
            problems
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

        fn relationship_filter_options(&self, relation: &str) -> ::core::option::Option<::halogen::macro_support::RecordOptions> {
            self.table.relationship_options(relation, ::halogen::form::OPTIONS_LIMIT)
        }

        fn relationship_column_options(&self, column: &str) -> ::core::option::Option<::halogen::macro_support::RecordOptions> {
            self.table.relationship_column_options(column)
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
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::pagination::Paginator<::halogen::schema::SelectOption>> {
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
                // The key after the title keeps the pages apart when two records share a title.
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                let ordered = builder
                    .order_by(column(options.title()).order(::laravel::db::Direction::Asc))
                    .order_by(column(key).order(::laravel::db::Direction::Asc));
                let page = offered_page(&ordered, options).await?;
                let offered = record_options(page.items(), options)?;
                ::core::result::Result::Ok(::laravel::pagination::Paginator::new(
                    offered,
                    page.total(),
                    page.per_page(),
                    page.current_page(),
                ))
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "index");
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
                let table = self.table.for_user(user).await?;
                // A guest runs no action.
                let actions = match user {
                    ::core::option::Option::Some(user) => ::halogen::ResourceSchema::<#user>::table_actions_for(self, user).await?,
                    ::core::option::Option::None => ::core::default::Default::default(),
                };
                let mut schema = ::halogen::ResourceSchema::<#user>::declared(self);
                schema.table = ::halogen::schema::Table {
                    record_actions: actions.record_actions,
                    toolbar_actions: actions.toolbar_actions,
                    importer: self.import.as_ref().map(|import| import.to_schema(&self.form)),
                    exporter: self.export.as_ref().map(|export| export.to_schema(&table)),
                    ..::halogen::macro_support::resource_table(&table, #title_column)
                };
                if schema.table.reorderable {
                    schema.table.reorderable = match user {
                        ::core::option::Option::Some(user) => ::halogen::ResourceAuthorization::<#user>::can_reorder(self, user).await?,
                        ::core::option::Option::None => false,
                    };
                }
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "index");
                #authorize_view_any
                let table = self.table.for_user(user).await?;
                let query = ::halogen::macro_support::validate_filters(&table, client_query(&table, query)).await?;
                let (matching, _) = filtered(&table, &query, user, scope).await?;
                // A table with a count limit counts one record past it, which tells that more match.
                match table.counts_up_to() {
                    ::core::option::Option::Some(limit) => {
                        let first = matching.limit(limit + 1);
                        trace.query(connection()?.table(::laravel::db::sub(first, "counted")).count()).await
                    }
                    ::core::option::Option::None => trace.query(matching.count()).await,
                }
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "index");
                #authorize_view_any
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let table = self.table.for_user(::core::option::Option::Some(user)).await?;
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "view");
                let infolist = self.infolist.as_ref();
                let mut model = trace.query(find_viewed(user, key, scope, infolist, ::core::option::Option::None, related)).await?;
                trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::View)).await?.authorize()?;
                if let ::core::option::Option::Some(infolist) = infolist {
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "index");
                #authorize_view_any
                let table = self.table.for_user(user).await?;
                let model = trace.query(find(user, key, scope)).await?;
                let Value::Object(attributes) = to_json(&model)? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                table.expansion_states(user, &model, &attributes).await
            })
        }

        fn is_table_read_only<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(self.table.for_user(::core::option::Option::Some(user)).await?.is_read_only())
            })
        }

        fn live_events(&self) -> &[::halogen::broadcast::LiveEvent] {
            self.table.live_events()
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "view");
                let section_key = ::core::option::Option::Some(section);
                let mut model = trace
                    .query(find_viewed(user, key, scope, self.infolist.as_ref(), section_key, related))
                    .await?;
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
                let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "edit");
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
        create_action_write,
        page_methods,
        ..
    } = parts;
    let Mode {
        run_bulk_action,
        run_action,
        relation_managers,
        owner,
        record,
        locked_record,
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
            self.store_input(&self.form, user, input, related, database_transactions, ::core::option::Option::None, #create_action_write)
        }

        fn store_with_form<'a>(
            &'a self,
            user: &'a #user,
            form: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SavedRecord> {
            match ::halogen::macro_support::form_of::<ResourceModel>(form) {
                ::core::result::Result::Ok(form) => self.store_input(form, user, input, related, database_transactions, ::core::option::Option::None, #create_action_write),
                ::core::result::Result::Err(error) => ::std::boxed::Box::pin(async move { ::core::result::Result::Err(error) }),
            }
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

        fn changes(
            &self,
            before: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            after: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let (::core::option::Option::Some(before), ::core::option::Option::Some(after)) =
                (before.downcast_ref::<ResourceModel>(), after.downcast_ref::<ResourceModel>())
            else {
                return ::core::result::Result::Err(::laravel::abort(500));
            };
            changes(::core::option::Option::Some(before), ::core::option::Option::Some(after))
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

        fn record<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::relation_manager::Owner> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #record
            })
        }

        fn locked_record<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::relation_manager::Owner> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #locked_record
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

    /// The `impl Resource` of a posts resource with no other declaration.
    fn post_resource_impl() -> String {
        let none = quote!();
        let value = quote!(::core::default::Default::default());
        let user: syn::Path = syn::parse_quote!(User);
        let args = Args::parse(quote!(model = Post, policy = PostPolicy)).unwrap();
        let context = Context {
            resource: &quote::format_ident!("PostResource"),
            model: &args.model,
            user: &user,
            labels: &value,
            database_transactions: &value,
            navigation_icon: &value,
            replaced_delete: None,
        };
        let mode = resource_mode(&args, &context, &none);
        let navigation = Navigation {
            icon: value.clone(),
            group: value.clone(),
            sort: value.clone(),
            parent: value.clone(),
            active_icon: value.clone(),
            should_register: true,
            badge: value.clone(),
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
            title_column: &value,
            filter_relationship_options: &none,
            capabilities: &quote!(
                fn export_file_disk(&self) -> Option<&str> {
                    None
                }
            ),
            create_action_write: &value,
            page_methods: &none,
        };
        resource_impl(
            &parts,
            &quote!(PostResource),
            &quote!("posts"),
            &value,
            &quote!(
                fn is_simple(&self) -> bool {
                    true
                }
            ),
        )
        .to_string()
    }

    #[test]
    fn each_method_lands_in_the_impl_of_its_capability() {
        let code = post_resource_impl();
        for expected in [
            "fn identity (& self) -> & dyn :: halogen :: ResourceIdentity < User > { self }",
            "fn exports (& self) -> :: core :: option :: Option < & dyn :: halogen :: ResourceExports < User > > { :: core :: option :: Option :: Some (self) }",
            "impl :: halogen :: ResourceIdentity < User > for PostResource { fn slug (& self) -> & str { \"posts\" } fn labels",
            "fn is_simple (& self) -> bool { true }",
            "impl :: halogen :: ResourceNavigation < User > for PostResource",
            "fn should_register_navigation (& self) -> bool { true }",
            "impl :: halogen :: ResourceExports < User > for PostResource { fn export_file_disk",
        ] {
            assert!(code.contains(expected), "{expected} in {code}");
        }
        assert!(!code.contains("ResourceImports"), "{code}");
    }

    #[test]
    fn a_tab_count_reads_one_record_past_the_count_limit_and_no_further() {
        let code = post_resource_impl();
        for expected in [
            "match table . counts_up_to () { :: core :: option :: Option :: Some (limit) => { let first = matching . limit (limit + 1) ;",
            "trace . query (connection () ? . table (:: laravel :: db :: sub (first , \"counted\")) . count ()) . await",
            ":: core :: option :: Option :: None => trace . query (matching . count ()) . await",
        ] {
            assert!(code.contains(expected), "{expected} in {code}");
        }
    }
}
