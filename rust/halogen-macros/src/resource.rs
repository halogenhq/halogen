//! `#[halogen::resource]`, and through [`generate`], `#[halogen::relation_manager]`: the expansion
//! of an `impl` block into a resource, which each feature's emitter under `resource/` adds its part
//! to.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Ident, ImplItem, ImplItemFn, ItemImpl, Type};

use crate::args::Args;
use crate::columns::{BoundColumns, ShownColumns, bound_columns, shown_columns};
use crate::relation_manager::Manager;

mod actions;
pub(crate) mod bulk;
mod capabilities;
mod changes;
mod column_types;
mod columns;
mod conditions;
mod construct;
mod database;
mod doctor;
mod export;
mod exposure;
mod finders;
mod form_records;
pub(crate) mod generics;
mod global_search;
mod has_many;
mod infolist;
pub(crate) mod labels;
mod lifecycle;
mod links;
mod list;
mod methods;
pub(crate) mod mode;
pub(crate) mod navigation;
mod nesting;
mod page_methods;
mod projection;
mod query;
mod queued;
mod records;
mod relation_filters;
mod relations;
mod reordering;
mod resource_impl;
mod saving;
mod schema;
mod search;
mod soft_deleting;
mod tenancy;
mod transactions;
mod validation;
mod version;
mod writes;

use self::capabilities::capabilities;
use self::changes::change_items;
use self::column_types::column_types;
use self::columns::{record_title_attribute, search_columns, sort_columns, title_name, with_columns};
use self::conditions::conditions;
use self::construct::{Constructor, constructor};
use self::database::database;
use self::export::Exchange;
use self::finders::finders;
use self::form_records::{FormRecords, edit_record, form_records};
use self::generics::{UserParameter, declared_user};
use self::has_many::{has_many_code, has_many_repeaters};
use self::infolist::Infolist;
use self::labels::resource_labels;
use self::lifecycle::{AfterSave, Lifecycle};
use self::links::links;
use self::list::{rows, sorting};
use self::methods::Marks;
use self::mode::resource_mode;
use self::navigation::{Navigation, simple_and_cluster};
use self::page_methods::{page_methods, record_titles};
use self::projection::Projection;
use self::query::queries;
use self::records::{RecordWrites, delete_record_write, record_writes};
use self::relation_filters::relation_filters;
use self::relations::relations;
use self::resource_impl::{ResourceImpl, resource_impl};
use self::saving::{Saving, Writes, write_impl};
use self::schema::resource_schema;
use self::search::{engine_search, search};
use self::soft_deleting::{SoftDeleting, soft_deleting};
use self::tenancy::tenancy;
use self::transactions::Transactions;
use self::version::Version;
use self::writes::write_helpers;

pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let block: ItemImpl = syn::parse2(item)?;
    if crate::args::names_store(&args) {
        return crate::store::expand(args, block);
    }
    let args = Args::parse(args)?;
    generate(args, block, None)
}

/// The name of the type whose `impl` of the trait `hooks` an attribute goes on, such as
/// `PostResource` in `impl halogen::ResourceHooks for PostResource`, which takes no generic
/// parameters.
pub(crate) fn self_type<'a>(
    block: &'a ItemImpl,
    attribute: &str,
    hooks: &str,
    example: &str,
) -> syn::Result<&'a Ident> {
    let ident = type_name(block, attribute, hooks, example)?;
    if !block.generics.params.is_empty() || takes_arguments(block) {
        return Err(syn::Error::new_spanned(
            &block.generics,
            format!("`{attribute}` takes no generic parameters"),
        ));
    }
    Ok(ident)
}

/// The name of the type whose `impl` of the trait `hooks` an attribute goes on, and its user
/// parameter when it is generic over the host's user, as
/// `impl<U: AnnouncementsUser> halogen::ResourceHooks for AnnouncementResource<U>` is.
pub(crate) fn generic_self_type<'a>(
    block: &'a ItemImpl,
    attribute: &str,
    hooks: &str,
    example: &str,
) -> syn::Result<(&'a Ident, Option<UserParameter>)> {
    let ident = type_name(block, attribute, hooks, example)?;
    let user = UserParameter::of(block, ident, attribute)?;
    Ok((ident, user))
}

