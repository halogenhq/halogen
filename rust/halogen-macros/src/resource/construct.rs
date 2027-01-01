use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

use super::Declaration;
use super::export::Exchange;
use super::has_many::HasManyCode;
use super::infolist::Infolist;
use super::lenses::Lenses;
use super::links::Links;
use super::navigation::{Navigation, autosave, cluster, max_content_width};
use super::relation_filters::RelationFilters;
use super::relations::Relations;
use super::saving::Saving;
use super::tenancy::TenancyCode;
use super::version::Version;

/// What the constructor builds apart for a resource and a relation manager.
pub(crate) struct Construction {
    /// The resource type's own items, such as its URLs.
    pub items: TokenStream,
    /// The fields of `ResourceParts` that the kind fills: its action lists, managers, widgets and exposures.
    pub parts: TokenStream,
    /// The policy that the parts hold.
    pub policy: TokenStream,
    /// What the constructor gives from its `parts`.
    pub construct: TokenStream,
    pub boot_checks: TokenStream,
}

pub(super) struct Constructor<'a> {
    pub(super) declaration: &'a Declaration<'a>,
    pub(super) construction: &'a Construction,
    pub(super) tenancy: &'a TenancyCode,
    pub(super) version: &'a Version,
    pub(super) links: &'a Links,
    pub(super) children: &'a HasManyCode,
    pub(super) relations: &'a Relations,
    pub(super) filters: &'a RelationFilters,
    pub(super) lenses: &'a Lenses<'a>,
    pub(super) exchange: &'a Exchange,
    pub(super) infolist: &'a Infolist,
    pub(super) saving: &'a Saving,
    pub(super) columns: &'a [Ident],
    pub(super) relationship_keys: &'a [&'a Ident],
    pub(super) rule_columns: &'a [Ident],
    pub(super) labels: &'a TokenStream,
    pub(super) action_lists: &'a TokenStream,
    pub(super) construct: &'a TokenStream,
}

