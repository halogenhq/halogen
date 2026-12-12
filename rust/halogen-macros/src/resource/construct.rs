//! The resource's constructor, which builds its form, table and actions and checks its
//! configuration at boot.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

use super::Declaration;
use super::export::Exchange;
use super::has_many::HasManyCode;
use super::infolist::Infolist;
use super::links::Links;
use super::methods::{FilterMethod, Marks};
use super::mode::Mode;
use super::relation_filters::RelationFilters;
use super::relations::Relations;
use super::saving::Saving;
use super::tenancy::TenancyCode;
use super::version::Version;

/// What the constructor of a resource reads: its parts, its checks and the names that its table
/// and form declare.
pub(super) struct Constructor<'a> {
    pub(super) declaration: &'a Declaration<'a>,
    pub(super) marks: &'a Marks,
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
    /// The form's columns.
    pub(super) columns: &'a [Ident],
    /// The columns of the form's relationship selects.
    pub(super) relationship_keys: &'a [&'a Ident],
    /// The columns that the resource's `rules` check.
    pub(super) rule_columns: &'a [Ident],
    pub(super) labels: &'a TokenStream,
    /// Builds the action lists (see `action_lists`).
    pub(super) action_lists: &'a TokenStream,
    /// The struct's construction from the parts that `new` built.
    pub(super) construct: &'a TokenStream,
}