/// The type that `block` implements a trait for, and its user parameter, whichever the trait, for
/// the expansion of a block that an attribute rejected.
pub(crate) fn implemented_type(block: &ItemImpl) -> Option<(&Ident, Option<UserParameter>)> {
    let ident = named_type(block)?;
    let user = UserParameter::of(block, ident, "").ok()?;
    Some((ident, user))
}

/// The name of the type that `block` implements `hooks` for, a trait of `halogen` that it names by
/// its last segment, as `halogen::ResourceHooks` or `ResourceHooks`, so that the compiler checks each
/// of the block's items against the trait.
fn type_name<'a>(block: &'a ItemImpl, attribute: &str, hooks: &str, example: &str) -> syn::Result<&'a Ident> {
    let usage =
        format!("`{attribute}` goes on an `impl` of `halogen::{hooks}`, as `impl halogen::{hooks} for {example}`");
    match &block.trait_ {
        Some((None, path, _))
            if path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == hooks && segment.arguments.is_none()) => {}
        Some((_, path, _)) => return Err(syn::Error::new_spanned(path, usage)),
        None => return Err(syn::Error::new_spanned(&block.self_ty, usage)),
    }
    named_type(block)
        .ok_or_else(|| syn::Error::new_spanned(&block.self_ty, format!("expected a type name, such as `{example}`")))
}

