use proc_macro2::{Ident, Span, TokenStream};
use quote::quote;
use syn::{ImplItem, ItemImpl, LitStr};

use super::mode::Mode;
use super::navigation::Navigation;

pub(super) struct ResourceImpl<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) mode: &'a Mode,
    pub(super) database_transactions: &'a TokenStream,
    pub(super) navigation: &'a Navigation,
    pub(super) simple_and_cluster: &'a TokenStream,
    pub(super) tenancy_methods: &'a TokenStream,
    pub(super) relationship_types: &'a [TokenStream],
    pub(super) link_types: &'a [TokenStream],
    pub(super) child_types: &'a [TokenStream],
    pub(super) title_column: &'a TokenStream,
    pub(super) relation_filters: &'a [LitStr],
    pub(super) offer_related: &'a TokenStream,
    pub(super) capabilities: &'a TokenStream,
    pub(super) page_methods: &'a TokenStream,
}

struct Capability {
    accessor: &'static str,
    name: &'static str,
    is_optional: bool,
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

const CAPABILITIES: [Capability; 14] = [
    Capability::of(
        "identity",
        "ResourceIdentity",
        &[
            "slug",
            "labels",
            "model",
            "record_route_key_name",
            "record_title_attribute",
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
            "revision",
            "table_answer",
            "schema_answer",
            "table_schema_for",
            "schema_for",
            "offer_related",
            "form_access",
            "create_form_access",
            "form_schema_for",
            "create_option_form_for",
            "create_option_form_problems",
            "form_fields",
            "form_actions",
            "table_actions_for",
            "is_table_read_only",
            "page_header_for",
            "has_count_badges",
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
            "tab_counts",
            "summaries",
            "matching_keys",
            "view_record",
            "edit_record",
            "lazy_entries",
            "expansion",
            "record_version",
            "page_version",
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
    Capability::of("discussions", "ResourceDiscussions", &["discussion", "discussion_of"]).optional(),
    Capability::of(
        "development",
        "ResourceDevelopment",
        &["model_name", "policy", "declaration", "find_user"],
    )
    .optional(),
];

const RESOURCE_METHODS: [&str; 1] = ["nest"];

pub(super) fn resource_impl(
    parts: &ResourceImpl,
    target: &TokenStream,
    slug: &TokenStream,
    breadcrumbs: &TokenStream,
    methods: &TokenStream,
) -> TokenStream {
    let navigation = navigation_methods(parts);
    let schema = schema_methods(parts, breadcrumbs);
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

        #schema
        #form
        #options
        #reads
        #writes
    };
    capability_impls(parts.user, target, items)
}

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
        accessors.push(if capability.is_optional {
            quote! {
                fn #accessor(&self) -> ::core::option::Option<&dyn ::halogen::#name #by_user> {
                    ::core::option::Option::Some(self)
                }
            }
        } else {
            quote! {
                fn #accessor(&self) -> &dyn ::halogen::#name #by_user {
                    self
                }
            }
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

        fn navigation_group(&self) -> ::core::option::Option<::halogen::i18n::Label> {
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

fn schema_methods(parts: &ResourceImpl, breadcrumbs: &TokenStream) -> TokenStream {
    let ResourceImpl {
        user,
        relation_filters,
        offer_related,
        ..
    } = parts;
    quote! {
        fn declared(&self) -> ::halogen::schema::Resource {
            ::halogen::schema::Resource {
                slug: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                breadcrumbs: #breadcrumbs,
                ..resource_schema(self)
            }
        }

        fn revision(&self) -> ::laravel::Result<::std::sync::Arc<str>> {
            self.revisions.current(|| {
                // `resource_schema` leaves out the columns that a policy decides.
                let every_column = self.table.for_access(&::core::default::Default::default());
                (resource_schema(self), resource_table(self, &every_column))
            })
        }

        fn table_answer<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::TableAnswer> {
            ::std::boxed::Box::pin(async move {
                let table = ::halogen::macro_support::table_for(&self.table, user).await?;
                let reorderable = match user {
                    ::core::option::Option::Some(user) if table.is_reorderable() && !table.is_read_only() => {
                        ::halogen::ResourceAuthorization::<#user>::can_reorder(self, user).await?
                    }
                    _ => false,
                };
                ::core::result::Result::Ok(::halogen::macro_support::TableAnswer {
                    access: ::core::clone::Clone::clone(table.seen()),
                    reorderable,
                    ..::core::default::Default::default()
                })
            })
        }

        fn schema_answer<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SchemaAnswer> {
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(::halogen::macro_support::SchemaAnswer {
                    slug: ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self)),
                    breadcrumbs: #breadcrumbs,
                    table: ::halogen::ResourceSchema::<#user>::table_answer(self, user).await?,
                    // A guest runs no action.
                    actions: match user {
                        ::core::option::Option::Some(user) => {
                            ::core::option::Option::Some(::halogen::macro_support::TableActionsAccess {
                                record_actions: self.record_actions.access(user).await?,
                                toolbar_actions: self.toolbar_actions.access(user).await?,
                            })
                        }
                        ::core::option::Option::None => ::core::option::Option::None,
                    },
                    infolist: match &self.infolist {
                        ::core::option::Option::Some(infolist) => infolist.access(user).await?,
                        ::core::option::Option::None => ::core::default::Default::default(),
                    },
                    ..::core::default::Default::default()
                })
            })
        }