pub(super) fn constructor(parts: Constructor) -> TokenStream {
    let Constructor {
        declaration,
        construction,
        tenancy,
        version,
        links,
        children,
        relations,
        filters,
        lenses,
        exchange,
        infolist,
        saving,
        columns,
        relationship_keys,
        rule_columns,
        labels,
        action_lists,
        construct,
    } = parts;
    let Declaration {
        args,
        resource,
        model,
        model_name,
        user,
        ..
    } = *declaration;
    let Construction {
        items: resource_items,
        boot_checks,
        ..
    } = construction;
    let TenancyCode {
        scoped_query,
        boot: tenancy_boot,
        ..
    } = tenancy;
    let check_version_field = &version.check_field;
    let (child_checks, child_names) = (&children.boot_checks, &children.names);
    let link_names = &links.names;
    let relation_keys = &relations.keys;
    let relation_filter_names = &filters.names;
    let lenses = lenses.build(declaration, relation_keys, relation_filter_names);
    let export_action = exchange.export_action(relation_keys);
    let import_action = exchange.import_action();
    let infolist = &infolist.build;
    let hooks = declaration.hooks();
    let write_checks = &saving.write_checks;
    let (is_manager, is_simple) = (declaration.manager.is_some(), args.simple);
    let has_pages = declaration.has_pages();
    let filled_on_create = if args.without_create_page {
        quote!(::std::vec::Vec::new())
    } else {
        quote!(required())
    };
    // A relation manager's table is its own, and a resource's that of its registration.
    let (table, registration) = match declaration.manager {
        Some(_) => (quote!(<Self as #hooks>::table), TokenStream::new()),
        None => {
            let configuration = declaration.configuration_argument();
            (quote!(<Self as #hooks>::configured_table), quote!(, #configuration))
        }
    };
    // A configurable resource builds each registration with its configuration, and `new` the one of
    // the configuration's `Default`.
    let (new, build) = match &args.configuration {
        Some(configuration) => (
            quote! {
                /// The resource registered with its configuration's `Default`, as `Panel::resource`
                /// adds it.
                pub fn new() -> Self {
                    Self::with_configuration(::core::default::Default::default())
                }
            },
            quote!(pub fn with_configuration(configuration: #configuration) -> Self),
        ),
        None => (TokenStream::new(), quote!(pub fn new() -> Self)),
    };
    quote! {
        impl #resource {
            #resource_items
            #scoped_query
            #new

            /// Builds the form and table, and notes what keeps the resource from booting, which
            /// the panel reports: a form field whose column isn't written as `Model::field`,
            /// because the resource couldn't save it, a unique field whose column can't be
            /// looked up, a create that could leave a required column without a value (see
            /// `Form::check`), a cursor-paginated table that can be sorted by a nullable
            /// column, which a cursor can't hold, and the like.
            #build {
                let mut problems: ::std::vec::Vec<::std::string::String> = ::std::vec::Vec::new();
                let form = ::halogen::macro_support::FormSpec::from(<Self as #hooks>::form(::halogen::form::Form::new()));
                let columns: &[&str] = &[
                    #(::laravel::model::Column::name(&ResourceModel::#columns),)*
                    #(#link_names,)*
                    #(#child_names,)*
                ];
                for field in form.fields() {
                    if ::halogen::macro_support::keeps_related_value(field) {
                        for problem in ::halogen::macro_support::related_value_problems(field) {
                            problems.push(::halogen::macro_support::field_problem(field, ::std::format!(
                                "{}'s field `{}`: {problem}",
                                ::core::stringify!(#resource),
                                field.name(),
                            )));
                        }
                        if columns.contains(&field.name()) {
                            problems.push(::halogen::macro_support::field_problem(field, ::std::format!(
                                "{}'s field `{}` keeps a related value in rows of its own under the name of a \
                                 column or a relation of {}: name the field apart from them",
                                ::core::stringify!(#resource),
                                field.name(),
                                ::core::stringify!(#model_name),
                            )));
                        }
                        continue;
                    }
                    if !columns.contains(&field.name()) && !field.is_extra_input() {
                        problems.push(::halogen::macro_support::field_problem(field, ::std::format!(
                            "{} can't save the form field `{}`: write its column as `{}::{}` in `form()`",
                            ::core::stringify!(#resource),
                            field.name(),
                            ::core::stringify!(#model_name),
                            field.name(),
                        )));
                    }
                    if field.is_unique() && !field.has_unique_in() && unique_rule(field.name()).is_none() {
                        problems.push(::halogen::macro_support::field_problem(field, ::std::format!(
                            "{} can't check that `{}` is unique: `Rule::unique` can't look up its column's type, so check \
                             it with a rule of your own",
                            ::core::stringify!(#resource),
                            field.name(),
                        )));
                    }
                }
                // A resource without pages has no form for its `rules` to follow: they check its input.
                let ruled: &[&str] = &[#(::laravel::model::Column::name(&ResourceModel::#rule_columns)),*];
                let ruled = if #has_pages { ruled } else { &[] };
                for column in ruled {
                    if !form.fields().any(|field| field.name() == *column) {
                        problems.push(::std::format!(
                            "{}'s `rules` checks `{column}`, which the form has no field for, so the rule never \
                             sees a value that the form writes: add the field, or remove the rule",
                            ::core::stringify!(#resource),
                        ));
                    }
                }
                // A relationship select writes the related record's key, so its column is a
                // `#[belongs_to]` relation's foreign key.
                let foreign_keys: &[&str] = &[#(::laravel::model::Column::name(&ResourceModel::#relationship_keys)),*];
                for column in foreign_keys {
                    let is_foreign_key = <ResourceModel as ::laravel::model::Model>::META
                        .columns
                        .iter()
                        .any(|field| field.name == *column && !field.relations.is_empty());
                    if !is_foreign_key {
                        problems.push(::std::format!(
                            "{}'s relationship select of `{column}` writes a related record's key in a column \
                             that no `#[belongs_to]` relation of {} holds its key in: choose the relation's \
                             foreign key, as in `Select::relationship(Post::user_id, User::name)`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model_name),
                        ));
                    }
                }
                #check_version_field
                #child_checks
                passwords();
                problems.extend(::halogen::macro_support::related_problems(
                    ::core::stringify!(#resource),
                    &form,
                    model_facts(),
                    write_facts(),
                    &required(),
                    #is_simple,
                ));
                // A resource without pages fills its required columns from its input, which the model checks.
                if let (true, ::core::result::Result::Err(error)) = (#has_pages, form.check(&#filled_on_create)) {
                    problems.push(::halogen::macro_support::form_problem(::core::stringify!(#resource), &form, &error));
                }
                let mut table = ::halogen::macro_support::TableSpec::from(
                    #table(::halogen::table::Table::with_relation_keys([#(#relation_keys),*])#registration),
                );
                ::halogen::macro_support::read_model(&mut table, model_facts());
                let lenses = #lenses;
                #tenancy_boot
                problems.extend(table.callback_problems::<#user>(::core::stringify!(#resource)));
                problems.extend(::halogen::macro_support::table_problems(
                    ::core::stringify!(#resource),
                    &table,
                    model_facts(),
                    &[#(#relation_filter_names),*],
                    #is_manager,
                ));
                problems.extend(::halogen::macro_support::global_search_problems(
                    ::core::stringify!(#resource),
                    model_facts(),
                ));
                #boot_checks
                let infolist = #infolist;
                let export: ::core::option::Option<::halogen::macro_support::ExportSpec> = #export_action;
                let import: ::core::option::Option<::halogen::import::ImportAction<#model>> = #import_action;
                if let ::core::option::Option::Some(::core::result::Result::Err(error)) = import.as_ref().map(|import| import.importer().check(&form)) {
                    problems.push(::std::format!("{}: {error}", ::core::stringify!(#resource)));
                }
                let labels = #labels;
                #action_lists
                #write_checks
                #construct
            }
        }
    }
}

pub(super) struct FactParts<'a> {
    pub(super) declaration: &'a Declaration<'a>,
    pub(super) title_column: &'a TokenStream,
    pub(super) navigation: &'a Navigation,
    pub(super) tenancy: &'a TenancyCode,
    pub(super) relationships: &'a [TokenStream],
    pub(super) relation_filters: &'a [LitStr],
    pub(super) has_record_headings: bool,
    pub(super) labels: &'a TokenStream,
}

/// The `ResourceFacts` that the constructor builds, from the declaration and its registration's configuration.
pub(super) fn facts(parts: &FactParts) -> TokenStream {
    let FactParts {
        declaration,
        title_column,
        navigation,
        tenancy,
        relationships,
        relation_filters,
        has_record_headings,
        labels,
    } = *parts;
    let Declaration { args, manager, .. } = *declaration;
    let Navigation {
        icon,
        group,
        sort,
        parent,
        active_icon,
        should_register,
        has_badge,
        ..
    } = navigation;
    let is_resource = manager.is_none();
    let max_content_width = max_content_width(args.max_content_width.as_ref());
    let form_actions_are_sticky = !args.without_sticky_form_actions;
    let without_record_navigation = args.without_record_navigation;
    let autosave = autosave(args.autosave.as_ref());
    let cluster = cluster(args);
    let is_simple = args.simple;
    let has_pages = declaration.has_pages();
    let has_page = !is_simple && has_pages;
    // A resource without pages creates from its input alone.
    let creates_without_pages = args.input.is_some();
    let should_register = *should_register && has_pages;
    let record_pages = if has_pages {
        let (view, edit) = (!args.without_view_page, !args.without_edit_page);
        quote!(::halogen::macro_support::RecordPages {
            view: #view,
            edit: #edit,
            update: true,
            delete: true,
        })
    } else {
        quote!(::halogen::macro_support::RecordPages {
            view: false,
            edit: false,
            update: false,
            delete: true,
        })
    };
    let has_page = has_page && !args.without_create_page;
    let (creates, has_create_page, default_registration_slug) = match &args.configuration {
        Some(_) if args.without_create_page => (
            quote!(false),
            quote!(false),
            quote!(::core::option::Option::Some(#labels.slug)),
        ),
        Some(_) => (
            quote!(::halogen::ResourceConfiguration::has_create_page(&configuration)),
            if is_simple {
                quote!(false)
            } else {
                quote!(::halogen::ResourceConfiguration::has_create_page(&configuration))
            },
            quote!(::core::option::Option::Some(#labels.slug)),
        ),
        None if has_pages => {
            let creates = !args.without_create_page;
            (
                quote!(#creates),
                quote!(#has_page),
                quote!(::core::option::Option::None),
            )
        }
        None => (
            quote!(#creates_without_pages),
            quote!(false),
            quote!(::core::option::Option::None),
        ),
    };
    let requires_tenant_subscription = &tenancy.requires_subscription;
    let parent_model = match &args.parent {
        Some(_) => quote!(::core::option::Option::Some(::core::any::TypeId::of::<ParentModel>())),
        None => quote!(::core::option::Option::None),
    };
    let has_global_search = args.global_search.is_some();
    let has_activity_log = is_resource && !args.without_activity_log;
    let has_discussions = is_resource && args.discussions;
    let is_restorable = is_resource && args.restorable;
    quote! {
        ::halogen::macro_support::ResourceFacts {
            title_attribute: #title_column,
            max_content_width: #max_content_width,
            form_actions_are_sticky: #form_actions_are_sticky,
            without_record_navigation: #without_record_navigation,
            autosave: #autosave,
            required: required(),
            relationships: ::std::vec![#(#relationships),*],
            entry_relations: entry_relations(),
            relation_filters: ::std::vec![#(#relation_filters),*],
            navigation: ::halogen::macro_support::NavigationFacts {
                icon: #icon,
                group: #group,
                sort: #sort,
                parent_item: #parent,
                active_icon: #active_icon,
                should_register: #should_register,
                badge: #has_badge,
            },
            cluster: #cluster,
            is_simple: #is_simple,
            creates: #creates,
            has_create_page: #has_create_page,
            default_registration_slug: #default_registration_slug,
            tenant_ownership: tenant_ownership(),
            tenant_condition: tenant_reach(),
            requires_tenant_subscription: #requires_tenant_subscription,
            has_record_headings: #has_record_headings,
            parent_model: #parent_model,
            has_global_search: #has_global_search,
            has_activity_log: #has_activity_log,
            has_discussions: #has_discussions,
            is_restorable: #is_restorable,
            has_development: #is_resource,
            decode: fill_value,
            record_pages: #record_pages,
            has_pages: #has_pages,
        }
    }
}
