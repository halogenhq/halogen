use proc_macro2::TokenStream;
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Ident, ImplItem, ImplItemFn, ItemImpl, Type};

use crate::args::Args;
use crate::columns::{BoundColumns, ShownColumns, bound_columns, entry_columns, shown_columns};
use crate::relation_manager::Manager;

mod actions;
mod capabilities;
mod changes;
mod column_types;
mod columns;
pub(crate) mod construct;
mod database;
pub(crate) mod development;
mod doctor;
mod engine;
mod export;
mod exposure;
mod finders;
mod form_records;
pub(crate) mod generics;
mod global_search;
mod has_many;
mod infolist;
pub(crate) mod kind;
pub(crate) mod labels;
mod lenses;
mod lifecycle;
mod links;
pub(crate) mod navigation;
pub(crate) mod nesting;
mod notify;
mod page_methods;
mod pageless;
mod projection;
mod query;
mod records;
mod relation_filters;
mod relations;
mod reordering;
pub(crate) mod resource_impl;
mod saving;
mod soft_deleting;
mod tenancy;
mod validation;
mod version;
mod writes;

pub(crate) use self::actions::simple_header;
use self::capabilities::capabilities;
use self::changes::change_items;
use self::column_types::column_types;
use self::columns::{record_title_attribute, search_columns, sort_columns, title_name, with_columns};
use self::construct::{Constructor, FactParts, constructor, facts};
use self::database::database;
use self::engine::{EngineParts, engine, model_facts, named_relations};
use self::export::Exchange;
use self::finders::finders;
use self::form_records::{FormRecords, form_records};
use self::generics::Parameters;
pub(crate) use self::generics::declared_user;
use self::has_many::{has_many_code, has_many_repeaters, preceding};
use self::infolist::Infolist;
use self::kind::resource_kind;
use self::labels::resource_labels;
use self::lenses::Lenses;
use self::lifecycle::{AfterSave, Lifecycle};
use self::links::links;
use self::navigation::Navigation;
use self::page_methods::{page_heading, record_titles};
use self::projection::Projection;
use self::records::{RecordWrites, delete_record_write, record_writes};
use self::relation_filters::relation_filters;
use self::relations::relations;
use self::resource_impl::{ResourceImpl, typed_impl};
use self::saving::{Facts, Saving, save_items, write_facts};
use self::soft_deleting::{SoftDeleting, TrashHooks, soft_deleting};
use self::tenancy::tenancy;
use self::version::Version;
use self::writes::write_helpers;

pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let block: ItemImpl = syn::parse2(item)?;
    // A model that is one of the host's parameters is named as the generated items name it, and the errors name it as
    // the block declares it.
    let parameters = implemented_type(&block).and_then(|(_, parameters)| parameters);
    let args = match &parameters {
        Some(parameters) => parameters.internal_names(args),
        None => args,
    };
    let expanded = match crate::args::Declared::parse(args) {
        Ok(crate::args::Declared::Store(args)) => crate::store::expand(*args, block),
        Ok(crate::args::Declared::Model(args)) => generate(*args, block, None),
        Err(error) => Err(error),
    };
    expanded.map_err(|error| match &parameters {
        Some(parameters) => parameters.declared_error(error),
        None => error,
    })
}

pub(crate) fn generic_self_type<'a>(
    block: &'a ItemImpl,
    attribute: &str,
    hooks: &str,
    example: &str,
    more: bool,
) -> syn::Result<(&'a Ident, Option<Parameters>)> {
    let ident = type_name(block, attribute, hooks, example)?;
    let parameters = Parameters::of(block, ident, attribute, more)?;
    Ok((ident, parameters))
}

pub(crate) fn implemented_type(block: &ItemImpl) -> Option<(&Ident, Option<Parameters>)> {
    let ident = named_type(block)?;
    let parameters = Parameters::of(block, ident, "", true).ok()?;
    Some((ident, parameters))
}