        fn table_schema_for(&self, answer: &::halogen::macro_support::TableAnswer) -> ::halogen::schema::Table {
            let seen = self.table.for_access(&answer.access);
            let mut table = resource_table(self, &seen);
            table.reorderable &= answer.reorderable;
            #(seen.fill_relationship_options(&mut table, #relation_filters, ::std::vec::Vec::new());)*
            table
        }

        fn schema_for(&self, answer: &::halogen::macro_support::SchemaAnswer) -> ::halogen::schema::Resource {
            let mut table = ::halogen::ResourceSchema::<#user>::table_schema_for(self, &answer.table);
            if let ::core::option::Option::Some(actions) = &answer.actions {
                table.record_actions = self.record_actions.to_schema_for(&actions.record_actions);
                table.toolbar_actions = self.toolbar_actions.to_schema_for(&actions.toolbar_actions);
            }
            ::halogen::schema::Resource {
                slug: ::core::clone::Clone::clone(&answer.slug),
                breadcrumbs: ::core::clone::Clone::clone(&answer.breadcrumbs),
                infolist: self.infolist.as_ref().map(|infolist| infolist.to_schema_for(&answer.infolist)),
                table,
                ..resource_settings(self)
            }
        }

        #offer_related
    }
}

fn form_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        tenancy_methods,
        title_column,
        relationship_types,
        link_types,
        child_types,
        ..
    } = parts;
    let Mode { doctor, .. } = mode;
    quote! {
        fn form_access<'a>(
            &'a self,
            user: &'a #user,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::sync::Arc<::halogen::form::FieldAccess>> {
            ::std::boxed::Box::pin(::halogen::macro_support::form_access(self, &self.form, user))
        }

        fn create_form_access<'a>(
            &'a self,
            user: &'a #user,
            fill: Map<String, Value>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::form::FieldAccess> {
            ::std::boxed::Box::pin(::halogen::macro_support::fill_access(self, &self.form, user, fill, fill_value))
        }

        fn form_schema_for(&self, access: &::halogen::form::FieldAccess) -> ::halogen::schema::Form {
            self.form.to_schema_for(access)
        }

        fn create_option_form_for<'a>(
            &'a self,
            user: &'a #user,
            form: &'a ::halogen::macro_support::FormSpec,
        ) -> ::halogen::macro_support::BoxFuture<'a, (::halogen::schema::Form, ::halogen::form::FieldAccess)> {
            ::std::boxed::Box::pin(::halogen::macro_support::form_for(self, form, user))
        }

        fn create_option_form_problems(
            &self,
            form: &::halogen::macro_support::FormSpec,
        ) -> ::std::vec::Vec<::std::string::String> {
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
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(::halogen::macro_support::TableActions {
                    record_actions: self.record_actions.schema_for(user).await?,
                    toolbar_actions: self.toolbar_actions.schema_for(user).await?,
                })
            })
        }

        fn model(&self) -> ::core::any::TypeId {
            ::core::any::TypeId::of::<ResourceModel>()
        }

        fn record_route_key_name(&self) -> &'static str {
            <ResourceModel as ::laravel::model::Model>::META.route_key
        }

        fn record_title_attribute(&self) -> ::core::option::Option<&'static str> {
            #title_column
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

