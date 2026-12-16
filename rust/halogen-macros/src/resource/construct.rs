use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use super::Declaration;
use super::export::Exchange;
use super::has_many::HasManyCode;
use super::infolist::Infolist;
use super::links::Links;
use super::mode::Mode;
use super::relation_filters::RelationFilters;
use super::relations::Relations;
use super::saving::Saving;
use super::tenancy::TenancyCode;
use super::version::Version;

pub(super) struct Constructor<'a> {
    pub(super) declaration: &'a Declaration<'a>,
    pub(super) mode: &'a Mode,
    pub(super) tenancy: &'a TenancyCode,
    pub(super) version: &'a Version,
    pub(super) links: &'a Links,
    pub(super) children: &'a HasManyCode,
    pub(super) relations: &'a Relations,
    pub(super) filters: &'a RelationFilters,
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
        mode,
        tenancy,
        version,
        links,
        children,
        relations,
        filters,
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
    let Mode {
        resource_items,
        boot_checks,
        ..
    } = mode;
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
    let export_action = exchange.export_action(relation_keys);
    let import_action = exchange.import_action();
    let infolist = &infolist.build;
    let hooks = declaration.hooks();
    let write_checks = &saving.write_checks;
    let is_manager = declaration.manager.is_some();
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
                    if !columns.contains(&field.name()) && !field.is_extra_input() {
                        problems.push(::std::format!(
                            "{} can't save the form field `{}`: write its column as `{}::{}` in `form()`",
                            ::core::stringify!(#resource),
                            field.name(),
                            ::core::stringify!(#model_name),
                            field.name(),
                        ));
                    }
                    if field.is_unique() && !field.has_unique_in() && unique_rule(field.name()).is_none() {
                        problems.push(::std::format!(
                            "{} can't check that `{}` is unique: `Rule::unique` can't look up its column's type",
                            ::core::stringify!(#resource),
                            field.name(),
                        ));
                    }
                }
                let ruled: &[&str] = &[#(::laravel::model::Column::name(&ResourceModel::#rule_columns)),*];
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
                if let ::core::result::Result::Err(error) = form.check(&required()) {
                    problems.push(::std::format!("{}: {error}", ::core::stringify!(#resource)));
                }
                let mut table = ::halogen::macro_support::TableSpec::from(
                    <Self as #hooks>::table(::halogen::table::Table::with_relation_keys([#(#relation_keys),*])),
                );
                ::halogen::macro_support::index_full_text(&mut table, model_facts());
                #tenancy_boot
                problems.extend(table.callback_problems::<#user>(::core::stringify!(#resource)));
                problems.extend(::halogen::macro_support::table_problems(
                    ::core::stringify!(#resource),
                    &table,
                    model_facts(),
                    &[#(#relation_filter_names),*],
                    #is_manager,
                ));
                #boot_checks
                let infolist = #infolist;
                let export: ::core::option::Option<::halogen::export::ExportSpec> = #export_action;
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