fn type_name<'a>(block: &'a ItemImpl, attribute: &str, hooks: &str, example: &str) -> syn::Result<&'a Ident> {
    let usage =
        format!("`{attribute}` goes on an `impl` of `halogen::{hooks}`, as `impl halogen::{hooks} for {example}`");
    match &block.trait_ {
        Some((path, _))
            if block.modifiers.polarity.is_none()
                && path
                    .segments
                    .last()
                    .is_some_and(|segment| segment.ident == hooks && segment.arguments.is_none()) => {}
        Some((path, _)) => return Err(syn::Error::new_spanned(path, usage)),
        None => return Err(syn::Error::new_spanned(&block.self_ty, usage)),
    }
    named_type(block)
        .ok_or_else(|| syn::Error::new_spanned(&block.self_ty, format!("expected a type name, such as `{example}`")))
}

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

pub(crate) struct Declaration<'a> {
    pub args: &'a Args,
    pub resource: &'a Ident,
    pub model: &'a syn::Path,
    pub model_name: &'a Ident,
    pub user: &'a syn::Path,
    pub parameters: Option<&'a Parameters>,
    /// Whether the model is one of the host's parameters, as a plugin's resource over the application's model is.
    pub generic_model: bool,
    pub manager: Option<&'a Manager>,
    pub attribute: &'static str,
    pub items: &'a [ImplItem],
}