fn option_methods(parts: &ResourceImpl) -> TokenStream {
    let user = parts.user;
    quote! {
        fn record_options<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::pagination::Paginator<::halogen::schema::SelectOption>> {
            ::halogen::macro_support::record_options(self.engine(::core::option::Option::Some(user)), options)
        }

        fn record_options_for<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
            keys: &'a [Value],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::core::option::Option<::halogen::schema::SelectOption>>> {
            ::halogen::macro_support::record_options_for(self.engine(::core::option::Option::Some(user)), options, keys)
        }

        fn can_choose<'a>(
            &'a self,
            user: &'a #user,
            options: &'a ::halogen::macro_support::RecordOptions,
            keys: &'a [::std::string::String],
        ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::halogen::macro_support::can_choose(self.engine(::core::option::Option::Some(user)), options, keys)
        }

        fn route_key_of<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::std::string::String>> {
            ::halogen::macro_support::route_key_by_key(self.engine(::core::option::Option::Some(user)), key)
        }

        fn tree_node<'a>(
            &'a self,
            parent: &'a str,
            key: &'a Value,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<(::std::string::String, Value)>> {
            ::halogen::macro_support::tree_node(self.engine(::core::option::Option::None), parent, key)
        }
    }
}

fn read_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        capabilities,
        ..
    } = parts;
    let Mode {
        can_view_any,
        can_create,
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
                let (resource, scope) = (self, self.current_scope());
                let _ = (resource, scope);
                #can_create
            })
        }

        fn index<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            query: ::halogen::macro_support::TableQuery,
            narrowing: ::halogen::macro_support::Narrowing,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::IndexRecords> {
            ::halogen::macro_support::index(self.engine(user), query, narrowing)
        }

        fn tab_counts<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            tabs: ::std::vec::Vec<::std::string::String>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::collections::BTreeMap<::std::string::String, u64>> {
            ::halogen::macro_support::tab_counts(self.engine(user), tabs)
        }

        fn summaries<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            query: ::halogen::macro_support::TableQuery,
            withheld: ::std::vec::Vec<&'static str>,
        ) -> ::halogen::macro_support::BoxFuture<
            'a,
            ::core::option::Option<::halogen::schema::props::ColumnSummaries>,
        > {
            ::halogen::macro_support::summaries(self.engine(user), query, withheld)
        }

        fn matching_keys<'a>(
            &'a self,
            user: &'a #user,
            query: ::halogen::macro_support::TableQuery,
            except: ::std::vec::Vec<::std::string::String>,
            limit: u64,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
            ::halogen::macro_support::matching_keys(self.engine(::core::option::Option::Some(user)), query, except, limit)
        }

                #capabilities

        fn find_key<'a>(
            &'a self,
            user: &'a #user,
            name: &'a str,
            value: Value,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<Value>> {
            ::halogen::macro_support::find_key(self.engine(::core::option::Option::Some(user)), name, value)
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
                let mut decisions = ::halogen::macro_support::Decisions::default();
                let view = allows(scope, user, &model, ::halogen::RecordAbility::View);
                trace.authorize(decisions.reading(user, &model, view)).await?.authorize()?;
                if let ::core::option::Option::Some(infolist) = infolist {
                    load_entry_relations(&mut model, infolist, ::core::option::Option::None, user, related).await?;
                }
                let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
                let record = ::halogen::ErasedRecord::owned(slug, model);
                let read = ::halogen::macro_support::ReadRecord::with_decisions(record, decisions);
                match user {
                    ::core::option::Option::Some(user) => {
                        let record = form_record(self, user, &read, ::halogen::form::Operation::View, true);
                        read.reading(::core::option::Option::Some(user), record).await
                    }
                    ::core::option::Option::None => guest_record(self, &read).await,
                }
            })
        }

        fn expansion<'a>(
            &'a self,
            user: ::core::option::Option<&'a #user>,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::EntryStates>> {
            ::halogen::macro_support::expansion(self.engine(user), key)
        }

        fn is_table_read_only<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                let table = ::halogen::macro_support::table_for(&self.table, ::core::option::Option::Some(user)).await?;
                ::core::result::Result::Ok(table.is_read_only())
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
                let record = ::halogen::ErasedRecord::new(::halogen::ResourceIdentity::<#user>::slug(self), &model);
                let access = infolist.access_to(user, &record).await?;
                infolist.lazy_entry_states(section, &record, &attributes, &access).await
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
                let model = trace.query(find(::core::option::Option::Some(user), key, scope)).await?;
                let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
                let read = ::halogen::macro_support::ReadRecord::new(::halogen::ErasedRecord::owned(slug, model));
                let model = read.record().downcast_ref::<ResourceModel>()?;
                read.reading(::core::option::Option::Some(user), async {
                    trace.authorize(allows(scope, user, model, ::halogen::RecordAbility::Update)).await?.authorize()?;
                    let can_view = trace.authorize(allows(scope, user, model, ::halogen::RecordAbility::View)).await?.allowed();
                    form_record(self, user, &read, ::halogen::form::Operation::Edit, can_view).await
                })
                .await
            })
        }
    }
}