/// The resource's constructor, with the checks of its configuration at boot.
pub(super) fn constructor(parts: Constructor) -> TokenStream {
    let Constructor {
        declaration,
        marks,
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
    let Relations {
        keys: relation_keys,
        boot_checks: relation_checks,
        counts,
        ..
    } = relations;
    let relation_filter_names = &filters.names;
    let export_action = exchange.export_action(relation_keys);
    let import_action = exchange.import_action();
    let infolist = &infolist.build;
    let write_checks = &saving.write_checks;
    let soft_deletes = args.soft_deletes.is_some();
    let is_manager = declaration.manager.is_some();
    fn names(methods: &[FilterMethod]) -> Vec<&LitStr> {
        methods.iter().map(|method| &method.name).collect()
    }
    let (filter_names, search_names, sort_names, tab_names, ternary_names) = (
        names(&marks.filter),
        names(&marks.search),
        names(&marks.sort),
        names(&marks.tab),
        names(&marks.ternary),
    );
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
                let form = Self::form(::halogen::form::Form::new());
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
                let mut table = Self::table(::halogen::table::Table::with_relation_keys([#(#relation_keys),*]));
                ::halogen::macro_support::index_full_text(&mut table, is_text_column);
                #relation_checks
                #tenancy_boot
                if !#soft_deletes && table.has_trashed_filter() {
                    problems.push(::std::format!(
                        "{}'s `TrashedFilter` lists the trash, and the resource deletes its records for good: \
                         soft-delete them with `soft_deletes = {}::deleted_at`",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#model_name),
                    ));
                }
                let relation_filters: &[&str] = &[#(#relation_filter_names),*];
                for filter in table.to_schema().filters {
                    let relation = filter.props.get("relationship").and_then(|relationship| relationship.get("name"));
                    if let ::core::option::Option::Some(Value::String(relation)) = relation
                        && !relation_filters.contains(&relation.as_str())
                    {
                        problems.push(::std::format!(
                            "{} can't filter through `{relation}`: write its relation as `{}::{relation}` in `table()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model_name),
                        ));
                    }
                }
                let marked: [(&str, &str, &[&str], ::std::vec::Vec<&str>); 4] = [
                    ("search", "Table::search_by", &[#(#search_names),*], table.search_method().into_iter().collect()),
                    ("sort", "Sort::named", &[#(#sort_names),*], table.sort_methods()),
                    ("tab", "Tab::query", &[#(#tab_names),*], table.tab_methods()),
                    ("ternary", "TernaryFilter::query", &[#(#ternary_names),*], table.ternary_methods()),
                ];
                for (attribute, call, methods, called) in marked {
                    for name in called.iter().copied().filter(|name| !methods.contains(name)) {
                        problems.push(::std::format!(
                            "{} can't apply `{call}({name:?})`: add a `#[{attribute}({name:?})]` method",
                            ::core::stringify!(#resource),
                        ));
                    }
                    for name in methods.iter().copied().filter(|name| !called.contains(name)) {
                        problems.push(::std::format!(
                            "{}'s `#[{attribute}({name:?})]` method applies nothing: add `{call}({name:?})` to `table()`",
                            ::core::stringify!(#resource),
                        ));
                    }
                }
                let filters: &[&str] = &[#(#filter_names),*];
                let query_filters = table.query_filters();
                for name in query_filters.iter().copied().filter(|name| !filters.contains(name)) {
                    problems.push(::std::format!(
                        "{} can't apply `QueryFilter::new({name:?})`: add a `#[filter({name:?})]` method",
                        ::core::stringify!(#resource),
                    ));
                }
                for name in filters.iter().copied().filter(|name| !query_filters.contains(name)) {
                    problems.push(::std::format!(
                        "{}'s `#[filter({name:?})]` method applies no filter: add `QueryFilter::new({name:?})` to `table()`",
                        ::core::stringify!(#resource),
                    ));
                }
                if ::halogen::macro_support::search_mode(&table) == ::halogen::table::SearchMode::Engine && !SEARCHES_ENGINE {
                    problems.push(::std::format!(
                        "{} searches its search engine only when `table()` names `SearchMode::Engine` itself",
                        ::core::stringify!(#resource),
                    ));
                }
                for name in table.searchable_columns().into_iter().filter(|name| !can_search(name)) {
                    problems.push(::std::format!(
                        "{} can't search `{name}`: write its column as `{}::{name}` in `table()`",
                        ::core::stringify!(#resource),
                        ::core::stringify!(#model_name),
                    ));
                }
                if table.pagination_mode().is_cursor() {
                    let paging = match table.pagination_mode() {
                        ::halogen::table::PaginationMode::Infinite => "infinite_scroll()",
                        _ => "cursor_paginate()",
                    };
                    for (column, labelled) in table.group_columns() {
                        if labelled {
                            problems.push(::std::format!(
                                "{} can't order its `{column}` groups by their labels: a cursor-paginated table \
                                 orders by columns alone. Remove the group's `labels(..)` or `{paging}`",
                                ::core::stringify!(#resource),
                            ));
                        } else if is_nullable(column) {
                            problems.push(::std::format!(
                                "{} can't group by `{column}`: a cursor-paginated table can't order by a \
                                 column that holds NULL. Remove the group or `{paging}`",
                                ::core::stringify!(#resource),
                            ));
                        }
                    }
                    for method in table.sort_methods() {
                        problems.push(::std::format!(
                            "{} can't sort by `{method}`: a cursor-paginated table can't sort through a method. \
                             Remove `Sort::named({method:?}, ..)` or `{paging}`",
                            ::core::stringify!(#resource),
                        ));
                    }
                    let counts: &[&str] = &[#(#counts),*];
                    for sortable in table.sortable_columns() {
                        for column in table.sort_columns(sortable).unwrap_or_default() {
                            if is_nullable(column) && column == sortable {
                                problems.push(::std::format!(
                                    "{} can't sort by `{column}`: a cursor-paginated table can't sort by a column \
                                     that holds NULL. Remove `sortable()` or `{paging}`",
                                    ::core::stringify!(#resource),
                                ));
                            } else if is_nullable(column) {
                                problems.push(::std::format!(
                                    "{} can't sort `{sortable}` by `{column}`: a cursor-paginated table can't sort \
                                     by a column that holds NULL. Sort it by columns that hold none, or remove \
                                     `{paging}`",
                                    ::core::stringify!(#resource),
                                ));
                            }
                            if counts.contains(&column) {
                                problems.push(::std::format!(
                                    "{} can't sort by `{column}`: a cursor-paginated table can't sort by a count. \
                                     Remove `sortable()` or `{paging}`",
                                    ::core::stringify!(#resource),
                                ));
                            }
                        }
                    }
                }
                problems.extend(table.list_problems(::core::stringify!(#resource)));
                if #is_manager && table.is_lazy_loaded() {
                    problems.push(::std::format!(
                        "{} can't load its records after its tab: a relation manager's tab loads them as it opens. \
                         Remove `lazy_loaded()`",
                        ::core::stringify!(#resource),
                    ));
                }
                if !#is_manager {
                    for column in table.iter_columns().filter(|column| column.join_row_type().is_some()) {
                        problems.push(::std::format!(
                            "{} can't show `{}` of a join row: only a relation manager's table reads the join row \
                             that links its records to its owner",
                            ::core::stringify!(#resource),
                            column.name(),
                        ));
                    }
                }
                #boot_checks
                let infolist = #infolist;
                let export = #export_action;
                let import: ::core::option::Option<::halogen::import::ImportAction<#model>> = #import_action;
                if let ::core::option::Option::Some(::core::result::Result::Err(error)) = import.as_ref().map(|import| import.check(&form)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::Context;
    use crate::resource::declared;
    use crate::resource::has_many::has_many_code;
    use crate::resource::lifecycle::Lifecycle;
    use crate::resource::links::links;
    use crate::resource::mode::resource_mode;
    use crate::resource::relation_filters::relation_filters;
    use crate::resource::relations::relations;
    use crate::resource::tenancy::tenancy;

    #[test]
    fn the_constructor_checks_the_names_that_the_table_declares() {
        let mut block: syn::ItemImpl = syn::parse_quote!(
            impl PostResource {
                #[tab("published")]
                fn published(query: Builder<Post>, user: &User) -> Builder<Post> {
                    query
                }
            }
        );
        let (post, user) = (quote::format_ident!("Post"), quote::format_ident!("User"));
        let marks = Marks::take(&mut block.items, &post, &user).unwrap();
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Post>) -> Table<Post> {
                table
            }
        );
        let columns = [quote::format_ident!("title")];
        let none = quote!();
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let Declaration {
                    args,
                    resource,
                    model,
                    user,
                    ..
                } = *declaration;
                let lifecycle = Lifecycle::of(declaration);
                let version = Version::of(declaration, false);
                let context = Context {
                    resource,
                    model,
                    user,
                    labels: &none,
                    database_transactions: &none,
                    navigation_icon: &none,
                    replaced_delete: None,
                };
                let code = constructor(Constructor {
                    declaration,
                    marks: &marks,
                    mode: &resource_mode(args, &context, &none),
                    tenancy: &tenancy(args, resource, user, true),
                    version: &version,
                    links: &links(resource, &[]),
                    children: &has_many_code(resource, user, &[]),
                    relations: &relations(resource, user, &[], &[]),
                    filters: &relation_filters(declaration, &table, &[], &[]),
                    exchange: &Exchange::of(declaration).unwrap(),
                    infolist: &Infolist::of(declaration).unwrap(),
                    saving: &Saving::of(declaration, &columns, &lifecycle, &version).unwrap(),
                    columns: &columns,
                    relationship_keys: &[],
                    rule_columns: &[],
                    labels: &none,
                    action_lists: &none,
                    construct: &quote!(Self { form, table }),
                })
                .to_string();
                assert!(code.contains("impl PostResource"), "{code}");
                assert!(code.contains(r#"("tab" , "Tab::query" , & ["published"]"#), "{code}");
                assert!(code.contains("ResourceModel :: title"), "{code}");
                assert!(code.ends_with("Self { form , table } } }"), "{code}");
            },
        );
    }
}