impl<'a> Declaration<'a> {
    pub(crate) fn function(&self, name: &str) -> Option<&'a ImplItemFn> {
        self.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    }

    /// Whether the resource has pages, which a resource declares with its table, and a relation manager always has.
    pub(crate) fn has_pages(&self) -> bool {
        self.manager.is_some() || self.args.representation.is_none()
    }

    /// The registration's configuration, which the constructor holds, for a hook that takes it: `&()`
    /// for a resource without one.
    pub(crate) fn configuration_argument(&self) -> TokenStream {
        match &self.args.configuration {
            Some(_) => quote!(&configuration),
            None => quote!(&()),
        }
    }

    /// The call of the resource's `policy()`, which a resource generic over its user alone names the user in, and
    /// which a resource over more parameters takes them through.
    pub(crate) fn policy(&self) -> TokenStream {
        let user = self.user;
        match self.parameters {
            Some(parameters) if parameters.others().next().is_none() => quote!(policy::<#user>()),
            _ => quote!(policy()),
        }
    }

    /// The field of a generated struct, as `Engine` and `Save`, that holds the model's type, which a struct whose impl
    /// reads a model that is one of the host's parameters needs, and its value.
    pub(crate) fn model_marker(&self) -> (Option<TokenStream>, Option<TokenStream>) {
        if self.generic_model {
            (
                Some(quote!(model: ::core::marker::PhantomData<fn() -> ResourceModel>,)),
                Some(quote!(model: ::core::marker::PhantomData,)),
            )
        } else {
            (None, None)
        }
    }

    /// The marker of the resource's other parameters, which its value holds after the declared resource.
    pub(crate) fn marker(&self) -> Option<TokenStream> {
        self.parameters
            .is_some_and(|parameters| parameters.others().next().is_some())
            .then(|| quote!(, ::core::marker::PhantomData))
    }

    pub(crate) fn hooks(&self) -> TokenStream {
        match self.manager {
            None => quote!(::halogen::ResourceHooks),
            Some(_) => quote!(::halogen::RelationManagerHooks),
        }
    }

    pub(crate) fn call(&self, hook: &ImplItemFn) -> TokenStream {
        let (resource, hooks, name) = (self.resource, self.hooks(), &hook.sig.ident);
        quote_spanned!(name.span()=> <#resource as #hooks>::#name)
    }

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

pub(crate) fn generate(args: Args, block: ItemImpl, manager: Option<Manager>) -> syn::Result<TokenStream> {
    let (attribute, hooks, example) = match manager {
        Some(_) => (
            "#[halogen::relation_manager]",
            "RelationManagerHooks",
            "PostsRelationManager",
        ),
        None => ("#[halogen::resource]", "ResourceHooks", "PostResource"),
    };
    let (resource, parameters) = generic_self_type(&block, attribute, hooks, example, manager.is_none())?;
    let resource = &resource.clone();
    let user = &declared_user(args.user.as_ref(), parameters.as_ref())?;
    let model = &args.model;
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    // The hooks as the generated items read them, with the host's parameters after the user's by their internal names.
    let hooks: ItemImpl = match &parameters {
        Some(parameters) => syn::parse2(parameters.internal_names(block.to_token_stream()))?,
        None => block.clone(),
    };
    let declaration = &Declaration {
        args: &args,
        resource,
        model,
        model_name,
        user,
        parameters: parameters.as_ref(),
        generic_model: parameters.as_ref().is_some_and(|parameters| parameters.is_other(model)),
        manager: manager.as_ref(),
        attribute,
        items: &hooks.items,
    };
    generics::check_generic(declaration)?;
    let pages = pageless::Pages::of(declaration)?;
    let (form, table) = (&pages.form, &pages.table);
    let lenses = Lenses::of(declaration)?;
    let configured_table = declaration
        .function("configured_table")
        .filter(|_| declaration.manager.is_none());
    let tables = &lenses.with_table(table, configured_table);
    let infolist = Infolist::of(declaration)?;
    let exchange = Exchange::of(declaration)?;
    let (rules, rule_columns) = validation::rules(declaration);
    let narrow = query::narrow(declaration)?;
    let action_lists = actions::action_lists(declaration, &exchange)?;
    let lifecycle = Lifecycle::of(declaration);
    let has_many = has_many_repeaters(model, form);
    let version = Version::of(declaration);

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
    } = bound_columns(model, tables);
    let ShownColumns {
        columns: shown,
        relations: relation_columns,
    } = shown_columns(model, tables);
    let relations = relations(&relation_columns, &exchange.export_relations);
    // The engine gives a record that joins the list its place there. A generic model has no setter by the column's name.
    let order = reordering::reorder_column(declaration).filter(|_| !declaration.generic_model);
    let written = with_columns(&columns, order.into_iter());
    let saving = Saving::of(declaration, &written, &preceding(&has_many), &lifecycle, &version)?;
    let filters = relation_filters(declaration, tables, &table_filters, &relationships);
    let links = links(&many, form);
    if let (Some(_), Some(repeater)) = (&manager, has_many.first()) {
        return Err(syn::Error::new_spanned(
            &repeater.relation,
            match repeater.layout {
                Some(_) => {
                    "a relation manager's form can't edit another related record, since its one modal can't follow \
                     each record's policy: edit it on the create and edit pages of the related model's resource, or in \
                     that record's own"
                }
                None => {
                    "a relation manager's form can't repeat the related records of its own records: manage them with \
                     the related model's resource"
                }
            },
        ));
    }
    let children = has_many_code(resource, user, &has_many);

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
    let declared_transactions = match args.database_transactions {
        Some(enabled) => quote!(::core::option::Option::Some(#enabled)),
        None => quote!(::core::option::Option::None),
    };
    let database_transactions =
        quote!(::halogen::macro_support::database_transactions::<#user>(#declared_transactions).await);

    let policy = declaration.policy();
    let context = Context {
        resource,
        model,
        user,
        policy: &policy,
        labels: &labels,
        database_transactions: &database_transactions,
        navigation_icon: &navigation.icon,
        replaced_delete: lifecycle.replaced_delete.as_ref(),
        reorders: reordering::reorder_column(declaration).is_some(),
        marker: &declaration.marker().unwrap_or_default(),
        model_marker: declaration.model_marker(),
    };
    let kind = match &manager {
        None => resource_kind(&args, &context, &narrow),
        Some(manager) => crate::relation_manager::kind(&args, &context, manager)?,
    };
    let tenancy = tenancy(&args, resource, user, manager.is_none() && args.parent.is_none());
    let title_column = title_name(args.record_title_attribute.as_ref());
    let SoftDeleting {
        items: trash_items,
        delete: model_delete,
        trash,
        ..
    } = soft_deleting(&args, &context);
    let trash_hooks = TrashHooks::of(declaration)?;
    let delete_record_write = delete_record_write(declaration, &lifecycle, model_delete);
    let (page_heading, words_records) = page_heading(declaration)?;

    let relationship_types = [&filters.types[..], &links.types, &children.types].concat();
    let facts = facts(&FactParts {
        declaration,
        title_column: &title_column,
        navigation: &navigation,
        tenancy: &tenancy,
        relationships: &relationship_types,
        relation_filters: &filters.names,
        has_record_headings: words_records,
        labels: &labels,
    });
    let (kind_parts, policy) = (&kind.construction.parts, &kind.construction.policy);
    let fields = quote! {
        #kind_parts
        infolist,
        export,
        import: import.map(::core::convert::From::from),
        problems,
        site: ::halogen::macro_support::Site::here(),
        revisions: ::core::default::Default::default(),
        record: ::core::clone::Clone::clone(model_facts().record()),
        model: ::core::option::Option::Some(model_facts()),
        writes: write_facts(),
        policy: #policy,
        facts: #facts,
    };
    let projection = if args.without_projection {
        Projection::whole(&fields, &kind.construction.construct)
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
            (&fields, &kind.construction.construct),
        )?
    };
    let capabilities = capabilities(declaration, &exchange)?;
    let typed = typed_impl(&ResourceImpl {
        user,
        model_marker: &declaration.model_marker().1,
        typed: &kind.typed,
        navigation_badge: &navigation.badge,
        page_heading: &page_heading,
        capabilities: &capabilities.methods,
    });

    let Projection {
        keys: projected_keys,
        construct,
        index_attributes,
    } = projection;
    let constructor = constructor(Constructor {
        declaration,
        construction: &kind.construction,
        tenancy: &tenancy,
        version: &version,
        links: &links,
        children: &children,
        relations: &relations,
        filters: &filters,
        lenses: &lenses,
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
        resource,
        user,
        lifecycle: &lifecycle,
        saving: &saving,
        version: &version,
        delete_record_write: &delete_record_write,
    });
    let form_records = form_records(FormRecords {
        user,
        lifecycle: &lifecycle,
        record_title_attribute: &record_title_attribute,
    });
    let validation = validation::validation(validation::Validation {
        user,
        columns: &columns,
        relationships: &relationships,
        rules: &rules,
    });
    // What the list reads, with what an import or a relationship column looks a record up by: the form's columns.
    let read_columns = with_columns(&columns, search_columns(&args, tables, &table_columns).into_iter());
    let read_columns = with_columns(&read_columns, sort_columns(model, tables, &table_columns).into_iter());
    let read_columns = with_columns(&read_columns, shown.iter().cloned());
    let entries = declaration
        .function("infolist")
        .filter(|_| manager.is_none())
        .map(|infolist| entry_columns(model, infolist))
        .unwrap_or_default();
    let described = with_columns(&columns, shown.iter().cloned());
    let described = with_columns(
        &described,
        entries.into_iter().chain(args.record_title_attribute.clone()),
    );
    let named = named_relations(
        &args,
        &relation_columns,
        &exchange.export_relations,
        &table_filters,
        &filters.constrained,
    );
    let engine = engine(
        declaration,
        EngineParts {
            related_methods: &kind.related_methods,
            trash_method: &trash_hooks.engine_method,
            after_save: &after_save,
            title_column: &title_column,
            index_attributes: &index_attributes,
        },
    );
    let write_facts = write_facts(Facts {
        generic_model: declaration.generic_model,
        representation: args.representation.as_ref(),
        declared_transactions: &declared_transactions,
        has_tree,
        lifecycle: &lifecycle,
        saving: &saving,
        version: &version,
        columns: &columns,
        links: &links,
        children: &children,
        trash: &trash,
    });
    let items = [
        tenancy.items,
        labels_of,
        record_titles(declaration)?,
        constructor,
        save_items(declaration, &lifecycle, &saving),
        kind.items,
        projected_keys,
        capabilities.items,
        write_helpers(&columns),
        model_facts(
            declaration.generic_model,
            &args,
            &read_columns,
            &named,
            &relations.columns,
            &described,
        ),
        engine,
        write_facts,
        record_writes,
        change_items(declaration),
        database(),
        form_records,
        lifecycle.extra_input_columns.unwrap_or_default(),
        trash_items,
        trash_hooks.items,
        children.items,
        finders(&saving.creates_itself, user),
        column_types(),
        infolist.load_relations,
        validation,
        typed,
    ];
    let mut emitted = block.clone();
    emitted.items.extend(associated_types(&args, manager.as_ref()));
    expansion(declaration, &emitted, &items)
}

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

fn expansion(declaration: &Declaration, block: &ItemImpl, items: &[TokenStream]) -> syn::Result<TokenStream> {
    let Declaration {
        resource,
        model,
        user,
        parameters,
        generic_model,
        manager,
        ..
    } = *declaration;
    // The host's parameters after the user's, which the resource holds no value of.
    let others: Vec<&Ident> = parameters
        .map(|parameters| parameters.others().collect())
        .unwrap_or_default();
    let marker = (!others.is_empty()).then(|| quote!(, ::core::marker::PhantomData<fn() -> (#(#others,)*)>));
    let declared = match manager {
        None => quote! {
            pub struct #resource(::halogen::macro_support::DeclaredResource<'static, #user> #marker);

            impl ::core::default::Default for #resource {
                fn default() -> Self {
                    Self::new()
                }
            }
        },
        Some(manager) => crate::relation_manager::declared(resource, user, manager),
    };
    // Spanned at the model the user wrote. rustc checks an impl's bounds before any body, so a struct
    // that isn't a `#[model]` gets this error first, and the errors of each use of it follow. A model
    // that is one of the host's parameters is one by its bounds.
    let is_model = (!generic_model).then(|| {
        quote_spanned!(model.span()=>
            const _: () = {
                #[allow(dead_code)]
                trait Model: ::halogen::macro_support::IsModel {}
                impl Model for #model {}
            };
        )
    });
    let record = if generic_model {
        quote_spanned!(model.span()=> type ResourceModel = #model;)
    } else {
        quote_spanned!(model.span()=>
            type ResourceModel = <
                <<#model as ::laravel::model::Model>::Create as ::core::future::IntoFuture>::Output as CreateOutput
            >::Model;
        )
    };
    let route_key = quote!(
        type RouteKey = <ResourceModel as ::laravel::routing::RouteModel>::Key;
    );
    let items: TokenStream = [record, route_key].into_iter().chain(items.iter().cloned()).collect();
    let (declared, items) = match parameters {
        None => (declared, items),
        Some(parameters) => (
            parameters.declared_names(parameters.forward(&[resource], declared)?),
            parameters.forward(&[resource], items)?,
        ),
    };
    Ok(quote! {
        #is_model

        #block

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

            #items
        };
    })
}

pub(crate) struct Context<'a> {
    pub resource: &'a Ident,
    pub model: &'a syn::Path,
    pub user: &'a syn::Path,
    /// The call of the resource's `policy()`.
    pub policy: &'a TokenStream,
    pub labels: &'a TokenStream,
    pub database_transactions: &'a TokenStream,
    pub navigation_icon: &'a TokenStream,
    pub replaced_delete: Option<&'a TokenStream>,
    /// Whether the table reorders its records, which the policy's `reorder` then decides.
    pub reorders: bool,
    /// What the resource's value holds after its declared resource: the marker of the host's parameters after the
    /// user's, or nothing.
    pub marker: &'a TokenStream,
    /// The field that holds the model's type in a generated struct, and its value, for a model that is one of the
    /// host's parameters.
    pub model_marker: (Option<TokenStream>, Option<TokenStream>),
}

#[cfg(test)]
pub(crate) fn declared(args: TokenStream, block: TokenStream, test: impl FnOnce(&Declaration)) {
    let args = Args::parse(args).expect("the arguments parse");
    let block: ItemImpl = syn::parse2(block).expect("the block parses");
    let (resource, parameters) =
        generic_self_type(&block, "#[halogen::resource]", "ResourceHooks", "PostResource", true).expect("a resource");
    let user = declared_user(args.user.as_ref(), parameters.as_ref()).expect("a user");
    let model_name = &args.model.segments.last().expect("a path has a segment").ident;
    test(&Declaration {
        args: &args,
        resource,
        model: &args.model,
        model_name,
        user: &user,
        parameters: parameters.as_ref(),
        generic_model: false,
        manager: None,
        attribute: "#[halogen::resource]",
        items: &block.items,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attribute_goes_on_the_hooks_impl() {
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
                        table.filters((
                            QueryFilter::new("mine").query_with(|query: Builder<Post>, user: &User| query),
                        ))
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
        assert!(error(quote!(rank_global_search_results), TokenStream::new()).contains("needs the columns"));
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