fn write_methods(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        mode,
        database_transactions,
        page_methods,
        ..
    } = parts;
    let Mode {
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
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SavedRecord> {
            let writer = ::std::boxed::Box::new(::halogen::macro_support::Writing::new(user, related));
            ::halogen::macro_support::store(self.engine(::core::option::Option::Some(user)), writer, &self.form, input, ::core::option::Option::None, true)
        }

        fn store_with_form<'a>(
            &'a self,
            user: &'a #user,
            form: &'a ::halogen::macro_support::FormSpec,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::SavedRecord> {
            let writer = ::std::boxed::Box::new(::halogen::macro_support::Writing::new(user, related));
            ::halogen::macro_support::store(self.engine(::core::option::Option::Some(user)), writer, form, input, ::core::option::Option::None, true)
        }

        fn update<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Update> {
            let writer = ::std::boxed::Box::new(::halogen::macro_support::Writing::new(user, related));
            ::halogen::macro_support::update(self.engine(::core::option::Option::Some(user)), writer, key, input, ::core::option::Option::None)
        }

        fn transaction<'a>(
            &'a self,
            write: ::halogen::macro_support::BoxFuture<'a, ()>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
            ::std::boxed::Box::pin(transaction(true, async move || write.await))
        }

        fn changes(
            &self,
            before: &::halogen::ErasedRecord<'_>,
            after: &::halogen::ErasedRecord<'_>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            changes(
                ::core::option::Option::Some(before.downcast_ref::<ResourceModel>()?),
                ::core::option::Option::Some(after.downcast_ref::<ResourceModel>()?),
            )
        }

        fn run_bulk_action<'a>(
            &'a self,
            user: &'a #user,
            action: &'a str,
            keys: &'a [::std::string::String],
            versions: ::std::collections::BTreeMap<::std::string::String, ::std::string::String>,
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::BulkOutcome> {
            ::std::boxed::Box::pin(async move {
                let bulk_action = self.toolbar_actions.find(action)?;
                let relationships = ::halogen::action::Relationships::new(self, related);
                let selected = ::halogen::macro_support::Selected { keys, versions, input };
                let engine = self.engine(::core::option::Option::Some(user));
                ::halogen::macro_support::run_bulk(engine, user, bulk_action, relationships, selected, #database_transactions).await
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
            page: ::halogen::ResourcePage<'a, str>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #owner
            })
        }

        fn record<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #record
            })
        }

        fn locked_record<'a>(
            &'a self,
            user: &'a #user,
            key: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #locked_record
            })
        }

        fn scope(
            &self,
            user: ::core::option::Option<&#user>,
            query: ::halogen::ModelQuery,
        ) -> ::halogen::ModelQuery {
            let scope = self.current_scope();
            #scope
        }

        fn access<'a>(
            &'a self,
            user: &'a #user,
            record: &'a ::halogen::ErasedRecord<'a>,
            ability: ::halogen::RecordAbility,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                #access
            })
        }
    }
}