/// The name of `block`'s self type, a plain type with or without generic arguments.
fn named_type(block: &ItemImpl) -> Option<&Ident> {
    match &*block.self_ty {
        Type::Path(self_ty) if self_ty.qself.is_none() && self_ty.path.leading_colon.is_none() => {
            match &self_ty.path.segments.iter().collect::<Vec<_>>()[..] {
                [segment] => Some(&segment.ident),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the self type of `block` takes generic arguments.
fn takes_arguments(block: &ItemImpl) -> bool {
    match &*block.self_ty {
        Type::Path(self_ty) => self_ty
            .path
            .segments
            .last()
            .is_some_and(|segment| !segment.arguments.is_none()),
        _ => false,
    }
}

/// The `impl` block of a resource or a relation manager, which each feature's emitter reads.
pub(crate) struct Declaration<'a> {
    pub args: &'a Args,
    pub resource: &'a Ident,
    pub model: &'a syn::Path,
    /// The model's name, `Post`, for the errors.
    pub model_name: &'a Ident,
    pub user: &'a syn::Path,
    /// The user's name, `User`, for the errors.
    pub user_name: &'a Ident,
    /// The block's user parameter, when it is generic over the host's user.
    pub user_parameter: Option<&'a UserParameter>,
    pub manager: Option<&'a Manager>,
    /// The attribute, `#[halogen::resource]` or `#[halogen::relation_manager]`, for the errors.
    pub attribute: &'static str,
    pub items: &'a [ImplItem],
}

impl<'a> Declaration<'a> {
    /// The `impl`'s function `name`, such as the hook `before_create`.
    pub(crate) fn function(&self, name: &str) -> Option<&'a ImplItemFn> {
        self.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    }

    /// The trait that the `impl` implements: `halogen::ResourceHooks`, or a relation manager's
    /// `halogen::RelationManagerHooks`.
    pub(crate) fn hooks(&self) -> TokenStream {
        match self.manager {
            None => quote!(::halogen::ResourceHooks),
            Some(_) => quote!(::halogen::RelationManagerHooks),
        }
    }

    /// The path of `hook`, one of the `impl`'s functions, through the trait, as
    /// `<PostResource as ::halogen::ResourceHooks>::before_save`.
    pub(crate) fn call(&self, hook: &ImplItemFn) -> TokenStream {
        let (resource, hooks, name) = (self.resource, self.hooks(), &hook.sig.ident);
        quote_spanned!(name.span()=> <#resource as #hooks>::#name)
    }

    /// The function `name` that the resource needs, which takes and returns a `kind` of its model.
    fn required(&self, name: &str, kind: &str) -> syn::Result<&'a ImplItemFn> {
        let (attribute, model_name) = (self.attribute, self.model_name);
        self.function(name).ok_or_else(|| {
            syn::Error::new_spanned(
                self.resource,
                format!(
                    "`{attribute}` needs `fn {name}({name}: {kind}<{model_name}>) -> {kind}<{model_name}>` in this \
                     `impl`"
                ),
            )
        })
    }
}

/// Expands a resource, or with `manager`, a relation manager: a resource of the records related to an
/// owner record, which `#[halogen::relation_manager]` declares.
pub(crate) fn generate(args: Args, mut block: ItemImpl, manager: Option<Manager>) -> syn::Result<TokenStream> {
    let (attribute, hooks, example) = match manager {
        Some(_) => (
            "#[halogen::relation_manager]",
            "RelationManagerHooks",
            "PostsRelationManager",
        ),
        None => ("#[halogen::resource]", "ResourceHooks", "PostResource"),
    };
    let (resource, user_parameter) = generic_self_type(&block, attribute, hooks, example)?;
    let resource = &resource.clone();
    let user = &declared_user(args.user.as_ref(), user_parameter.as_ref())?;
    let model = &args.model;
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    let user_name = match &user_parameter {
        Some(parameter) => &parameter.declared,
        None => &user.segments.last().expect("a path has a segment").ident,
    };
    let marks = Marks::take(&mut block.items, model_name, user_name)?;
    let declaration = &Declaration {
        args: &args,
        resource,
        model,
        model_name,
        user,
        user_name,
        user_parameter: user_parameter.as_ref(),
        manager: manager.as_ref(),
        attribute,
        items: &block.items,
    };
    generics::check_generic(declaration)?;
    let form = declaration.required("form", "Form")?;
    let table = declaration.required("table", "Table")?;
    let infolist = Infolist::of(declaration)?;
    let exchange = Exchange::of(declaration)?;
    marks.check_query_filters(table)?;
    let (rules, rule_columns) = validation::rules(declaration);
    let narrow = query::narrow(declaration)?;
    let action_lists = actions::action_lists(declaration, &exchange)?;
    let lifecycle = Lifecycle::of(declaration);
    let has_many = has_many_repeaters(model, form);
    let version = Version::of(declaration, !has_many.is_empty());

    let BoundColumns {
        columns,
        relationships,
        many,
        has_tree,
        ..
    } = bound_columns(model, form);
    let relationship_keys: Vec<&Ident> = relationships.iter().map(|relationship| &relationship.key).collect();
    let BoundColumns {
        columns: table_columns,
        filters: table_filters,
        ..
    } = bound_columns(model, table);
    let ShownColumns {
        columns: shown,
        relations: relation_columns,
    } = shown_columns(model, table);
    let relations = relations(resource, user, &relation_columns, &exchange.export_relations);
    let search_fns = search(
        &relations.searches,
        &relations.search_keys,
        &search_columns(&args, table, &table_columns),
    );
    let engine_search = engine_search(table)?;
    let saving = Saving::of(declaration, &columns, &lifecycle, &version)?;
    let filters = relation_filters(declaration, table, &table_filters, &relationships);
    let links = links(resource, &many);
    if let (Some(_), Some(repeater)) = (&manager, has_many.first()) {
        return Err(syn::Error::new_spanned(
            &repeater.relation,
            "a relation manager's form can't repeat the related records of its own records: manage them with the \
             related model's resource",
        ));
    }
    let children = has_many_code(resource, user, &has_many);
    // A save's changes and a conflict's record take those of the related records too.
    let extended_mut = (!many.is_empty() || !has_many.is_empty()).then(|| quote!(mut));

    let built_labels = resource_labels(declaration)?;
    // Where no registration is at hand, as in the typed URLs, a configurable resource's labels are
    // those of its configuration's `Default`, which `Panel::resource` registers.
    let (labels, built_labels, labels_of) = match &args.configuration {
        Some(configuration) => (
            quote!(labels_of(&<#configuration as ::core::default::Default>::default())),
            quote!(labels_of(&configuration)),
            quote_spanned! {configuration.span()=>
                /// The resource's labels in the registration that `configuration` configures.
                fn labels_of(configuration: &#configuration) -> ::halogen::macro_support::Labels {
                    #built_labels
                }

                const _: fn() = || {
                    fn is_configuration<T: ::halogen::ResourceConfiguration>() {}
                    is_configuration::<#configuration>();
                };
            },
        ),
        None => (built_labels.clone(), built_labels, TokenStream::new()),
    };
    // A save redirects under the slug of the registration that it came through, which `saved` has
    // in its scope.
    let saved_labels = match &args.configuration {
        Some(configuration) => quote!({
            let declared: #configuration = ::core::default::Default::default();
            labels_of(scope.0.unwrap_or(&declared))
        }),
        None => labels.clone(),
    };
    let after_save = AfterSave::of(declaration, &saved_labels)?;
    let navigation = Navigation::of(declaration)?;
    let record_title_attribute = record_title_attribute(args.record_title_attribute.as_ref());
    let transactions = Transactions::of(
        &args,
        user,
        transactions::Writes {
            version_check: version.is_checked,
            has_tree,
            has_links: !many.is_empty(),
            has_children: !has_many.is_empty(),
            has_form_locked: lifecycle.has_form_locked,
        },
    );

    let context = Context {
        resource,
        model,
        user,
        labels: &labels,
        database_transactions: &transactions.database,
        navigation_icon: &navigation.icon,
        replaced_delete: lifecycle.replaced_delete.as_ref(),
    };
    let mode = match &manager {
        None => resource_mode(&args, &context, &narrow),
        Some(manager) => crate::relation_manager::mode(&args, &context, manager)?,
    };
    let tenancy = tenancy(&args, resource, user, manager.is_none() && args.parent.is_none());
    let title_column = title_name(args.record_title_attribute.as_ref());
    let SoftDeleting {
        items: trash_items,
        delete: model_delete,
        ..
    } = soft_deleting(&args, &context, |_| TokenStream::new());
    let delete_record_write = delete_record_write(declaration, &lifecycle, model_delete);

    let construct_fields = &mode.construct_fields;
    let configuration_field = args.configuration.as_ref().map(|_| quote!(configuration,));
    let construct_fields = quote!(#construct_fields infolist, export, import, problems, #configuration_field);
    let projection = if args.without_projection {
        Projection::whole(&construct_fields)
    } else {
        let saved_relations = many.iter().map(|many| &many.relation);
        let saved_relations = saved_relations.chain(has_many.iter().map(|repeater| &repeater.relation));
        let saved_relations: Vec<&Ident> = saved_relations.collect();
        Projection::rows(
            &args,
            resource,
            &shown,
            &relation_columns,
            &columns,
            &saved_relations,
            &construct_fields,
        )?
    };
    let capabilities = capabilities(declaration, &exchange)?;
    let parts = ResourceImpl {
        user,
        mode: &mode,
        navigation: &navigation,
        simple_and_cluster: &simple_and_cluster(&args),
        tenancy_methods: &tenancy.methods,
        relationship_types: &filters.types,
        link_types: &links.types,
        child_types: &children.types,
        title_column: &title_column,
        filter_relationship_options: &filters.options,
        capabilities: &capabilities.methods,
        create_action_write: &saving.create_action_write,
        page_methods: &page_methods(declaration, &title_column)?,
    };
    let check_version = version.check(
        &transactions.lock_versioned,
        &extended_mut,
        &children.theirs,
        &links.link_theirs,
    );
    let writes = Writes {
        user,
        authorize_create: &mode.authorize_create,
        lifecycle: &lifecycle,
        links: &links,
        children: &children,
        transactions: &transactions,
        version: &version,
        saving: &saving,
        extended_mut: &extended_mut,
        check_version: &check_version,
    };
    // The `Resource` impl and the writes, which a nested resource emits again for the resource bound
    // to a parent record, whose type is `Bound` for a relation manager's owner record.
    let write_target = match &manager {
        None => quote!(#resource),
        Some(_) => quote!(Bound<'_>),
    };
    let mut resource_impls = resource_impl(&parts, &mode.target, &mode.slug, &mode.schema, &mode.resource_methods);
    let mut write_impls = write_impl(&write_target, &writes);
    if let Some(nested) = &mode.nested {
        resource_impls.extend(resource_impl(
            &parts,
            &nested.target,
            &nested.slug,
            &nested.schema,
            &nested.methods,
        ));
        write_impls.extend(write_impl(&nested.write_target, &writes));
    }

    let Projection {
        keys: projected_keys,
        attributes_fields,
        construct,
        index_names,
        index_row_of,
        edit_record_of,
    } = projection;
    let constructor = constructor(Constructor {
        declaration,
        marks: &marks,
        mode: &mode,
        tenancy: &tenancy,
        version: &version,
        links: &links,
        children: &children,
        relations: &relations,
        filters: &filters,
        exchange: &exchange,
        infolist: &infolist,
        saving: &saving,
        columns: &columns,
        relationship_keys: &relationship_keys,
        rule_columns: &rule_columns,
        labels: &built_labels,
        action_lists: &action_lists,
        construct: &construct,
    });
    let record_writes = record_writes(RecordWrites {
        user,
        lifecycle: &lifecycle,
        after_save: &after_save,
        saving: &saving,
        version: &version,
        can_view: &mode.can_view,
        delete_record_write: &delete_record_write,
        record_title_attribute: &record_title_attribute,
    });
    let form_records = form_records(FormRecords {
        resource,
        user,
        lifecycle: &lifecycle,
        version: &version,
        links: &links,
        children: &children,
        form_record_actions: &mode.form_record_actions,
        record_title_attribute: &record_title_attribute,
    });
    let validation = validation::validation(validation::Validation {
        user,
        columns: &columns,
        relationships: &relationships,
        links: &links,
        has_links: !many.is_empty(),
        rules: &rules,
    });
    // The columns that an import looks a record up by: its own form's, to update a record, and a
    // related resource's, for a relationship column.
    let lookup_columns = with_columns(&columns, table_columns.iter().cloned());
    let sort_columns = sort_columns(model, table, &table_columns);
    let items = [
        tenancy.items,
        labels_of,
        record_titles(declaration)?,
        constructor,
        write_impls,
        mode.items,
        projected_keys,
        capabilities.items,
        resource_schema(
            declaration,
            &record_title_attribute,
            &mode.table_actions_schema,
            &title_column,
        ),
        write_helpers(&columns),
        queries(declaration, &marks),
        sorting(&index_names, &index_row_of, &relations.sort_values, resource, user),
        rows(resource, &mode.row_states, user),
        record_writes,
        change_items(&columns),
        database(),
        form_records,
        lifecycle.extra_input_columns.unwrap_or_default(),
        edit_record(resource, &edit_record_of),
        version.fns.unwrap_or_default(),
        version.current,
        trash_items,
        links.fns,
        children.fns,
        finders(&saving.creates_itself, user),
        column_types(&relations.nullable, &sort_columns, &relations.texts),
        relations.fns,
        infolist.load_relations,
        search_fns,
        engine_search,
        validation,
        filters.offered_condition,
        conditions(
            filters.related_conditions.iter(),
            filters.unrelated_conditions.iter(),
            &table_columns,
            &lookup_columns,
        ),
        resource_impls,
    ];
    let action_fields = &mode.action_fields;
    let configuration_field = args.configuration.as_ref().map(|configuration| {
        quote! {
            /// The configuration of the resource's registration.
            configuration: #configuration,
        }
    });
    let fields = quote!(#action_fields #attributes_fields #configuration_field);
    let mut emitted = block.clone();
    emitted.items.extend(associated_types(&args, manager.as_ref()));
    expansion(declaration, &emitted, &marks.methods, &fields, &items)
}

/// The associated types of the hooks' trait, which the attribute declares from its arguments, each
/// `()` without its argument: a resource's `Input`, `Configuration` and `Parent`, and a relation
/// manager's `Input`, `Owner` and `JoinRow`.
fn associated_types(args: &Args, manager: Option<&Manager>) -> Vec<ImplItem> {
    let unit = || quote!(());
    let input = args.input.as_ref().map_or_else(unit, |input| quote!(#input));
    let types = match manager {
        None => {
            let configuration = args
                .configuration
                .as_ref()
                .map_or_else(unit, |configuration| quote!(#configuration));
            let parent = args
                .parent
                .as_ref()
                .map_or_else(unit, |parent| quote!(<#parent as ::halogen::ModelResource>::Model));
            quote! {
                type Input = #input;
                type Configuration = #configuration;
                type Parent = #parent;
            }
        }
        Some(manager) => {
            let owner = &manager.owner;
            let join_row = manager.join_row.as_ref().map_or_else(unit, |join_row| {
                let row = &join_row.row;
                quote!(#row)
            });
            quote! {
                type Input = #input;
                type Owner = #owner;
                type JoinRow = #join_row;
            }
        }
    };
    syn::parse2::<ItemImpl>(quote!(impl Hooks { #types }))
        .expect("the associated types parse")
        .items
}

/// The resource's struct, of the fields of `new`'s parts with `fields`, and its `items` in a `const`
/// block that names its model `ResourceModel`, beside `block`, the `impl` of its hooks, and the
/// inherent `impl` of its `marked` methods. A resource generic over the user declares its struct with
/// the block's generics, and each of its items that names the user declares the parameter.
fn expansion(
    declaration: &Declaration,
    block: &ItemImpl,
    marked: &[ImplItem],
    fields: &TokenStream,
    items: &[TokenStream],
) -> syn::Result<TokenStream> {
    let Declaration {
        resource,
        model,
        user_parameter,
        ..
    } = *declaration;
    let declared = quote! {
        pub struct #resource {
            form: ::halogen::form::Form<#model>,
            infolist: ::core::option::Option<::halogen::entries::Infolist<#model>>,
            table: ::halogen::table::Table<#model>,
            export: ::core::option::Option<::halogen::export::ExportAction<#model>>,
            import: ::core::option::Option<::halogen::import::ImportAction<#model>>,
            labels: ::halogen::macro_support::Labels,
            /// What `new` found wrong with the resource, which the panel reports at boot.
            problems: ::std::vec::Vec<::std::string::String>,
            #fields
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }
    };
    let items: TokenStream = items.iter().cloned().collect();
    let (declared, items) = match user_parameter {
        None => (declared, items),
        Some(user) => (
            user.declared_names(user.forward(&[resource], declared)?),
            user.forward(&[resource], items)?,
        ),
    };
    // Spanned at the arguments, so that an error points at the model or policy the user wrote. A
    // struct that isn't a `#[model]` fails the check. The model is then named `ResourceModel`
    // through the type its create returns, which stays unknown for such a struct rather than
    // becoming a type whose every use is another error. Records only pass through functions whose
    // signatures name `ResourceModel`, which keeps them unknown too.
    let is_model = quote_spanned!(model.span()=>
        const _: fn() = || {
            fn is_model<T: ::laravel::model::Model>() {}
            is_model::<#model>();
        };
    );
    let record = quote_spanned!(model.span()=>
        type ResourceModel = <
            <<#model as ::laravel::model::Model>::Create as ::core::future::IntoFuture>::Output as CreateOutput
        >::Model;
    );
    let marked = (!marked.is_empty()).then(|| {
        let (generics, self_ty) = (&block.generics, &block.self_ty);
        let where_clause = &generics.where_clause;
        quote! {
            impl #generics #self_ty #where_clause {
                #(#marked)*
            }
        }
    });
    Ok(quote! {
        #is_model

        #block

        #marked

        #declared

        const _: () = {
            use ::halogen::json::{Map, Value};

            // Public, though unnameable outside this block, so that `url`'s public signature may name the
            // record's key through it.
            pub trait CreateOutput {
                type Model;
            }

            impl<T> CreateOutput for ::laravel::Result<T> {
                type Model = T;
            }

            #record

            type RouteKey = <ResourceModel as ::laravel::routing::RouteModel>::Key;

            #items
        };
    })
}

/// What the expansion of a resource and of a relation manager share, which their own parts take.
pub(crate) struct Context<'a> {
    pub resource: &'a Ident,
    pub model: &'a syn::Path,
    pub user: &'a syn::Path,
    /// The `Labels` the resource is built with.
    pub labels: &'a TokenStream,
    /// Whether the writes run in a transaction: the panel's setting, read at write time, or the
    /// resource's own.
    pub database_transactions: &'a TokenStream,
    pub navigation_icon: &'a TokenStream,
    /// The resource's `delete_record`, called with `record` and `user`, which deletes in place of the
    /// model.
    pub replaced_delete: Option<&'a TokenStream>,
}

/// Parses `args` and `block` as `#[halogen::resource(args)]` does, and runs `test` on what it
/// declares.
#[cfg(test)]
pub(crate) fn declared(args: TokenStream, block: TokenStream, test: impl FnOnce(&Declaration)) {
    let args = Args::parse(args).expect("the arguments parse");
    let block: ItemImpl = syn::parse2(block).expect("the block parses");
    let (resource, user_parameter) =
        generic_self_type(&block, "#[halogen::resource]", "ResourceHooks", "PostResource").expect("a resource");
    let user = declared_user(args.user.as_ref(), user_parameter.as_ref()).expect("a user");
    let segment = |path: &syn::Path| path.segments.last().expect("a path has a segment").ident.clone();
    let (model_name, user_name) = (segment(&args.model), segment(&user));
    test(&Declaration {
        args: &args,
        resource,
        model: &args.model,
        model_name: &model_name,
        user: &user,
        user_name: &user_name,
        user_parameter: user_parameter.as_ref(),
        manager: None,
        attribute: "#[halogen::resource]",
        items: &block.items,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attribute_goes_on_the_hooks_impl_and_moves_the_marked_methods_out_of_it() {
        let inherent = expand(
            quote!(model = Post, policy = PostPolicy),
            quote!(
                impl PostResource {
                    fn form(form: Form<Post>) -> Form<Post> {
                        form
                    }

                    fn table(table: Table<Post>) -> Table<Post> {
                        table
                    }
                }
            ),
        )
        .unwrap_err();
        assert_eq!(
            inherent.to_string(),
            "`#[halogen::resource]` goes on an `impl` of `halogen::ResourceHooks`, as `impl halogen::ResourceHooks for \
             PostResource`"
        );

        let tokens = expand(
            quote!(model = Post, policy = PostPolicy, input = PostInput),
            quote!(
                impl halogen::ResourceHooks for PostResource {
                    fn form(form: Form<Post>) -> Form<Post> {
                        form
                    }

                    fn table(table: Table<Post>) -> Table<Post> {
                        table.filters((QueryFilter::new("mine"),))
                    }

                    #[filter("mine")]
                    fn mine(query: Builder<Post>, user: &User, _: &FilterValue) -> Builder<Post> {
                        query
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        for expected in [
            "impl halogen :: ResourceHooks for PostResource",
            "type Input = PostInput ;",
            "type Configuration = () ;",
            "type Parent = () ;",
            "impl PostResource { fn mine",
            "< Self as :: halogen :: ResourceHooks > :: form",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }
    }

    #[test]
    fn a_nested_resource_counts_its_badge_under_its_parent() {
        let tokens = expand(
            quote!(
                model = AgendaItem,
                policy = AgendaItemPolicy,
                parent = MeetupResource,
                parent_relationship = AgendaItem::meetup
            ),
            quote!(
                impl halogen::ResourceHooks for AgendaItemResource {
                    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
                        form
                    }

                    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
                        table
                    }

                    async fn navigation_badge(user: &User, meetup: &Meetup) -> laravel::Result<Option<Badge>> {
                        Ok(None)
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("type Parent = < MeetupResource as :: halogen :: ModelResource > :: Model ;"),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "< AgendaItemResource as :: halogen :: ResourceHooks > :: navigation_badge (user , parent) . await"
            ),
            "{tokens}"
        );
    }

    #[test]
    fn the_global_search_checks_its_columns_and_its_arguments() {
        let post = |args: TokenStream, extra: TokenStream| {
            expand(
                quote!(model = Post, policy = PostPolicy, #args),
                quote!(
                    impl halogen::ResourceHooks for PostResource {
                        fn form(form: Form<Post>) -> Form<Post> {
                            form
                        }

                        fn table(table: Table<Post>) -> Table<Post> {
                            table
                        }

                        #extra
                    }
                ),
            )
        };
        assert!(
            post(
                quote!(
                    globally_searchable_attributes = [Post::title, (Post::user, User::name)],
                    global_search_sort = 2
                ),
                quote!(
                    fn global_search_result_url(post: &Post) -> Option<String> {
                        None
                    }
                ),
            )
            .is_ok()
        );

        let error = |args: TokenStream, extra: TokenStream| post(args, extra).unwrap_err().to_string();
        assert!(
            error(
                quote!(globally_searchable_attributes = [User::name]),
                TokenStream::new()
            )
            .contains("a column of `Post`")
        );
        assert!(error(quote!(globally_searchable_attributes = []), TokenStream::new()).contains("at least one column"));
        assert!(
            error(
                quote!(globally_searchable_attributes = [Post::title, Post::title]),
                TokenStream::new()
            )
            .contains("twice")
        );
        assert!(error(quote!(global_search_sort = 1), TokenStream::new()).contains("needs the columns"));
        assert!(
            error(
                quote!(
                    globally_searchable_attributes = [Post::title],
                    global_search_results_limit = 0
                ),
                TokenStream::new()
            )
            .contains("at least 1")
        );
        let hook = quote!(
            fn global_search_result_title(post: &Post) -> String {
                String::new()
            }
        );
        assert!(error(TokenStream::new(), hook).contains("globally_searchable_attributes"));
        assert!(
            post(
                quote!(
                    parent = AuthorResource,
                    parent_relationship = Post::user,
                    globally_searchable_attributes = [Post::title]
                ),
                TokenStream::new()
            )
            .is_ok()
        );
    }

    #[test]
    fn a_simple_resource_refuses_a_create_or_edit_page_header() {
        let simple = |extra: TokenStream| {
            expand(
                quote!(model = Tag, policy = TagPolicy, simple),
                quote!(
                    impl halogen::ResourceHooks for TagResource {
                        fn form(form: Form<Tag>) -> Form<Tag> {
                            form
                        }

                        fn table(table: Table<Tag>) -> Table<Tag> {
                            table
                        }

                        #extra
                    }
                ),
            )
        };
        assert!(simple(TokenStream::new()).is_ok());
        for hook in ["create_header_actions", "edit_header_actions"] {
            let name = quote::format_ident!("{hook}");
            let error = simple(quote!(
                fn #name(actions: Actions<Self>) -> Actions<Self> {
                    actions
                }
            ))
            .unwrap_err();
            assert_eq!(
                error.to_string(),
                format!(
                    "a simple resource creates and edits its records in its list's modals, which have no header, so \
                     it has no `{hook}`: remove it, or remove `simple` to give the records their own pages"
                )
            );
        }
    }

    #[test]
    fn a_configurable_resource_is_no_nested_one() {
        let post = |args: TokenStream| {
            expand(
                quote!(model = Post, policy = PostPolicy, #args),
                quote!(
                    impl halogen::ResourceHooks for PostResource {
                        fn form(form: Form<Post>) -> Form<Post> {
                            form
                        }

                        fn table(table: Table<Post>) -> Table<Post> {
                            table
                        }
                    }
                ),
            )
        };
        assert!(post(quote!(configuration = Shelf)).is_ok());
        assert!(post(TokenStream::new()).is_ok());

        let error = post(quote!(
            configuration = Shelf,
            parent = AuthorResource,
            parent_relationship = Post::user
        ))
        .unwrap_err();
        assert!(
            error
                .to_string()
                .starts_with("a nested resource lives under its parent record's pages")
        );
    }
}
