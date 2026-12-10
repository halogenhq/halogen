use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Ident, ImplItem, ItemImpl, LitStr, Type};

use crate::args::{Args, GlobalColumn};
use crate::columns::{BoundColumns, Relationship, ShownColumns, bound_columns, entry_relations, shown_columns};
use crate::import::ImportCode;
use crate::relation_manager::Manager;

pub(crate) mod bulk;
mod columns;
mod doctor;
mod global_search;
mod has_many;
pub(crate) mod hooks;
pub(crate) mod labels;
mod links;
mod methods;
pub(crate) mod mode;
mod nesting;
mod projection;
mod relations;
mod search;
mod soft_deleting;
mod tenancy;
mod writes;

use self::columns::{named_columns, ruled_columns, title_name};
use self::global_search::{GlobalSearchCode, global_search};
use self::has_many::{HasManyCode, has_many_code, has_many_repeaters};
use self::hooks::{check_hook_names, hook_call, takes_guests};
use self::labels::{Names, labels};
use self::links::{Links, links};
use self::methods::{
    FilterMethod, Marked, constraint_relations, filter_ident, filter_methods, named_methods, query_filter_names,
};
use self::mode::{Mode, resource_mode};
use self::projection::{Projection, column_name};
use self::relations::{Relations, entry_relation, load_entry_relations, relations};
use self::search::{engine_search, search};
use self::soft_deleting::{SoftDeleting, soft_deleting};
use self::tenancy::{TenancyCode, tenancy};
use self::writes::write;

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let block: ItemImpl = syn::parse2(item)?;
    if crate::args::names_store(&args) {
        return crate::store::expand(args, block);
    }
    let args = Args::parse(args)?;
    generate(args, block, None)
}

/// The name of the type that an `impl` block under `attribute` implements, such as `PostResource`.
pub fn self_type<'a>(block: &'a ItemImpl, attribute: &str, example: &str) -> syn::Result<&'a Ident> {
    if let Some((_, trait_, _)) = &block.trait_ {
        return Err(syn::Error::new_spanned(
            trait_,
            format!("`{attribute}` goes on an inherent `impl`, such as `impl {example} {{ .. }}`"),
        ));
    }
    if !block.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &block.generics,
            format!("`{attribute}` takes no generic parameters"),
        ));
    }
    let Type::Path(self_ty) = &*block.self_ty else {
        return Err(syn::Error::new_spanned(
            &block.self_ty,
            format!("expected a type name, such as `{example}`"),
        ));
    };
    self_ty
        .path
        .get_ident()
        .ok_or_else(|| syn::Error::new_spanned(self_ty, format!("expected a type name, such as `{example}`")))
}

/// Expands a resource, or with `manager`, a relation manager: a resource of the records related to an
/// owner record, which `#[halogen::relation_manager]` declares.
pub fn generate(args: Args, mut block: ItemImpl, manager: Option<Manager>) -> syn::Result<TokenStream> {
    let attribute = match manager {
        Some(_) => "#[halogen::relation_manager]",
        None => "#[halogen::resource]",
    };
    let resource = &self_type(&block, attribute, "PostResource")?.clone();

    let Args {
        model,
        user,
        without_projection,
        input: extra_input,
        ..
    } = &args;
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    let user_name = &user.segments.last().expect("a path has a segment").ident;
    let filter_signature = format!(
        "(query: Builder<{model_name}>, user: &{user_name}, value: &FilterValue) -> Builder<{model_name}>`, or with \
         a form, `input: &YourInput"
    );
    let filter_methods = filter_methods(&mut block.items, &filter_signature)?;
    let search_signature =
        format!("(query: Builder<{model_name}>, user: &{user_name}, search: &str) -> Builder<{model_name}>");
    let search_methods = named_methods(&mut block.items, Marked::SEARCH, &search_signature)?;
    let sort_signature = format!("(query: Builder<{model_name}>, direction: Direction) -> Builder<{model_name}>");
    let sort_methods = named_methods(&mut block.items, Marked::SORT, &sort_signature)?;
    let tab_signature = format!("(query: Builder<{model_name}>, user: &{user_name}) -> Builder<{model_name}>");
    let tab_methods = named_methods(&mut block.items, Marked::TAB, &tab_signature)?;
    let ternary_signature =
        format!("(query: Builder<{model_name}>, user: &{user_name}, value: Option<bool>) -> Builder<{model_name}>");
    let ternary_methods = named_methods(&mut block.items, Marked::TERNARY, &ternary_signature)?;
    check_hook_names(
        &block.items,
        &[
            &filter_methods,
            &search_methods,
            &sort_methods,
            &tab_methods,
            &ternary_methods,
        ],
    )?;
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let required = |name: &str, kind: &str| {
        function(name).ok_or_else(|| {
            syn::Error::new_spanned(
                resource,
                format!(
                    "`{attribute}` needs `fn {name}({name}: {kind}<{model_name}>) -> {kind}<{model_name}>` in this \
                     `impl`"
                ),
            )
        })
    };
    let form = required("form", "Form")?;
    let table = required("table", "Table")?;
    // A nested resource's pages live under a parent record, and the routes of these parts, which
    // name the resource by its slug alone, reach none.
    if args.parent.is_some() {
        for (hook, what) in [
            ("export", "an export"),
            ("import", "an import"),
            ("toolbar_actions", "bulk actions"),
            ("index_header_actions", "the list's header actions"),
            ("relation_managers", "relation managers"),
            ("record_sub_navigation", "a sub-navigation of its own"),
            ("header_widgets", "widgets"),
            ("footer_widgets", "widgets"),
            ("navigation_badge", "a navigation badge"),
            ("badge", "a navigation badge"),
        ] {
            if let Some(function) = function(hook) {
                return Err(syn::Error::new_spanned(
                    &function.sig.ident,
                    format!(
                        "a nested resource can't have {what}: its pages live under its parent record, whose \
                         sub-navigation leads to them"
                    ),
                ));
            }
        }
    }
    // Without an infolist, the View page shows the form read-only.
    let mut infolist_relations = Vec::new();
    let infolist = match function("infolist") {
        Some(infolist) if manager.is_some() => {
            return Err(syn::Error::new_spanned(
                &infolist.sig.ident,
                "a relation manager shows its records in its table and modals, so it has no infolist: declare \
                 `infolist` in the related model's resource",
            ));
        }
        Some(infolist) if infolist.sig.asyncness.is_some() => {
            return Err(syn::Error::new_spanned(
                infolist.sig.asyncness,
                format!(
                    "`infolist` lays out the entries rather than reading them, so it isn't `async`: \
                     `fn infolist(infolist: Infolist<{model_name}>) -> Infolist<{model_name}>`"
                ),
            ));
        }
        Some(infolist) => {
            let name = &infolist.sig.ident;
            infolist_relations = entry_relations(model, infolist);
            let relations = infolist_relations.iter().map(entry_relation);
            quote!(::core::option::Option::Some(Self::#name(
                ::halogen::entries::Infolist::with_relations([#(#relations),*])
            )))
        }
        None => quote!(::core::option::Option::None),
    };
    let load_entry_relations = load_entry_relations(user, &infolist_relations);
    // The list's export and import (P17), which a relation manager's table doesn't offer.
    let list_action = |name: &str, action: &str| match function(name) {
        Some(function) if manager.is_some() => Err(syn::Error::new_spanned(
            &function.sig.ident,
            format!("a relation manager's table offers no {name}: declare `{name}` in the related model's resource"),
        )),
        Some(function) if function.sig.asyncness.is_some() => Err(syn::Error::new_spanned(
            function.sig.asyncness,
            format!(
                "`{name}` configures the {name} rather than running it, so it isn't `async`: \
                 `fn {name}(action: {action}<{model_name}>) -> {action}<{model_name}>`"
            ),
        )),
        Some(function) => Ok(Some(function.sig.ident.clone())),
        None => Ok(None),
    };
    let export = list_action("export", "ExportAction")?;
    // The relation columns that the export adds, which its `columns` names as the table's do.
    let export_relations = match (&export, function("export")) {
        (Some(_), Some(export)) => shown_columns(model, export).relations,
        _ => Vec::new(),
    };
    let import = list_action("import", "ImportAction")?;
    for name in query_filter_names(table) {
        if !filter_methods.iter().any(|method| method.name.value() == name.value()) {
            return Err(syn::Error::new_spanned(
                &name,
                format!(
                    "`QueryFilter::new({name:?})` needs a method that applies it: \
                     `#[filter({name:?})] fn {ident}{filter_signature}` in this `impl`",
                    name = name.value(),
                    ident = filter_ident(&name),
                ),
            ));
        }
    }
    let filter_names: Vec<&LitStr> = filter_methods.iter().map(|method| &method.name).collect();
    let filter_calls = filter_methods.iter().map(
        |FilterMethod {
             name,
             method,
             takes_guests,
         }| {
            let call = hook_call(
                *takes_guests,
                quote!(builder),
                quote_spanned!(method.span()=> #resource::#method(builder, user, &argument)),
            );
            quote_spanned!(method.span()=> #name => match ::halogen::macro_support::filter_argument(value) {
            ::core::option::Option::Some(argument) => #call,
            ::core::option::Option::None => builder,
        },)
        },
    );
    let method_names = |methods: &[FilterMethod]| methods.iter().map(|method| method.name.clone()).collect::<Vec<_>>();
    let (search_names, sort_names, tab_names, ternary_names) = (
        method_names(&search_methods),
        method_names(&sort_methods),
        method_names(&tab_methods),
        method_names(&ternary_methods),
    );
    let search_calls = search_methods.iter().map(
        |FilterMethod {
             name,
             method,
             takes_guests,
         }| {
            let call = hook_call(
                *takes_guests,
                quote!(builder),
                quote_spanned!(method.span()=> #resource::#method(builder, user, search)),
            );
            quote_spanned!(method.span()=> #name => #call,)
        },
    );
    let sort_calls = sort_methods.iter().map(|FilterMethod { name, method, .. }| {
        quote_spanned!(method.span()=> #name => #resource::#method(builder, direction),)
    });
    let tab_calls = tab_methods.iter().map(
        |FilterMethod {
             name,
             method,
             takes_guests,
         }| {
            let call = hook_call(
                *takes_guests,
                quote!(builder),
                quote_spanned!(method.span()=> #resource::#method(builder, user)),
            );
            quote_spanned!(method.span()=> #name => #call,)
        },
    );
    let ternary_calls = ternary_methods.iter().map(
        |FilterMethod {
             name,
             method,
             takes_guests,
         }| {
            let call = hook_call(
                *takes_guests,
                quote!(builder),
                quote_spanned!(method.span()=> #resource::#method(builder, user, value)),
            );
            quote_spanned!(method.span()=> #name => #call,)
        },
    );
    // `rules` returns `halogen::form::Rules`, typed by its model's columns, which the panel checks
    // at boot against the form's fields.
    let (rules, rule_columns) = match function("rules") {
        Some(rules) => {
            let name = &rules.sig.ident;
            (
                quote!(::laravel::validation::Rules::from(#resource::#name(user, record))),
                ruled_columns(model, rules),
            )
        }
        None => (
            quote!({
                let _ = (user, record);
                ::laravel::validation::Rules::new()
            }),
            Vec::new(),
        ),
    };
    // The resource's `query` narrows its model's queries to the user's scope. A relation manager's
    // records are its related resource's, whose `query` narrows them.
    let narrow = match function("query") {
        Some(query) if manager.is_some() => {
            return Err(syn::Error::new_spanned(
                &query.sig.ident,
                "a relation manager's records keep to the query scope of its related model's resource: narrow them \
                 in that resource's `query`",
            ));
        }
        Some(query) if query.sig.asyncness.is_some() => {
            return Err(syn::Error::new_spanned(
                query.sig.asyncness,
                format!(
                    "`query` builds the query rather than running it, so it isn't `async`: \
                     `fn query(query: Builder<{model_name}>, user: &User) -> Builder<{model_name}>`"
                ),
            ));
        }
        Some(function) => {
            let name = &function.sig.ident;
            hook_call(
                takes_guests(function),
                quote!(query),
                quote!(#resource::#name(query, user)),
            )
        }
        None => quote!({
            let _ = user;
            query
        }),
    };
    // Without its own lists, a resource shows Edit and Delete in each row's menu, offers Delete on
    // the selected records, View and Delete in the edit page's header, Edit in the View page's, and
    // its import and export in the list's. A relation manager shows Edit and Delete in each row,
    // nothing to select, and Create in its header.
    let lists = |name: &str, kind: &str, module: &str, generic: &str, default: TokenStream| match function(name) {
        Some(actions) if manager.is_some() && name.ends_with("_header_actions") => Err(syn::Error::new_spanned(
            &actions.sig.ident,
            format!(
                "a relation manager has no pages of its own, so it has no `{name}`: declare it in the related model's \
                 resource, or list the manager's header actions in `header_actions`"
            ),
        )),
        Some(actions) if actions.sig.asyncness.is_some() => Err(syn::Error::new_spanned(
            actions.sig.asyncness,
            format!(
                "`{name}` lists the actions rather than running them, so it isn't `async`: \
                 `fn {name}(actions: {kind}{generic}) -> {kind}{generic}`"
            ),
        )),
        Some(actions) => {
            let name = &actions.sig.ident;
            let (kind, module) = (format_ident!("{kind}"), format_ident!("{module}"));
            Ok(quote!(Self::#name(::halogen::#module::#kind::new())))
        }
        None => Ok(default),
    };
    let action_lists = match &manager {
        None => {
            let record_actions = lists(
                "record_actions",
                "Actions",
                "action",
                "<Self>",
                quote!(
                    ::halogen::action::Actions::new().group(
                        ::halogen::action::ActionGroup::new()
                            .add::<::halogen::action::EditAction>()
                            .add::<::halogen::action::DeleteAction>()
                    )
                ),
            )?;
            let toolbar_actions = lists(
                "toolbar_actions",
                "BulkActions",
                "action",
                "<Self>",
                quote!(::halogen::action::BulkActions::new().add::<::halogen::action::DeleteBulkAction>()),
            )?;
            // The list's header shows the import and the export that the resource configures, unless
            // the toolbar shows them.
            let place = |configured: bool, method: TokenStream, name: TokenStream| {
                configured.then(|| {
                    quote! {
                        let actions = match toolbar_actions.has_builtin(::halogen::schema::BuiltinActionName::#name) {
                            true => actions,
                            false => actions.#method(),
                        };
                    }
                })
            };
            let (place_import, place_export) = (
                place(import.is_some(), quote!(add_import), quote!(Import)),
                place(export.is_some(), quote!(add_export), quote!(Export)),
            );
            let index_header_actions = lists(
                "index_header_actions",
                "Actions",
                "action",
                "<Self>",
                quote!({
                    let actions = ::halogen::action::Actions::new();
                    #place_import
                    #place_export
                    actions
                }),
            )?;
            let create_header_actions = lists(
                "create_header_actions",
                "Actions",
                "action",
                "<Self>",
                quote!(::halogen::action::Actions::new()),
            )?;
            let edit_header_actions = lists(
                "edit_header_actions",
                "Actions",
                "action",
                "<Self>",
                quote!(
                    ::halogen::action::Actions::new()
                        .add::<::halogen::action::ViewAction>()
                        .add::<::halogen::action::DeleteAction>()
                ),
            )?;
            let view_header_actions = lists(
                "view_header_actions",
                "Actions",
                "action",
                "<Self>",
                quote!(::halogen::action::Actions::new().add::<::halogen::action::EditAction>()),
            )?;
            let relation_managers = match function("relation_managers") {
                Some(managers) => {
                    let name = &managers.sig.ident;
                    quote!(Self::#name(::halogen::relation_manager::RelationManagers::new()).into_vec())
                }
                None => quote!(::std::vec::Vec::new()),
            };
            let sub_navigation = match function("record_sub_navigation") {
                Some(pages) if pages.sig.asyncness.is_some() => {
                    return Err(syn::Error::new_spanned(
                        pages.sig.asyncness,
                        "`record_sub_navigation` lists the record's pages rather than computing them, so it isn't \
                         `async`: `fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>`",
                    ));
                }
                Some(pages) => {
                    let name = &pages.sig.ident;
                    quote!(Self::#name(::halogen::SubNavigation::new()).into_vec())
                }
                None => quote!(::std::vec::Vec::new()),
            };
            let widgets = |name: &str| match function(name) {
                Some(widgets) if widgets.sig.asyncness.is_some() => Err(syn::Error::new_spanned(
                    widgets.sig.asyncness,
                    format!(
                        "`{name}` lists the widgets rather than computing them, so it isn't `async`: \
                         `fn {name}(widgets: Widgets<{user_name}>) -> Widgets<{user_name}>`"
                    ),
                )),
                Some(widgets) => {
                    let name = &widgets.sig.ident;
                    Ok(quote!(Self::#name(::halogen::widgets::Widgets::new()).into_vec()))
                }
                None => Ok(quote!(::std::vec::Vec::new())),
            };
            let (header_widgets, footer_widgets) = (widgets("header_widgets")?, widgets("footer_widgets")?);
            quote! {
                let record_actions = #record_actions;
                let toolbar_actions = #toolbar_actions;
                let index_actions = #index_header_actions;
                let create_actions = #create_header_actions;
                let edit_actions = #edit_header_actions;
                let view_actions = #view_header_actions;
                // Each action shows where it can run: a record action where there is a record, an
                // action that runs on no record in a header or the toolbar, and the export and the
                // import in the list's header or its toolbar, once the resource configures them.
                for (place, actions) in [("index_header_actions", &index_actions), ("create_header_actions", &create_actions)] {
                    for name in actions.record_action_names() {
                        problems.push(::std::format!(
                            "{}'s `{place}` shows `{name}`, which runs on a record, and the page has none: show it in \
                             `record_actions`, `edit_header_actions` or `view_header_actions`",
                            ::core::stringify!(#resource),
                        ));
                    }
                }
                for name in record_actions.record_less_names() {
                    problems.push(::std::format!(
                        "{}'s `record_actions` shows `{name}`, which runs on no record: show it in a page's header \
                         actions or in `toolbar_actions`",
                        ::core::stringify!(#resource),
                    ));
                }
                for (builtin, method, configured) in [
                    (::halogen::schema::BuiltinActionName::Export, "export", export.is_some()),
                    (::halogen::schema::BuiltinActionName::Import, "import", import.is_some()),
                ] {
                    let elsewhere = [
                        ("record_actions", &record_actions),
                        ("create_header_actions", &create_actions),
                        ("edit_header_actions", &edit_actions),
                        ("view_header_actions", &view_actions),
                    ]
                    .into_iter()
                    .filter(|(_, actions)| actions.has_builtin(builtin));
                    for (place, _) in elsewhere {
                        problems.push(::std::format!(
                            "{}'s `{place}` shows the {method}, which only the list's header and the table's toolbar \
                             can show: move `add_{method}()` to `index_header_actions` or `toolbar_actions`",
                            ::core::stringify!(#resource),
                        ));
                    }
                    let placed = index_actions.has_builtin(builtin) || toolbar_actions.has_builtin(builtin);
                    if placed && !configured {
                        problems.push(::std::format!(
                            "{} shows the {method}, which it doesn't configure: add `fn {method}`",
                            ::core::stringify!(#resource),
                        ));
                    }
                    if configured && !placed {
                        problems.push(::std::format!(
                            "{}'s `fn {method}` configures the {method}, which no place shows: add `add_{method}()` to \
                             `index_header_actions` or `toolbar_actions`",
                            ::core::stringify!(#resource),
                        ));
                    }
                }
                // A relation page's manager is one of the resource's managers, which its endpoints find
                // by relation, beside the tabs'.
                let sub_navigation: ::std::vec::Vec<::halogen::SubNavigationPage<#user>> = #sub_navigation;
                problems.extend(::halogen::SubNavigationPage::problems(&sub_navigation, ::core::stringify!(#resource)));
                let mut relation_managers: ::std::vec::Vec<::halogen::relation_manager::RelationManager<#user>> =
                    #relation_managers;
                for page in sub_navigation.iter().filter_map(::halogen::SubNavigationPage::relation_manager) {
                    let name = page.manager().relationship();
                    if relation_managers.iter().any(|tab| tab.manager().relationship() == name) {
                        problems.push(::std::format!(
                            "{} shows the manager of `{name}` both as a tab of `relation_managers` and as a relation \
                             page of `record_sub_navigation`: keep one",
                            ::core::stringify!(#resource),
                        ));
                    }
                    relation_managers.push(::core::clone::Clone::clone(page));
                }
                let header_widgets = #header_widgets;
                let footer_widgets = #footer_widgets;
            }
        }
        Some(_) => {
            let record_actions = lists(
                "record_actions",
                "Actions",
                "action",
                "<Self>",
                quote!(
                    ::halogen::action::Actions::new()
                        .add::<::halogen::action::EditAction>()
                        .add::<::halogen::action::DeleteAction>()
                ),
            )?;
            let toolbar_actions = lists(
                "toolbar_actions",
                "BulkActions",
                "action",
                "<Self>",
                quote!(::halogen::action::BulkActions::new()),
            )?;
            let header_actions = lists(
                "header_actions",
                "HeaderActions",
                "relation_manager",
                "<Self>",
                quote!(::halogen::relation_manager::HeaderActions::new().add::<::halogen::action::CreateAction>()),
            )?;
            quote! {
                let record_actions = #record_actions;
                let toolbar_actions = #toolbar_actions;
                let header_actions = #header_actions;
                // A manager's rows run actions on their records, and its header runs its own.
                for name in record_actions.record_less_names() {
                    problems.push(::std::format!(
                        "{}'s `record_actions` shows `{name}`, which runs on no record: a relation manager's rows \
                         run actions on their records",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        }
    };
    // Each hook runs inside the write's transaction, and its error halts the write. A hook may be
    // `async`, to query the database.
    let hook = |name: &str, arguments: TokenStream| match function(name) {
        Some(hook) => {
            let name = &hook.sig.ident;
            let call = quote!(#resource::#name(#arguments));
            match hook.sig.asyncness {
                Some(_) => quote!(#call.await?;),
                None => quote!(#call?;),
            }
        }
        None => TokenStream::new(),
    };
    // A write hook with one argument more than `arguments` and the user takes the resource's extra
    // input before the user, as `input = ..` declares it.
    let write_hook = |name: &str, arguments: &[TokenStream]| {
        let Some(function) = function(name) else {
            return TokenStream::new();
        };
        let mut arguments = arguments.to_vec();
        if function.sig.inputs.len() == arguments.len() + 2 {
            if extra_input.is_none() {
                return syn::Error::new_spanned(
                    &function.sig.inputs,
                    format!(
                        "`{name}` takes the resource's extra input before the user, which needs \
                         `#[halogen::resource(.., input = PostInput)]`"
                    ),
                )
                .to_compile_error();
            }
            arguments.push(quote!(&extra_input));
        }
        hook(name, quote!(#(#arguments,)* user))
    };
    let take_extra_input = extra_input.as_ref().map(|input| {
        quote_spanned!(input.span()=>
            let extra_input: #input = form.take_input()?;
            let _ = &extra_input;
        )
    });
    // The extra inputs' keys are columns of the form's model too, so that its fields take them.
    let extra_input_columns = extra_input.as_ref().map(|input| {
        quote_spanned!(input.span()=>
            impl ::halogen::macro_support::InputOf<#model> for #input {}
        )
    });
    // The reason that locks the record's form, which the edit page shows and an update answers with.
    let form_locked = match function("form_locked") {
        Some(hook) => {
            let name = &hook.sig.ident;
            let call = quote!(#resource::#name(record, user));
            match hook.sig.asyncness {
                Some(_) => quote!(#call.await),
                None => call,
            }
        }
        None => quote!({
            let _ = record;
            ::core::option::Option::None
        }),
    };
    let before_create = write_hook("before_create", &[]);
    let after_create = write_hook("after_create", &[quote!(&record)]);
    let before_save = write_hook("before_save", &[quote!(&record)]);
    let after_save = write_hook("after_save", &[quote!(&record)]);
    let before_delete = hook("before_delete", quote!(&record, user));
    // The model's `delete` takes the record, so the hook sees a copy of it as it was.
    let after_delete = hook("after_delete", quote!(&deleted, user));
    let keep_deleted = (!after_delete.is_empty()).then(|| quote!(let deleted = ::core::clone::Clone::clone(&record);));
    // S-AC-27: the resource's `create_using`, `save_using` and `delete_using` write in place of the
    // model, inside the generated path, as an action's `using` does for that action alone.
    let replaced = |name: &str, arguments: TokenStream| {
        function(name).map(|write| {
            let ident = &write.sig.ident;
            let call = quote!(#resource::#ident(#arguments));
            match write.sig.asyncness {
                Some(_) => quote!(#call.await),
                None => call,
            }
        })
    };
    let create_using = replaced("create_using", quote!(data, user));
    let save_using = replaced("save_using", quote!(::core::clone::Clone::clone(&*record), data, user));
    let delete_using = replaced("delete_using", quote!(record, user));
    // A `mutate_before_*` hook changes the form's values, typed by the model, once they are valid
    // and before the model's setters take them.
    let mutate = |name: &str, arguments: &[TokenStream]| {
        let call = write_hook(name, arguments);
        (!call.is_empty()).then(|| {
            quote! {
                let mut data = form.take_data::<ResourceModel>();
                #call
                form.put_data(data);
            }
        })
    };
    let mutate_before_create = mutate("mutate_before_create", &[quote!(&mut data)]);
    let mutate_before_save = mutate("mutate_before_save", &[quote!(&mut data), quote!(&record)]);
    let mutate_before_fill = hook("mutate_before_fill", quote!(&mut data, model, user));
    let mutate_before_fill = (!mutate_before_fill.is_empty()).then(|| {
        quote! {
            if let Value::Object(values) = &mut record {
                let mut data = ::halogen::macro_support::form_data::<ResourceModel>(::core::mem::take(values));
                #mutate_before_fill
                *values = ::halogen::macro_support::form_values(data);
            }
        }
    });
    let database_transactions = match args.database_transactions {
        Some(enabled) => quote!({
            let _ = database_transactions;
            #enabled
        }),
        None => quote!(database_transactions),
    };

    let has_many = has_many_repeaters(model, form);
    // D24: the version token's column, its value, and the check of the version a save sends back.
    let version_check = !args.without_version_check;
    let version_column = match &args.version {
        Some(column) => quote_spanned!(column.span()=> {
            let column: ::laravel::model::Column<ResourceModel, _> = #column;
            ::core::option::Option::Some(::laravel::model::Column::name(&column))
        }),
        None => quote!(
            <ResourceModel as ::laravel::model::Model>::META
                .updated_at
                .map(|stamp| stamp.name)
        ),
    };
    // A version column counts the saves, so each one increments it, a replaced save's too.
    let increment_version = match &args.version {
        Some(column) => quote_spanned!(column.span()=> let update = update.increment(#column, 1);),
        None => TokenStream::new(),
    };
    let increment_saved = args.version.as_ref().map(|column| {
        quote_spanned!(column.span()=>
            record.update().increment(#column, 1).await?;
        )
    });
    let add_version = version_check.then(|| {
        quote! {
            let version = version_of(model, &record);
            if let Value::Object(record) = &mut record {
                record.insert(::std::string::String::from("version"), version);
            }
        }
    });
    let take_version = version_check.then(|| {
        quote! {
            let mut input = input;
            let version = input.remove("version");
        }
    });
    // A has-many repeater's related records change without the record, whose version column
    // stays as it was, so the token is a hash of the column's value and of the edit record, which
    // holds the related records.
    let children_in_token = (!has_many.is_empty()).then(|| {
        quote! {
            let column = column.map(|column| {
                ::halogen::macro_support::version_token(::core::option::Option::None, &Value::Array(::std::vec![column, projected.clone()]))
            });
        }
    });
    let version_fns = version_check.then(|| {
        quote! {
            /// The record's version token (D24), from its version column or `updated_at`, or else
            /// from `projected`, its edit record with the items of its has-many repeaters.
            fn version_of(model: &ResourceModel, projected: &Value) -> Value {
                let name: ::core::option::Option<&str> = #version_column;
                let column = name
                    .and_then(|name| {
                        <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                    })
                    .and_then(|column| token((column.value)(model)));
                #children_in_token
                ::halogen::macro_support::version_token(column, projected)
            }

            /// A version column's value as a token: an integer, or a time as text.
            fn token(value: ::laravel::db::Value<'_>) -> ::core::option::Option<Value> {
                use ::laravel::db::Value as Db;
                ::core::option::Option::Some(match value {
                    Db::SmallInteger(::core::option::Option::Some(value)) => value.into(),
                    Db::Integer(::core::option::Option::Some(value)) => value.into(),
                    Db::BigInteger(::core::option::Option::Some(value)) => value.into(),
                    Db::UnsignedInteger(::core::option::Option::Some(value)) => value.into(),
                    Db::Timestamp(::core::option::Option::Some(value)) => Value::String(value.to_string()),
                    Db::DateTime(::core::option::Option::Some(value)) => Value::String(value.to_string()),
                    _ => return ::core::option::Option::None,
                })
            }
        }
    });
    // An action that requires a version compares the record's own token, from its version column or
    // `updated_at`, or else from its edit record, which the row's state and the run read alike.
    let current_version = match version_check {
        true => quote! {
            /// The record's version token (D24), which an action that requires one compares.
            fn current_version(resource: &#resource, model: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                ::core::result::Result::Ok(::core::option::Option::Some(version_of(model, &edit_record(resource, model)?)))
            }
        },
        false => quote! {
            /// A resource without its version check has no version token for an action to compare.
            fn current_version(_: &#resource, _: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                ::core::result::Result::Ok(::core::option::Option::None)
            }
        },
    };
    let check_version_field = version_check.then(|| {
        quote! {
            if form.fields().any(|field| field.name() == "version") {
                problems.push(::std::format!(
                    "{} can't show a field named `version`: the edit page's record holds the record's version there. \
                     Add `without_version_check` to `{}`",
                    ::core::stringify!(#resource),
                    #attribute,
                ));
            }
        }
    });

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
        filters: relation_filters,
        ..
    } = bound_columns(model, table);
    let ShownColumns {
        columns: shown,
        relations: relation_columns,
    } = shown_columns(model, table);
    let Relations {
        keys: relation_keys,
        fns: relation_fns,
        sort_values: relation_sort_values,
        boot_checks: relation_checks,
        nullable: nullable_relations,
        texts: text_relations,
        counts,
        searches: relation_searches,
        search_keys: relation_search_keys,
    } = relations(resource, &relation_columns, &export_relations);
    let mut search_columns = table_columns.clone();
    // The global search looks in its model columns through `search_condition` too.
    let global_columns = args.global_search.iter().flat_map(|global| &global.columns);
    let global_model_columns = global_columns.filter_map(|column| match column {
        GlobalColumn::Model(column) => Some(column.clone()),
        GlobalColumn::Relation { .. } => None,
    });
    for column in ["searchable", "searchable_by"]
        .into_iter()
        .flat_map(|method| named_columns(model, table, method))
        .chain(global_model_columns)
    {
        if !search_columns.contains(&column) {
            search_columns.push(column);
        }
    }
    // A sort orders by the columns that only `sortable_by`, a default sort and a group may name,
    // whose NULL order and collation `is_nullable` and `is_text` tell too, as a cursor's boot check
    // does.
    let mut sort_columns = table_columns.clone();
    for column in [
        "sortable_by",
        "default_sort",
        "default_sort_by",
        "groups",
        "default_group",
    ]
    .into_iter()
    .flat_map(|method| named_columns(model, table, method))
    {
        if !sort_columns.contains(&column) {
            sort_columns.push(column);
        }
    }
    let search_fns = search(&relation_searches, &relation_search_keys, &search_columns);
    let engine_search = engine_search(table)?;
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
                &columns,
            ),
            None => write(quote!(create), quote!(tenant_fill(ResourceModel::create())?), &columns),
        },
        Some(Manager { relation, .. }) => write(
            quote!(create),
            quote!(tenant_fill(OwnerModel::#relation(scope.owner).create())?),
            &columns,
        ),
    };
    let update = write(quote!(update), quote!(record.update()), &columns);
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
    // The record a relationship chooses must exist, so that a bad key is a field error rather than
    // a foreign key violation or an orphan row.
    let exists = relationships.iter().map(|Relationship { key, related, .. }| {
        quote_spanned!(related.span()=>
            .field(
                ::laravel::model::Column::name(&ResourceModel::#key),
                [<::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::exists(
                    <#related as ::laravel::model::Model>::META.key,
                )],
            )
        )
    });

    // Each relationship filter offers the records of the related model's resource that the user may
    // see, labelled by the title column, and no options to the users who may see none. It reads one
    // record more than the page carries, which tells that the filter searches the rest, and none when
    // it searches them all. A filter is keyed by its relation's name, which no public laravel-rust
    // item gives, so it comes from the relation's path.
    let relation_name = |relation: &Ident| LitStr::new(&relation.unraw().to_string(), relation.span());
    let filter_relationship_options = relation_filters.iter().map(|Relationship { key, related, title }| {
        let name = relation_name(key);
        quote_spanned!(related.span()=>
            {
                let key = #name;
                let mut options = ::std::vec::Vec::new();
                // A guest's list offers no related records.
                if let ::core::option::Option::Some(user) = user
                    && table.loads_relationship_options(key)
                    && let ::core::option::Option::Some((_, resource)) = related.iter().find(|(name, _)| *name == key)
                {
                    options = ::halogen::Resource::<#user>::record_options(
                        *resource,
                        user,
                        &::halogen::macro_support::RecordOptions::new(
                            ::laravel::model::Column::name(&#related::#title),
                            ::halogen::form::OPTIONS_LIMIT + 1,
                        ),
                    )
                    .await?;
                }
                table.fill_relationship_options(&mut schema.table, key, options);
            }
        )
    });

    let relation_filter_names: Vec<LitStr> = relation_filters
        .iter()
        .map(|Relationship { key, .. }| relation_name(key))
        .collect();
    let filter_relationship_options = if relation_filters.is_empty() {
        quote!(let _ = related;)
    } else {
        quote!(#(#filter_relationship_options)*)
    };

    // A select is keyed by its foreign key column, and a filter by its relation.
    let relationship_types = relationships
        .iter()
        .map(|Relationship { key, related, .. }| {
            quote_spanned!(related.span()=>
                (::laravel::model::Column::name(&ResourceModel::#key), ::core::any::TypeId::of::<#related>())
            )
        })
        .chain(relation_filters.iter().map(|Relationship { key, related, .. }| {
            let name = relation_name(key);
            quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>()))
        }))
        .collect::<Vec<_>>();
    // A relationship filter keeps the records whose relation relates one of the chosen keys, read as
    // the related model's key, or with its empty option, relates none.
    let related_conditions = relation_filters.iter().map(|Relationship { key, related, .. }| {
        let name = relation_name(key);
        quote_spanned!(related.span()=>
            if name == #name {
                let keys: ::std::vec::Vec<<#related as ::laravel::model::Model>::Key> =
                    keys.iter().filter_map(::halogen::macro_support::decode_key).collect();
                return (!keys.is_empty()).then(|| {
                    ::laravel::model::Relation::exists_where(
                        ResourceModel::#key,
                        <#related as ::laravel::model::Model>::META.key.is_in(keys),
                    )
                });
            }
        )
    });
    // A relationship filter's empty option, and a query builder's relationship constraint, keep the
    // records whose relation relates none.
    let mut unrelated: Vec<&Ident> = relation_filters.iter().map(|Relationship { key, .. }| key).collect();
    let constrained = constraint_relations(model, table);
    for relation in &constrained {
        if !unrelated.contains(&relation) {
            unrelated.push(relation);
        }
    }
    let unrelated_conditions = unrelated.iter().map(|key| {
        let name = relation_name(key);
        quote_spanned!(key.span()=>
            if name == #name {
                return ::core::option::Option::Some(!::laravel::model::Relation::exists(ResourceModel::#key));
            }
        )
    });
    let Links {
        names: link_names,
        fns: link_fns,
        link_stored,
        check_exists,
        types: link_types,
        take: take_links,
        sync_create,
        sync_update,
        add_changes,
        link_record,
        link_theirs,
    } = links(resource, &many);
    if let (Some(_), Some(repeater)) = (&manager, has_many.first()) {
        return Err(syn::Error::new_spanned(
            &repeater.relation,
            "a relation manager's form can't repeat the related records of its own records: manage them with the \
             related model's resource",
        ));
    }
    let HasManyCode {
        names: child_names,
        fns: child_fns,
        boot_checks: child_checks,
        types: child_types,
        keys: child_keys,
        take: take_children,
        write_create: write_create_children,
        write_update: write_update_children,
        add_changes: add_child_changes,
        record: child_record,
        theirs: child_theirs,
    } = has_many_code(resource, user, &has_many);
    // A save takes the keys of the `#[belongs_to_many]` fields from its input before it writes.
    let links_mut = (!many.is_empty()).then(|| quote!(mut));
    // A save's changes and a conflict's record take those of the related records too.
    let extended_mut = (!many.is_empty() || !has_many.is_empty()).then(|| quote!(mut));
    // A Precognition request decodes the values as the write takes them, and stops before it.
    let decode_links = (!many.is_empty()).then(|| quote!(let _ = take_links(form);));
    let decoded = match columns.is_empty() && many.is_empty() {
        true => quote!(_),
        false => quote!(form),
    };

    // A relation manager's tab has no slug of its own.
    let names = Names {
        model_label: &args.model_label,
        plural_model_label: &args.plural_model_label,
        navigation_label: &args.navigation_label,
        slug: manager.is_none().then_some(&args.slug),
    };
    let model_label = model_name.to_string();
    let labels = labels(
        quote!(::halogen::macro_support::Labels::new(#model_label)),
        names,
        args.cluster.as_ref(),
    );
    // What the page does once it saves: where it goes, which a relation manager's modal doesn't
    // choose, and the toast.
    let redirect = |name: &str| match function(name) {
        Some(hook) if manager.is_some() => Err(syn::Error::new_spanned(
            &hook.sig.ident,
            format!("a relation manager saves in a modal that stays on its page, so it has no `{name}`"),
        )),
        Some(hook) => {
            let name = &hook.sig.ident;
            Ok(
                quote!(::core::option::Option::Some(::halogen::macro_support::current_url::<#user, _>(
                #resource::#name(record),
                &#labels.slug,
                false,
            )?)),
            )
        }
        None => Ok(quote!(::core::option::Option::None)),
    };
    let create_page_redirect = redirect("create_page_redirect")?;
    let edit_page_redirect = redirect("edit_page_redirect")?;
    let notification = |name: &str| match function(name) {
        Some(hook) => {
            let name = &hook.sig.ident;
            quote!(::core::option::Option::Some(#resource::#name(record)))
        }
        None => quote!(::core::option::Option::None),
    };
    let created_notification = notification("created_notification");
    let saved_notification = notification("saved_notification");
    let navigation_icon = match &args.navigation_icon {
        Some(icon) => quote_spanned!(icon.span()=> ::core::option::Option::Some::<::halogen::Icon>(#icon)),
        None => quote!(::core::option::Option::None),
    };
    let navigation_group = match &args.navigation_group {
        Some(group) => quote_spanned!(group.span()=> ::core::option::Option::Some(::halogen::HasLabel::label(&#group))),
        None => quote!(::core::option::Option::None),
    };
    let navigation_sort = match &args.navigation_sort {
        Some(sort) => quote!(::core::option::Option::Some(#sort)),
        None => quote!(::core::option::Option::None),
    };
    let should_register_navigation = args.navigation;
    for name in ["badge", "is_visible"] {
        if let (Some(function), None) = (function(name), &manager) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!(
                    "`{name}` is a relation manager's, for its tab: a resource's item in the sidebar takes \
                     `navigation_badge`"
                ),
            ));
        }
    }
    // The badge may count records, so it may be `async`; the sidebar loads it after the page.
    let navigation_badge = match function("navigation_badge") {
        Some(badge) if manager.is_some() => {
            return Err(syn::Error::new_spanned(
                &badge.sig.ident,
                "a relation manager has no item in the sidebar, so it has no badge: declare `navigation_badge` in the \
                 related model's resource",
            ));
        }
        Some(badge) => {
            let name = &badge.sig.ident;
            let call = match badge.sig.asyncness {
                Some(_) => quote!(#resource::#name(user).await),
                None => quote!(#resource::#name(user)),
            };
            quote!(::core::option::Option::Some(::std::boxed::Box::pin(async move { #call })))
        }
        None => quote!({
            let _ = user;
            ::core::option::Option::None
        }),
    };
    let record_title_attribute = match &args.record_title_attribute {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(::std::string::String::from(#name)))
        }
        None => quote!(::core::option::Option::None),
    };
    let max_content_width = match &args.max_content_width {
        Some(width) => quote_spanned!(width.span()=> ::core::option::Option::Some::<::halogen::Width>(#width)),
        None => quote!(::core::option::Option::None),
    };
    let form_actions_are_sticky = !args.without_sticky_form_actions;
    let autosave = match &args.autosave {
        Some(delay) => {
            quote_spanned!(delay.span()=> ::core::option::Option::Some(::halogen::macro_support::milliseconds(#delay)))
        }
        None => quote!(::core::option::Option::None),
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
    let context = Context {
        resource,
        model,
        user,
        labels: &labels,
        database_transactions: &database_transactions,
        navigation_icon: &navigation_icon,
        delete_using: delete_using.as_ref(),
    };
    let Mode {
        items: mode_items,
        resource_items,
        action_fields,
        construct_fields,
        table_actions_schema,
        row_states,
        form_record_actions,
        can_view,
        impl_header,
        slug,
        schema,
        table_actions_for,
        can_view_any,
        can_create,
        authorize_view_any,
        authorize_create,
        run_bulk_action,
        run_action,
        relation_managers,
        owner,
        scope,
        access,
        boot_checks,
        doctor,
        resource_methods,
        nested,
    } = match &manager {
        None => resource_mode(&args, &context, &narrow),
        Some(manager) => crate::relation_manager::mode(&args, &context, manager)?,
    };
    let TenancyCode {
        items: tenancy_items,
        boot: tenancy_boot,
        methods: tenancy_methods,
        scoped_query,
    } = tenancy(&args, resource, user, manager.is_none() && args.parent.is_none());
    let title_column = title_name(args.record_title_attribute.as_ref());
    let SoftDeleting {
        items: trash_items,
        delete: delete_write,
        ..
    } = soft_deleting(&args, &context, |_| TokenStream::new());
    let soft_deletes = args.soft_deletes.is_some();
    // A relation manager deletes its rows as the related resource deletes its records.
    let delete_write = match &manager {
        None => delete_write,
        Some(_) => quote!(related_resource().await?.delete_model(user, &record)),
    };
    let delete_record_write = match &delete_using {
        Some(call) => quote!(async move { #call }),
        None => delete_write.clone(),
    };
    // A relation manager's tab has no widgets of its own.
    let widget_methods = match &manager {
        None => quote! {
            fn header_widgets(&self) -> &[::halogen::widgets::WidgetConfiguration<#user>] {
                &self.header_widgets
            }

            fn footer_widgets(&self) -> &[::halogen::widgets::WidgetConfiguration<#user>] {
                &self.footer_widgets
            }

            fn sub_navigation(&self) -> &[::halogen::SubNavigationPage<#user>] {
                &self.sub_navigation
            }

            fn record_title(
                &self,
                record: &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
            ) -> ::laravel::Result<::std::string::String> {
                let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
                let record = to_json(record)?;
                let title = #title_column.unwrap_or(<ResourceModel as ::laravel::model::Model>::META.route_key);
                ::core::result::Result::Ok(::halogen::macro_support::option_text(&record[title]).unwrap_or_default())
            }

            fn action_modal<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                action: &'a str,
                input: ::core::option::Option<Map<String, Value>>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::ActionModal> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    // The rows' actions, or else the edit or View page's header actions.
                    let first = action.split('.').next().unwrap_or_default();
                    let actions = [&self.record_actions, &self.edit_actions, &self.view_actions]
                        .into_iter()
                        .find(|actions| actions.find(first).is_ok())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    let relationships = ::halogen::action::Relationships::new(self, related);
                    actions.modal(user, &record, &to_json(&record)?, action, input, &relationships).await
                })
            }

            fn action_upload<'a>(
                &'a self,
                user: &'a #user,
                key: ::core::option::Option<&'a str>,
                action: &'a str,
                path: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::form::FileRules> {
                ::std::boxed::Box::pin(async move {
                    let ::core::option::Option::Some(key) = key else {
                        let headers = [&self.index_actions, &self.create_actions, &self.edit_actions, &self.view_actions];
                        let found = match headers.into_iter().find_map(|actions| actions.find_record_less(action).ok()) {
                            ::core::option::Option::Some(found) => found,
                            ::core::option::Option::None => self.toolbar_actions.find_record_less(action)?,
                        };
                        return found.upload_rules(user, path).await;
                    };
                    let scope = self.current_scope();
                    // As a run finds it: the rows' actions, or else the edit or View page's header actions.
                    let first = action.split('.').next().unwrap_or_default();
                    let actions = [&self.record_actions, &self.edit_actions, &self.view_actions]
                        .into_iter()
                        .find(|actions| actions.find(first).is_ok())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    actions.upload(user, &record, action, path).await
                })
            }

            fn page_header_for<'a>(
                &'a self,
                user: &'a #user,
                page: ::halogen::macro_support::RecordLessPage,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::PageHeader> {
                ::std::boxed::Box::pin(async move {
                    let actions = match page {
                        ::halogen::macro_support::RecordLessPage::Index => &self.index_actions,
                        ::halogen::macro_support::RecordLessPage::Create => &self.create_actions,
                    };
                    let mut states = actions.record_less_states(user).await?;
                    // The list's states hold its toolbar's too, which run on no record.
                    if page == ::halogen::macro_support::RecordLessPage::Index {
                        states.extend(self.toolbar_actions.record_less_states(user).await?);
                    }
                    // The export and the import show to the users whom the policy lets use them.
                    for (ability, name) in [
                        (::halogen::ResourceAbility::Export, ::halogen::schema::BuiltinActionName::Export),
                        (::halogen::ResourceAbility::Import, ::halogen::schema::BuiltinActionName::Import),
                    ] {
                        if states.contains_key(name.as_str()) && !::halogen::Resource::<#user>::can(self, user, ability).await? {
                            states.remove(name.as_str());
                        }
                    }
                    ::core::result::Result::Ok(::halogen::macro_support::PageHeader {
                        actions: actions.to_schema_for(user).await?,
                        states,
                    })
                })
            }

            fn page_headers(&self) -> ::halogen::macro_support::PageHeaders {
                ::halogen::macro_support::PageHeaders {
                    index: self.index_actions.to_schema(),
                    create: self.create_actions.to_schema(),
                    edit: self.edit_actions.to_schema(),
                    view: self.view_actions.to_schema(),
                }
            }

            fn run_record_less_action<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
                input: Map<String, Value>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ActionResult> {
                ::std::boxed::Box::pin(async move {
                    let headers = [&self.index_actions, &self.create_actions, &self.edit_actions, &self.view_actions];
                    let action = match headers.into_iter().find_map(|actions| actions.find_record_less(action).ok()) {
                        ::core::option::Option::Some(action) => action,
                        ::core::option::Option::None => self.toolbar_actions.find_record_less(action)?,
                    };
                    let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), action.name());
                    trace.authorize(action.authorize(user)).await?;
                    action.throttle(user, &self.labels.slug).await?;
                    let relationships = ::halogen::action::Relationships::new(self, related).for_action(action.name());
                    trace.write(action.run(user, input, &relationships)).await
                })
            }
        },
        // A manager's rows open their modals on the related records that it reaches, as a resource's
        // rows do on its own; a host action that changes the record needs the related policy's
        // `update` on it too.
        Some(_) => quote! {
            fn action_modal<'a>(
                &'a self,
                user: &'a #user,
                key: &'a str,
                action: &'a str,
                input: ::core::option::Option<Map<String, Value>>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::ActionModal> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let first = action.split('.').next().unwrap_or_default();
                    let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), first);
                    let record = trace.query(find(user, key, scope)).await?;
                    if ::halogen::relation_manager::needs_update(first) {
                        allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    }
                    let relationships = ::halogen::action::Relationships::new(self, related);
                    self.record_actions.modal(user, &record, &to_json(&record)?, action, input, &relationships).await
                })
            }
        },
    };

    let construct_fields = quote!(#construct_fields infolist, export, import, problems,);
    let projection = if *without_projection {
        Projection::whole(&construct_fields)
    } else {
        Projection::rows(
            &args,
            resource,
            &shown,
            &relation_columns,
            &columns,
            &many
                .iter()
                .map(|many| &many.relation)
                .chain(has_many.iter().map(|repeater| &repeater.relation))
                .collect::<Vec<_>>(),
            &construct_fields,
        )?
    };
    let Projection {
        rows: row_structs,
        row_impls,
        attributes_fields,
        construct,
        index_row,
        index_names,
        index_row_of,
        edit_record_of,
    } = projection;

    // A save that sends a version always runs in a transaction, even with the panel's transactions
    // off, since the row's lock lasts only until the transaction ends: without one, two saves from
    // the same version could both pass the check.
    let update_transactions = if version_check {
        quote!(#database_transactions || version.is_some())
    } else {
        database_transactions.clone()
    };
    // A form that `form_locked` locks is checked again on the row locked in the update's
    // transaction, so that a write that locks it, such as an issue's send, can't come between.
    let has_form_locked = function("form_locked").is_some();
    // A save that links records through a `#[belongs_to_many]` field, or writes those of a has-many
    // repeater, always runs in a transaction too, so that a sync or a related record that fails
    // rolls the whole write back. An update with a tree does as well, since the locks of its check
    // that the record doesn't nest under itself last only until the transaction ends.
    let update_transactions = match has_tree {
        true => quote!({
            let _ = #update_transactions;
            true
        }),
        false => update_transactions,
    };
    let (store_transactions, update_transactions) = if many.is_empty() && has_many.is_empty() {
        let update_transactions = match has_form_locked {
            true => quote!({
                let _ = #update_transactions;
                true
            }),
            false => update_transactions,
        };
        (database_transactions.clone(), update_transactions)
    } else {
        (
            quote!({
                let _ = #database_transactions;
                true
            }),
            quote!({
                let _ = #update_transactions;
                true
            }),
        )
    };
    // The keys of the related records that an update's version check saw and locked, which its
    // has-many repeaters' items pair with.
    let declare_checked = match (has_many.is_empty(), version_check) {
        (true, _) => TokenStream::new(),
        (false, true) => quote!(let mut checked_children = ::core::option::Option::None;),
        (false, false) => quote!(let checked_children = ::core::option::Option::None;),
    };
    // Inside the write's transaction, the row stays locked until it ends, so that no other save
    // comes between the checks and the write. The locked row is authorized again, since a save that
    // came first may have taken it out of the user's reach.
    let lock_record = quote! {
        record = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
        trace.authorize(allows(scope, user, &record, ::halogen::RecordAbility::Update)).await?.authorize()?;
    };
    let check_form_locked = has_form_locked.then(|| {
        quote! {
            #lock_record
            if let ::core::option::Option::Some(reason) = form_locked(&record, user).await {
                return ::core::result::Result::Err(::laravel::abort_with(409, reason));
            }
        }
    });
    let lock_versioned = (!has_form_locked).then(|| lock_record.clone());
    let check_version = version_check.then(|| {
        quote! {
            if let ::core::option::Option::Some(version) = &version {
                #lock_versioned
                let #extended_mut theirs = edit_record(self, &record)?;
                #child_theirs
                let current = version_of(&record, &theirs);
                if current != *version {
                    #link_theirs
                    let Value::Object(theirs) = theirs else {
                        return ::core::result::Result::Err(::laravel::abort(500));
                    };
                    return ::core::result::Result::Ok(::halogen::macro_support::Update::Conflict(::halogen::schema::Conflict {
                        theirs,
                        version: current,
                    }));
                }
            }
        }
    });

    // The type that implements `Resource`: a relation manager's is bound to its owner record.
    let write_target = match &manager {
        None => quote!(#resource),
        Some(_) => quote!(Bound<'_>),
    };
    let export_action = match &export {
        Some(name) => quote!(::core::option::Option::Some(Self::#name(
            ::halogen::export::ExportAction::with_relation_keys([#(#relation_keys),*])
        ))),
        None => quote!(::core::option::Option::None),
    };
    let import_action = match &import {
        Some(name) => quote!(::core::option::Option::Some(Self::#name(::halogen::import::ImportAction::new()))),
        None => quote!(::core::option::Option::None),
    };
    // A notification of a queue batch's callback, sent to a user who receives the panel's database
    // notifications. The panel's export and import ask for them before they dispatch the batch, and a
    // queued action's run checks it, so a user who doesn't receive them never gets here.
    let notify = quote! {
        struct Notifies<'a, T>(&'a T);

        trait Sends {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()>;
        }

        impl<T: ::laravel::notification::Receives<::halogen::Database> + Sync> Sends for Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Ok(())
            }

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()> {
                notification.send_to_database(self.0).await
            }
        }

        trait CannotSend {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()>;
        }

        impl<T> CannotSend for &Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Err(::laravel::Error::msg(
                    "the panel's user doesn't receive database notifications: add `#[halogen::database_notification]`",
                ))
            }

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()> {
                let _ = notification;
                self.can_send()
            }
        }
    };
    let notify = manager.is_none().then_some(notify);
    // The jobs of the resource's queued actions (P39): a job for each chunk of a run's records, and
    // the batch's callback, which notifies the user who ran the action.
    let queued_job = format_ident!("{resource}QueuedRun");
    let queued_finished = format_ident!("{resource}QueuedRunFinished");
    let queued_items = manager.is_none().then(|| {
        quote! {
            impl ::halogen::action::QueuedActions for #resource {
                type Job = #queued_job;
                type Finished = #queued_finished;
            }

            /// A job of a queued action's run, on one chunk of its records.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #queued_job {
                user: #user,
                run: ::halogen::action::QueuedRun,
                chunk: u64,
            }

            #[::laravel::queue::job]
            impl #queued_job {
                async fn handle(self) -> ::laravel::Result<()> {
                    ::halogen::macro_support::run_chunk(&self.user, &self.run, self.chunk).await
                }
            }

            /// The callback of a queued action's batch, which notifies the user who ran the action of
            /// what it did, once every job has run or the run was cancelled.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #queued_finished {
                user: #user,
                run: ::halogen::action::QueuedRun,
            }

            #[::laravel::queue::callback]
            impl #queued_finished {
                async fn finally(self, batch: &::laravel::queue::Batch) -> ::laravel::Result<()> {
                    let notification = ::halogen::macro_support::finish_run(&self.user, &self.run, batch).await?;
                    (&Notifies(&self.user)).send(notification).await
                }
            }
        }
    });
    let queue_method = manager.is_none().then(|| {
        quote! {
            fn queue_run<'a>(
                &'a self,
                user: &'a #user,
                run: ::halogen::action::QueuedRun,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    (&Notifies(user)).can_send()?;
                    let run = match run.kind() {
                        ::halogen::action::QueuedKind::Bulk => self.toolbar_actions.find(run.action())?.plan(run),
                        ::halogen::action::QueuedKind::Record { .. } => run,
                    };
                    let jobs: ::std::vec::Vec<#queued_job> = (0..run.chunks())
                        .map(|chunk| #queued_job {
                            user: ::core::clone::Clone::clone(user),
                            run: run.chunk(chunk),
                            chunk,
                        })
                        .collect();
                    // A job that fails leaves the others to run: the notification counts its records
                    // as not run.
                    let batch = ::laravel::queue::batch(jobs)
                        .name(run.batch_name())
                        .allow_failures()
                        .finally(#queued_finished {
                            user: ::core::clone::Clone::clone(user),
                            run: ::core::clone::Clone::clone(&run),
                        })
                        .await?;
                    ::halogen::macro_support::follow_run(user, &run, batch).await
                })
            }
        }
    });
    // The columns that an import looks a record up by: its own form's, to update a record, and a
    // related resource's, for a relationship column.
    let mut lookup_columns = columns.clone();
    for column in &table_columns {
        if !lookup_columns.contains(column) {
            lookup_columns.push(column.clone());
        }
    }
    let export_chunk = format_ident!("{resource}ExportChunk");
    let export_finished = format_ident!("{resource}ExportFinished");
    let export_items = export.as_ref().map(|_| {
        quote! {
            /// The pages of the records whose keys are `keys`, in that order, among `matching`'s:
            /// those of a queued export's job, which its plan froze. A record that left `matching`
            /// since, as one deleted, out of the user's scope or of the export's filters now, is left
            /// out.
            fn frozen_pages(
                matching: ::laravel::db::Builder<ResourceModel>,
                keys: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key>,
                shown: ::std::vec::Vec<::std::string::String>,
                slug: ::std::string::String,
            ) -> ::laravel::stream::BoxStream<'static, ::laravel::Result<::std::vec::Vec<ResourceModel>>> {
                ::std::boxed::Box::pin(::laravel::stream::try_stream! {
                    let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                    let key = <ResourceModel as ::laravel::model::Model>::META.key;
                    for wanted in keys.chunks(::halogen::export::CHUNK_SIZE as usize) {
                        let builder = eager(::core::clone::Clone::clone(&matching), &shown).filter(key.is_in(wanted.to_vec()));
                        let found: ::std::vec::Vec<ResourceModel> =
                            ::halogen::macro_support::Trace::new(&slug, "export").query(builder.get()).await?;
                        let mut by_key = ::std::collections::HashMap::with_capacity(found.len());
                        for model in found {
                            by_key.insert(key_value(&model)?.to_string(), model);
                        }
                        let mut page = ::std::vec::Vec::with_capacity(by_key.len());
                        for wanted in wanted {
                            if let ::core::option::Option::Some(model) = by_key.remove(&::halogen::json::to_value(wanted)?.to_string()) {
                                page.push(model);
                            }
                        }
                        yield page;
                    }
                })
            }

            impl ::halogen::export::ExportJobs for #resource {
                type Chunk = #export_chunk;
                type Finished = #export_finished;
            }

            /// A job of a queued export, which writes the rows of one range of the records.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_chunk {
                user: #user,
                export: ::halogen::export::QueuedExport,
                chunk: u64,
            }

            #[::laravel::queue::job]
            impl #export_chunk {
                async fn handle(self) -> ::laravel::Result<()> {
                    #resource::new().export_chunk(&self.user, &self.export, self.chunk).await
                }
            }

            /// The callback of a queued export's batch, which writes the file and notifies the user who
            /// asked for it, and once every job has run, deletes the jobs' parts.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_finished {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::callback]
            impl #export_finished {
                async fn then(self) -> ::laravel::Result<()> {
                    let notification = self.export.finish::<#user>().await?;
                    (&Notifies(&self.user)).send(notification).await
                }

                async fn catch(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    let notification = self.export.fail::<#user>().await?;
                    (&Notifies(&self.user)).send(notification).await
                }

                async fn finally(self) -> ::laravel::Result<()> {
                    self.export.clean_up().await
                }
            }

            impl #resource {
                /// `export` with its records frozen: their keys, in the list's order, which one query
                /// reads, split into ranges of `RANGE_ROWS`, one for each job.
                async fn plan_export(
                    &self,
                    user: &#user,
                    export: ::halogen::export::QueuedExport,
                ) -> ::laravel::Result<::halogen::export::QueuedExport> {
                    let scope = self.current_scope();
                    let table = self.table.visible_to(::core::option::Option::Some(user)).await?;
                    let mut request = ::core::clone::Clone::clone(export.request());
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let sort = Sort::of(&table, &request.query)?;
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let key = qualified(<ResourceModel as ::laravel::model::Model>::META.key.name());
                    let keys = in_order(matching, &sort)
                        .select_column(key)
                        .cursor::<<ResourceModel as ::laravel::model::Model>::Key>();
                    export.freeze(keys).await
                }

                /// Writes the rows of the queued export's job `chunk`, the records of its range, once
                /// the panel's access rule and the policy's export ability still let `user` in, with
                /// the columns they see.
                async fn export_chunk(
                    &self,
                    user: &#user,
                    export: &::halogen::export::QueuedExport,
                    chunk: u64,
                ) -> ::laravel::Result<()> {
                    export.authorize(user).await?;
                    let ::core::option::Option::Some(action) = &self.export else {
                        return ::core::result::Result::Err(::laravel::abort(404));
                    };
                    let scope = self.current_scope();
                    let slug = ::halogen::Resource::<#user>::slug(self);
                    let trace = ::halogen::macro_support::Trace::new(slug, "export");
                    trace
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let table = self.table.visible_to(::core::option::Option::Some(user)).await?;
                    let sheet = export.sheet(action.sheet(&table))?;
                    let shown: ::std::vec::Vec<::std::string::String> =
                        sheet.names().into_iter().map(::std::string::String::from).collect();
                    let mut request = ::core::clone::Clone::clone(export.request());
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let pages = frozen_pages(
                        matching,
                        export.keys(chunk).await?,
                        ::core::clone::Clone::clone(&shown),
                        ::std::string::String::from(slug),
                    );
                    export
                        .write_part(chunk, sheet, pages, move |model: &ResourceModel| {
                            let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                            let mut record = to_json(model)?;
                            if let Value::Object(attributes) = &mut record {
                                attributes.extend(relation_values(model, &shown)?);
                            }
                            ::core::result::Result::Ok(record)
                        })
                        .await
                }

                /// The records that `request` exports: those that its query's search, filters and
                /// tab select, or of those, the selected ones.
                async fn exported(
                    &self,
                    table: &::halogen::table::Table<#model>,
                    request: &::halogen::export::ExportRequest,
                    user: &#user,
                    scope: Scope<'_>,
                ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                    let (matching, _) = filtered(table, &request.query, user, scope).await?;
                    let ::core::option::Option::Some(keys) = &request.keys else {
                        return ::core::result::Result::Ok(without_keys(matching, &request.except, self.table.selection_limit()));
                    };
                    let keys = Value::from(::core::clone::Clone::clone(keys));
                    let wanted: ::std::vec::Vec<RouteKey> =
                        ::halogen::macro_support::selected_keys(::core::option::Option::Some(keys), self.table.selection_limit())?;
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    ::core::result::Result::Ok(matching.filter(column(route_key_name).is_in(wanted)))
                }
            }
        }
    });
    let export_method = export.as_ref().map(|_| {
        quote! {
            fn export<'a>(
                &'a self,
                user: &'a #user,
                request: ::halogen::export::ExportRequest,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::export::Export>> {
                ::std::boxed::Box::pin(async move {
                    let ::core::option::Option::Some(action) = &self.export else {
                        return ::core::result::Result::Ok(::core::option::Option::None);
                    };
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "export");
                    trace
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let table = self.table.visible_to(::core::option::Option::Some(user)).await?;
                    let (sheet, format) = action.choose::<#user>(&table, &request).await?;
                    let mut request = request;
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let shown = sheet.names();
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let query = &request.query;
                    let rows = trace.query(::core::clone::Clone::clone(&matching).count()).await?;
                    // Pages rather than a cursor, which reads no relation and holds its connection
                    // until it ends, so that the relation columns load with each page; each after the
                    // last record of the one before it, rather than at an offset that reads every
                    // record before it again.
                    let names = shown.iter().map(|name| ::std::string::String::from(*name)).collect();
                    let slug = ::std::string::String::from(::halogen::Resource::<#user>::slug(self));
                    let pages = keyset_pages(matching, Sort::of(&table, query)?, names, slug);
                    let export = action.prepare((sheet, format), rows, request, pages, move |model: &ResourceModel| {
                        let mut record = to_json(model)?;
                        if let Value::Object(attributes) = &mut record {
                            attributes.extend(relation_values(model, &shown)?);
                        }
                        ::core::result::Result::Ok(record)
                    });
                    ::core::result::Result::Ok(::core::option::Option::Some(export))
                })
            }

            fn export_file_disk(&self) -> ::core::option::Option<&str> {
                self.export.as_ref().and_then(::halogen::export::ExportAction::file_disk_name)
            }

            fn has_queued_export(&self) -> bool {
                self.export.as_ref().is_some_and(::halogen::export::ExportAction::may_queue)
            }

            fn queue_export<'a>(
                &'a self,
                user: &'a #user,
                export: ::halogen::export::QueuedExport,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let export = self.plan_export(user, export).await?;
                    let jobs: ::std::vec::Vec<#export_chunk> = (0..export.chunks())
                        .map(|chunk| #export_chunk {
                            user: ::core::clone::Clone::clone(user),
                            export: ::core::clone::Clone::clone(&export),
                            chunk,
                        })
                        .collect();
                    let finished = || #export_finished {
                        user: ::core::clone::Clone::clone(user),
                        export: ::core::clone::Clone::clone(&export),
                    };
                    ::laravel::queue::batch(jobs)
                        .name(export.batch_name())
                        .then(finished())
                        .catch(finished())
                        .finally(finished())
                        .await?;
                    ::core::result::Result::Ok(())
                })
            }
        }
    });
    let share_views_method = manager.is_none().then(|| crate::saved_view::share_views_method(user));
    let revoke_ai_access_method = manager
        .is_none()
        .then(|| crate::access_token::revoke_ai_access_method(user));
    let activity_methods = manager
        .is_none()
        .then(|| crate::activity_log::resource_methods(user, args.without_activity_log));
    let discussion_methods = (manager.is_none() && args.discussions).then(|| crate::discussion::resource_methods(user));
    let ability_method = (export.is_some() || import.is_some()).then(|| {
        quote! {
            fn can<'a>(
                &'a self,
                user: &'a #user,
                ability: ::halogen::ResourceAbility,
            ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
                ::std::boxed::Box::pin(async move {
                    let is_offered = match ability {
                        ::halogen::ResourceAbility::Export => self.export.is_some(),
                        ::halogen::ResourceAbility::Import => self.import.is_some(),
                    };
                    let is_update_only = self.import.as_ref().is_some_and(::halogen::import::ImportAction::is_update_only);
                    ::core::result::Result::Ok(is_offered && resource_access(user, ability, is_update_only).await?.allowed())
                })
            }
        }
    });
    let ImportCode {
        items: import_items,
        methods: import_methods,
    } = match &import {
        Some(_) => crate::import::import_code(resource, user),
        None => ImportCode {
            items: TokenStream::new(),
            methods: TokenStream::new(),
        },
    };
    let GlobalSearchCode {
        items: global_search_items,
        methods: global_search_methods,
    } = global_search(&args, resource, &block.items, manager.is_some())?;

    // A nested resource is neither simple nor in a cluster, which `Args::parse` refuses.
    let is_simple = args.simple.then(|| {
        quote! {
            fn is_simple(&self) -> bool {
                true
            }
        }
    });
    let cluster = args.cluster.as_ref().map(|cluster| {
        quote_spanned! {cluster.span()=>
            fn cluster(&self) -> ::core::option::Option<::halogen::cluster::ClusterInfo> {
                ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>())
            }
        }
    });
    let simple_and_cluster = quote!(#is_simple #cluster);

    // The `Resource` impl and the writes, which a nested resource emits again for the resource bound to
    // a parent record.
    let resource_impl = |impl_header: &TokenStream, slug: &TokenStream, schema: &TokenStream, methods: &TokenStream| {
        quote! {
            #impl_header {
                fn slug(&self) -> &str {
                    #slug
                }

                #methods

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

                fn schema(&self) -> ::halogen::schema::Resource {
                    #schema
                }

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

                #ability_method
                #share_views_method
                #revoke_ai_access_method
                #activity_methods
                #discussion_methods
                #export_method
                #queue_method

                #import_methods
                #global_search_methods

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
    };
    let write_impl = |write_target: &TokenStream| {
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
                        let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), action);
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
                                .store_files(&self.form, ::halogen::Resource::<#user>::slug(self), ::core::option::Option::None, ::core::option::Option::None)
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
                                resource: ::std::string::String::from(::halogen::Resource::<#user>::slug(self)),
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
                        let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), action);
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
                                .store_files(&self.form, ::halogen::Resource::<#user>::slug(self), ::core::option::Option::Some(&stored), ::core::option::Option::Some(&key_value(&record)?))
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
                                    resource: ::std::string::String::from(::halogen::Resource::<#user>::slug(self)),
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
    };
    let mut resource_impls = resource_impl(&impl_header, &slug, &schema, &resource_methods);
    let mut write_impls = write_impl(&write_target);
    if let Some(nested) = &nested {
        resource_impls.extend(resource_impl(
            &nested.impl_header,
            &nested.slug,
            &nested.schema,
            &nested.methods,
        ));
        write_impls.extend(write_impl(&nested.write_target));
    }

    Ok(quote! {
        #is_model

        #block

        pub struct #resource {
            form: ::halogen::form::Form<#model>,
            infolist: ::core::option::Option<::halogen::entries::Infolist<#model>>,
            table: ::halogen::table::Table<#model>,
            export: ::core::option::Option<::halogen::export::ExportAction<#model>>,
            import: ::core::option::Option<::halogen::import::ImportAction<#model>>,
            labels: ::halogen::macro_support::Labels,
            /// What `new` found wrong with the resource, which the panel reports at boot.
            problems: ::std::vec::Vec<::std::string::String>,
            #action_fields
            #attributes_fields
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }

        #row_structs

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

            #tenancy_items

            impl #resource {
                #resource_items
                #scoped_query

                /// Builds the form and table, and notes what keeps the resource from booting, which
                /// the panel reports: a form field whose column isn't written as `Model::field`,
                /// because the resource couldn't save it, a unique field whose column can't be
                /// looked up, a create that could leave a required column without a value (see
                /// `Form::check`), a cursor-paginated table that can be sorted by a nullable
                /// column, which a cursor can't hold, and the like.
                pub fn new() -> Self {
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
                        if field.is_unique() && unique_rule(field.name()).is_none() {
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
                    let table = Self::table(::halogen::table::Table::with_relation_keys([#(#relation_keys),*]));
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
                        ("search", "Table::search_using", &[#(#search_names),*], table.search_method().into_iter().collect()),
                        ("sort", "Sort::using", &[#(#sort_names),*], table.sort_methods()),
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
                    if table.searches_with() == ::halogen::table::SearchMode::Engine && !SEARCHES_ENGINE {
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
                                 Remove `Sort::using({method:?}, ..)` or `{paging}`",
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

            #write_impls

            #mode_items

            #row_impls

            #notify

            #export_items
            #queued_items

            #import_items

            #global_search_items

            /// The schema of the resource's pages, with every field, column and action.
            fn resource_schema(resource: &#resource) -> ::halogen::schema::Resource {
                ::halogen::schema::Resource {
                    v: ::halogen::schema::Version,
                    slug: resource.labels.slug.clone(),
                    model_label: resource.labels.model_label.clone(),
                    plural_model_label: resource.labels.plural_model_label.clone(),
                    navigation_label: resource.labels.navigation_label.clone(),
                    record_route_key_name: <ResourceModel as ::laravel::model::Model>::META.route_key.into(),
                    record_title_attribute: #record_title_attribute,
                    form: resource.form.to_schema(),
                    infolist: resource.infolist.as_ref().map(::halogen::entries::Infolist::to_schema),
                    table: ::halogen::schema::Table {
                        #table_actions_schema
                        importer: resource.import.as_ref().map(|import| import.to_schema(&resource.form)),
                        exporter: resource.export.as_ref().map(|export| export.to_schema(&resource.table)),
                        ..::halogen::macro_support::resource_table(&resource.table, #title_column)
                    },
                    max_content_width: #max_content_width,
                    form_actions_are_sticky: #form_actions_are_sticky,
                    autosave: #autosave,
                    breadcrumbs: ::std::vec::Vec::new(),
                }
            }

            /// Decodes a field's input into the column's type, which the column tells, so that the
            /// macro never writes a type.
            /// The JSON of `value`, as the create page's URL sends it for the form's field `name`, when
            /// it is a value of the field's column.
            fn fill_value(name: &str, value: Value) -> ::core::option::Option<Value> {
                #(
                    if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                        return ::halogen::macro_support::query_value(ResourceModel::#columns, value);
                    }
                )*
                let _ = (name, value);
                ::core::option::Option::None
            }

            fn take<T: ::halogen::form::FormValue>(
                form: &mut ::halogen::macro_support::FormInput,
                column: ::laravel::model::Column<ResourceModel, T>,
            ) -> ::core::option::Option<T::Input> {
                form.take::<T>(column.name())
            }

            /// Hands `builder` back typed through `column`, whose setter is called on it next. A
            /// column that doesn't resolve, such as `Post::titel`, leaves the type unknown, so that
            /// the setter named after it is no error of its own beside the column's.
            fn through<C: Through<B>, B>(column: &C, builder: B) -> C::Builder {
                let _ = column;
                C::through(builder)
            }

            trait Through<B> {
                type Builder;

                fn through(builder: B) -> Self::Builder;
            }

            impl<N, T, B> Through<B> for ::laravel::model::Column<N, T> {
                type Builder = B;

                fn through(builder: B) -> B {
                    builder
                }
            }

            /// The records of the user's scope that a table's search and filters match, as the
            /// table's search mode matches them, and whether a search engine found more records than
            /// it reads. The table is the one the user sees, whose search and filters leave out the
            /// columns withheld from them.
            async fn filtered<'u>(
                table: &::halogen::table::Table<ResourceModel>,
                query: &::halogen::macro_support::TableQuery,
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                scope: Scope<'_>,
            ) -> ::laravel::Result<(::laravel::db::Builder<ResourceModel>, bool)> {
                use ::halogen::table::SearchMode;
                let user = user.into();
                let mut builder = scoped(user, scope);
                let mut capped = false;
                if let ::core::option::Option::Some(search) = &query.search {
                    let searchable = table.searchable_columns();
                    builder = match (table.search_method(), table.searches_with()) {
                        (::core::option::Option::Some(method), _) => {
                            let builder = search_method(builder, method, user, search);
                            searched(builder, table, &searchable, search, SearchMode::Contains).await?
                        }
                        (::core::option::Option::None, SearchMode::Engine) => {
                            let (searched, over) = engine_searched(builder, table, search).await?;
                            capped = over;
                            searched
                        }
                        (::core::option::Option::None, SearchMode::FullText) => {
                            full_text_searched(builder, table, &searchable, search).await?
                        }
                        (::core::option::Option::None, mode) => searched(builder, table, &searchable, search, mode).await?,
                    };
                }
                // A column's own search matches the text that it contains, through a trigram index
                // in `Trigram` mode.
                let mode = match table.searches_with() {
                    SearchMode::Trigram => SearchMode::Trigram,
                    _ => SearchMode::Contains,
                };
                for (columns, search) in table.individual_searches(query) {
                    builder = searched(builder, table, &columns, search, mode).await?;
                }
                let mut trashed = ::core::option::Option::None;
                for constraint in table.constraints(&query.filters) {
                    builder = match constraint {
                        ::halogen::table::Constraint::Query(name, value) => query_filter(builder, name, &value, user),
                        ::halogen::table::Constraint::TabQuery(name) => tab_method(builder, name, user),
                        ::halogen::table::Constraint::TernaryQuery(name, value) => {
                            ternary_method(builder, name, user, value)
                        }
                        ::halogen::table::Constraint::Trashed(which) => {
                            trashed = ::core::option::Option::Some(which);
                            builder
                        }
                        constraint => match condition(constraint) {
                            ::core::option::Option::Some(condition) => builder.filter(condition),
                            ::core::option::Option::None => builder,
                        },
                    };
                }
                ::core::result::Result::Ok((trashed_scope(builder, trashed), capped))
            }

            /// `builder`'s records that match each term of `search` in one of `columns`, in `mode`.
            async fn searched(
                mut builder: ::laravel::db::Builder<ResourceModel>,
                table: &::halogen::table::Table<ResourceModel>,
                columns: &[&str],
                search: &str,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                if columns.is_empty() {
                    return ::core::result::Result::Ok(builder);
                }
                for term in table.search_terms(search) {
                    let mut conditions = ::std::vec::Vec::new();
                    for name in columns {
                        conditions.extend(search_condition(name, &term, table.is_search_folded(name), mode).await?);
                    }
                    builder = builder.filter(::laravel::db::any(conditions));
                }
                ::core::result::Result::Ok(builder)
            }

            /// `builder`'s records whose folded text `columns` hold every word of `search` in their
            /// full-text index, or that match each term in another of `columns`: a relationship's,
            /// a value's such as the key's, or a text column that the search doesn't fold.
            async fn full_text_searched(
                builder: ::laravel::db::Builder<ResourceModel>,
                table: &::halogen::table::Table<ResourceModel>,
                columns: &[&str],
                search: &str,
            ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                use ::halogen::table::SearchMode;
                let terms = table.search_terms(search);
                if columns.is_empty() || terms.is_empty() {
                    return ::core::result::Result::Ok(builder);
                }
                let (texts, others): (::std::vec::Vec<&str>, ::std::vec::Vec<&str>) =
                    columns.iter().partition(|name| is_text_column(name) && table.is_search_folded(name));
                let mut branches: ::std::vec::Vec<::laravel::db::Condition> = full_text_match(table, &texts, &terms)?.into_iter().collect();
                if !others.is_empty() {
                    let mut each_term = ::std::vec::Vec::new();
                    for term in &terms {
                        let mut conditions = ::std::vec::Vec::new();
                        for name in &others {
                            conditions.extend(search_condition(name, term, table.is_search_folded(name), SearchMode::Contains).await?);
                        }
                        each_term.push(::laravel::db::any(conditions));
                    }
                    branches.push(::laravel::db::all(each_term));
                }
                ::core::result::Result::Ok(builder.filter(::laravel::db::any(branches)))
            }

            /// The condition that the text `columns` hold every one of `terms` in their full-text
            /// index: `db::search` on Postgres, MySQL and MariaDB, and on SQLite, which it doesn't
            /// run on (U30), the FTS5 table whose rows are the model's by key, filtered to `columns`,
            /// so that a column of the index withheld from the user matches nothing. `None` when
            /// there is no column or no word to look for.
            fn full_text_match(
                table: &::halogen::table::Table<ResourceModel>,
                columns: &[&str],
                terms: &[::std::string::String],
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                use ::laravel::db::{Driver, raw, AssertSqlSafe};
                if columns.is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let connection = connection()?;
                let driver = connection.driver();
                if driver != Driver::Sqlite {
                    return ::core::result::Result::Ok(full_text_search(table, columns, terms, driver).map(::core::convert::Into::into));
                }
                let words = ::halogen::macro_support::fts5_query(columns, terms);
                if words.is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let fts = quote(driver, &::halogen::macro_support::fts_table(meta.table));
                let words = connection.escape(words.as_str())?;
                let key = quote(driver, &qualified(meta.key.name()));
                let matches = raw!(AssertSqlSafe(::std::format!(
                    "{key} in (select rowid from {fts} where {fts} match {})",
                    words.as_str(),
                )));
                ::core::result::Result::Ok(::core::option::Option::Some(matches.into()))
            }

            /// The `db::search` of `terms` in the text `columns` on Postgres, MySQL and MariaDB, in
            /// the table's text search configuration on Postgres. `None` on SQLite, and when MySQL's
            /// index holds none of the words.
            fn full_text_search(
                table: &::halogen::table::Table<ResourceModel>,
                columns: &[&str],
                terms: &[::std::string::String],
                driver: ::laravel::db::Driver,
            ) -> ::core::option::Option<::laravel::db::Search> {
                let columns = columns.iter().map(|name| qualified(name));
                match driver {
                    ::laravel::db::Driver::Postgres => {
                        let words = ::halogen::macro_support::postgres_full_text_query(terms);
                        let search = ::laravel::db::search(columns, words).websearch();
                        ::core::option::Option::Some(match table.full_text_language() {
                            ::core::option::Option::Some(language) => search.language(language),
                            ::core::option::Option::None => search,
                        })
                    }
                    ::laravel::db::Driver::MySql | ::laravel::db::Driver::MariaDb => {
                        let words = ::halogen::macro_support::mysql_full_text_query(terms);
                        (!words.is_empty()).then(|| ::laravel::db::search(columns, words).boolean())
                    }
                    ::laravel::db::Driver::Sqlite => ::core::option::Option::None,
                }
            }

            /// How relevant each record is to a full-text search of `search`, and the direction that
            /// puts the most relevant first: `db::search`'s relevance, higher the more relevant, or
            /// FTS5's rank on SQLite, lower the more relevant.
            fn relevance(
                table: &::halogen::table::Table<ResourceModel>,
                search: &str,
            ) -> ::laravel::Result<::core::option::Option<(::laravel::db::Expr, ::laravel::db::Direction)>> {
                let texts: ::std::vec::Vec<&str> = table
                    .searchable_columns()
                    .into_iter()
                    .filter(|name| is_text_column(name) && table.is_search_folded(name))
                    .collect();
                relevance_in(table, &texts, search)
            }

            /// How relevant each record is to a full-text search of `search` in the text columns
            /// `texts`, as `relevance` tells it.
            fn relevance_in(
                table: &::halogen::table::Table<ResourceModel>,
                texts: &[&str],
                search: &str,
            ) -> ::laravel::Result<::core::option::Option<(::laravel::db::Expr, ::laravel::db::Direction)>> {
                use ::laravel::db::{Direction, Driver, raw, AssertSqlSafe};
                let terms = table.search_terms(search);
                if texts.is_empty() || terms.is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let connection = connection()?;
                let driver = connection.driver();
                if driver != Driver::Sqlite {
                    let search = full_text_search(table, texts, &terms, driver);
                    return ::core::result::Result::Ok(search.map(|search| (search.relevance(), Direction::Desc)));
                }
                let words = ::halogen::macro_support::fts5_query(texts, &terms);
                if words.is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let fts = quote(driver, &::halogen::macro_support::fts_table(meta.table));
                let words = connection.escape(words.as_str())?;
                let key = quote(driver, &qualified(meta.key.name()));
                let rank = raw!(AssertSqlSafe(::std::format!(
                    "(select rank from {fts} where {fts} match {} and rowid = {key})",
                    words.as_str(),
                )));
                ::core::result::Result::Ok(::core::option::Option::Some((rank.into(), Direction::Asc)))
            }

            /// Searches through the resource's `#[search(name)]` method.
            fn search_method(
                builder: ::laravel::db::Builder<ResourceModel>,
                name: &str,
                user: ::core::option::Option<&#user>,
                search: &str,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match name {
                    #(#search_calls)*
                    _ => {
                        let _ = (user, search);
                        builder
                    }
                }
            }

            /// Orders through the resource's `#[sort(name)]` method.
            fn sort_method(
                builder: ::laravel::db::Builder<ResourceModel>,
                name: &str,
                direction: ::laravel::db::Direction,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match name {
                    #(#sort_calls)*
                    _ => {
                        let _ = direction;
                        builder
                    }
                }
            }

            /// Keeps the records of a tab through the resource's `#[tab(name)]` method.
            fn tab_method(
                builder: ::laravel::db::Builder<ResourceModel>,
                name: &str,
                user: ::core::option::Option<&#user>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match name {
                    #(#tab_calls)*
                    _ => {
                        let _ = user;
                        builder
                    }
                }
            }

            /// Applies a `TernaryFilter::query` through the resource's `#[ternary(name)]` method.
            fn ternary_method(
                builder: ::laravel::db::Builder<ResourceModel>,
                name: &str,
                user: ::core::option::Option<&#user>,
                value: ::core::option::Option<bool>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match name {
                    #(#ternary_calls)*
                    _ => {
                        let _ = (user, value);
                        builder
                    }
                }
            }

            /// Applies the `QueryFilter` named `name` through the resource's `#[filter(name)]` method.
            fn query_filter(
                builder: ::laravel::db::Builder<ResourceModel>,
                name: &str,
                value: &::halogen::table::FilterValue,
                user: ::core::option::Option<&#user>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match name {
                    #(#filter_calls)*
                    _ => {
                        let _ = (value, user);
                        builder
                    }
                }
            }

            /// The page of records that the table's search, filters, sort and page select, within
            /// `narrowing`. A page past the last one, which a bulk delete can leave behind, shows the
            /// last page, and a narrowing's limit reads the first page alone.
            async fn paginate<'u>(
                resource: &#resource,
                query: ::halogen::macro_support::TableQuery,
                narrowing: &::halogen::macro_support::Narrowing,
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                scope: Scope<'_>,
            ) -> ::laravel::Result<::halogen::macro_support::IndexRecords> {
                let user = user.into();
                let table = &resource.table.visible_to(user).await?;
                let query = client_query(table, query);
                let shown: ::std::vec::Vec<&str> = table.iter_columns().map(::halogen::table::Column::name).collect();
                #index_names
                let row = |model: &ResourceModel, record: Value| #index_row_of;
                let (matching, search_capped) = filtered(table, &query, user, scope).await?;
                let matching = eager(narrowing.narrow(matching), &shown);
                let sort = Sort::of(table, &query)?;
                let builder = in_order(::core::clone::Clone::clone(&matching), &sort);
                let per_page = narrowing.limit().unwrap_or_else(|| table.per_page(query.per_page));
                // The framework serializes the paginator, around the projected records.
                let mut scroll = ::core::option::Option::None;
                let (mut records, groups, (can, record_urls, record_actions, bulk_actions, record_versions)) = match table.pagination_mode() {
                    _ if narrowing.limit().is_some() => {
                        let page = simple_page(&builder, per_page, ::core::option::Option::None).await?;
                        let groups = record_groups(table, &query, page.items())?;
                        let (rows, states) = rows(user, table, resource, page.items(), &shown, row, scope).await?;
                        let mut rows = rows.into_iter();
                        (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, states)
                    }
                    ::halogen::table::PaginationMode::Default => {
                        let page = numbered_page(&matching, &sort, per_page, query.page, query.total, table.counts_up_to()).await?;
                        let groups = record_groups(table, &query, page.items())?;
                        let (rows, states) = rows(user, table, resource, page.items(), &shown, row, scope).await?;
                        let mut rows = rows.into_iter();
                        (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, states)
                    }
                    ::halogen::table::PaginationMode::Simple => {
                        let page = simple_page(&builder, per_page, query.page).await?;
                        let groups = record_groups(table, &query, page.items())?;
                        let (rows, states) = rows(user, table, resource, page.items(), &shown, row, scope).await?;
                        let mut rows = rows.into_iter();
                        (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, states)
                    }
                    ::halogen::table::PaginationMode::Cursor | ::halogen::table::PaginationMode::Infinite => {
                        let page = cursor_page(builder, per_page, query.cursor.clone()).await?;
                        scroll = ::core::option::Option::Some(::laravel::inertia::ProvidesScrollMetadata::scroll_metadata(&page));
                        let groups = record_groups(table, &query, page.items())?;
                        let (rows, states) = rows(user, table, resource, page.items(), &shown, row, scope).await?;
                        let mut rows = rows.into_iter();
                        (::halogen::json::to_value(page.map(|_| rows.next()))?, groups, states)
                    }
                };
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                ::halogen::macro_support::resolve_image_urls(table, &mut records, route_key, &can).await?;
                table.render_values(&mut records);
                ::core::result::Result::Ok(::halogen::macro_support::IndexRecords {
                    records,
                    can,
                    record_urls,
                    record_actions,
                    bulk_actions,
                    record_versions,
                    groups,
                    filter_indicators: table.filter_indicators(&query.filters),
                    scroll,
                    search_capped,
                })
            }

            /// `matching` without the records whose route keys `except` names, those that a selection of
            /// every matching record leaves out: at most `limit` of them, beyond which none is left out.
            fn without_keys(
                matching: ::laravel::db::Builder<ResourceModel>,
                except: &[::std::string::String],
                limit: u64,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let keys: ::std::vec::Vec<RouteKey> = except
                    .iter()
                    .take(limit as usize)
                    .filter_map(|key| ::halogen::macro_support::decode_key(&Value::from(key.as_str())))
                    .collect();
                match keys.is_empty() {
                    true => matching,
                    false => {
                        let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                        matching.filter(column(route_key_name).is_not_in(keys))
                    }
                }
            }

            /// `query` as the server reads it for `table`: without its search when the browser
            /// searches the records of a client-side table itself.
            fn client_query(
                table: &::halogen::table::Table<ResourceModel>,
                query: ::halogen::macro_support::TableQuery,
            ) -> ::halogen::macro_support::TableQuery {
                match table.is_client_side() {
                    true => ::halogen::macro_support::TableQuery {
                        search: ::core::option::Option::None,
                        search_columns: ::core::default::Default::default(),
                        ..query
                    },
                    false => query,
                }
            }

            /// The groups of a page's `records` when `query` groups them: each run of records with one
            /// value of the group's column, where it starts on the page and how many it holds.
            fn record_groups(
                table: &::halogen::table::Table<ResourceModel>,
                query: &::halogen::macro_support::TableQuery,
                records: &[ResourceModel],
            ) -> ::laravel::Result<::core::option::Option<::std::vec::Vec<::halogen::schema::props::RecordGroup>>> {
                let ::core::option::Option::Some(group) = table.group_order(query) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let values = records
                    .iter()
                    .map(|record| {
                        ::core::result::Result::Ok(to_json(record)?.get(group.column).cloned().unwrap_or(Value::Null))
                    })
                    .collect::<::laravel::Result<::std::vec::Vec<Value>>>()?;
                ::core::result::Result::Ok(table.record_groups(query, values))
            }

            /// The records in the order of the table's group and sort, or of their key without one (see `Sort`).
            fn sorted(
                builder: ::laravel::db::Builder<ResourceModel>,
                table: &::halogen::table::Table<ResourceModel>,
                query: &::halogen::macro_support::TableQuery,
            ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                ::core::result::Result::Ok(in_order(builder, &Sort::of(table, query)?))
            }

            /// `builder`'s records in `sort`'s order. A function rather than a method of `Sort`, so that a
            /// struct that isn't a model stays one error.
            fn in_order(
                mut builder: ::laravel::db::Builder<ResourceModel>,
                sort: &Sort,
            ) -> ::laravel::db::Builder<ResourceModel> {
                for level in &sort.levels {
                    builder = match &level.by {
                        By::Column => order(builder, &level.name, level.direction, level.ordering),
                        By::Method(name) => sort_method(builder, name, level.direction),
                        By::Relevance(relevance) => builder.order_by(::core::clone::Clone::clone(relevance).order(level.direction)),
                        By::Labels(values) => {
                            // The records of the first label first, each label's a run of its own.
                            let values: ::std::vec::Vec<&Value> = match level.direction {
                                ::laravel::db::Direction::Asc => values.iter().collect(),
                                ::laravel::db::Direction::Desc => values.iter().rev().collect(),
                            };
                            values.into_iter().fold(builder, |builder, value| {
                                match literal(&level.name, ::core::clone::Clone::clone(value)) {
                                    ::core::option::Option::Some(value) => builder.order_by(
                                        ::laravel::db::expr(column(&level.name).eq(value)).order(::laravel::db::Direction::Desc),
                                    ),
                                    ::core::option::Option::None => builder,
                                }
                            })
                        }
                    };
                }
                builder
            }

            /// The order of a table's group and sort: the group's labels and column, then each level of
            /// the sort, by its columns or its `#[sort(name)]` method, in its own direction and beyond
            /// it as its `ordering` says, then the key unless a level holds it. The key breaks ties, so
            /// that every record has one place in the order and pages neither repeat nor skip records
            /// that sort alike.
            #[derive(Clone)]
            struct Sort {
                levels: ::std::vec::Vec<Level>,
            }

            /// A level of a `Sort`.
            #[derive(Clone)]
            struct Level {
                name: ::std::string::String,
                direction: ::laravel::db::Direction,
                ordering: ::core::option::Option<Ordering>,
                by: By,
            }

            /// What orders the records by a level of a `Sort`.
            #[derive(Clone)]
            enum By {
                /// The column of the level's name, as `order` orders it.
                Column,
                /// The resource's `#[sort(name)]` method of this name.
                Method(&'static str),
                /// Whether the column of the level's name holds each of these values, in turn: a
                /// group's labels.
                Labels(::std::vec::Vec<Value>),
                /// How relevant each record is to a full-text search, as `relevance` gives it.
                Relevance(::laravel::db::Expr),
            }

            impl Sort {
                /// The order that `query` asks of `table`: its group's, then its sort's, then the key's.
                fn of(
                    table: &::halogen::table::Table<ResourceModel>,
                    query: &::halogen::macro_support::TableQuery,
                ) -> ::laravel::Result<Self> {
                    use ::laravel::db::Direction;
                    let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                    let direction = |descending: bool| if descending { Direction::Desc } else { Direction::Asc };
                    // A cursor compares the columns as they are, so a cursor-paginated table orders by
                    // them alone, never by an expression.
                    let cursor = table.pagination_mode().is_cursor();
                    let driver = connection()?.driver();
                    let ordering = |sort: &str| {
                        (!cursor).then(|| Ordering {
                            nulls: table.sort_nulls(sort),
                            collation: table.sort_collation(sort),
                            driver,
                        })
                    };
                    let mut levels: ::std::vec::Vec<Level> = ::std::vec::Vec::new();
                    let column_level = |levels: &[Level], name: &str| {
                        levels.iter().any(|level| matches!(level.by, By::Column) && level.name == name)
                    };
                    if let ::core::option::Option::Some(group) = table.group_order(query) {
                        let group_direction = direction(group.descending);
                        if !group.labels.is_empty() {
                            levels.push(Level {
                                name: group.column.into(),
                                direction: group_direction,
                                ordering: ::core::option::Option::None,
                                by: By::Labels(group.labels),
                            });
                        }
                        levels.push(Level {
                            name: group.column.into(),
                            direction: group_direction,
                            ordering: ordering(group.column),
                            by: By::Column,
                        });
                    }
                    // A full-text search orders what it finds by relevance, while the list asks for no sort.
                    if let ::core::option::Option::Some(search) = &query.search
                        && query.sort.is_empty()
                        && table.orders_by_relevance(::core::option::Option::Some(search))
                        && let ::core::option::Option::Some((relevance, direction)) = relevance(table, search)?
                    {
                        levels.push(Level {
                            name: ::std::string::String::from("relevance"),
                            direction,
                            ordering: ::core::option::Option::None,
                            by: By::Relevance(relevance),
                        });
                    }
                    for level in &query.sort {
                        match table.sort_target(&level.name) {
                            ::core::option::Option::Some(::halogen::table::SortTarget::Columns(names)) => {
                                for name in names {
                                    if !column_level(&levels, name) {
                                        levels.push(Level {
                                            name: name.into(),
                                            direction: direction(level.descending),
                                            ordering: ordering(&level.name),
                                            by: By::Column,
                                        });
                                    }
                                }
                            }
                            ::core::option::Option::Some(::halogen::table::SortTarget::Method(method)) => {
                                levels.push(Level {
                                    name: method.into(),
                                    direction: direction(level.descending),
                                    ordering: ::core::option::Option::None,
                                    by: By::Method(method),
                                });
                            }
                            ::core::option::Option::None => {}
                        }
                    }
                    if !column_level(&levels, key) {
                        let last = levels.last().map_or(Direction::Asc, |level| level.direction);
                        levels.push(Level {
                            name: key.into(),
                            direction: last,
                            ordering: ::core::option::Option::None,
                            by: By::Column,
                        });
                    }
                    ::core::result::Result::Ok(Self { levels })
                }

                /// Whether the order is by columns alone, which a keyset can page after a record by.
                fn is_keyset(&self) -> bool {
                    self.levels.iter().all(|level| matches!(level.by, By::Column))
                }

                /// The order reversed, each level's direction and NULL order the other way round,
                /// which reads the last records of a keyset order first.
                fn reversed(&self) -> Self {
                    use ::halogen::table::Nulls;
                    use ::laravel::db::Direction;
                    let levels = self
                        .levels
                        .iter()
                        .map(|level| Level {
                            direction: match level.direction {
                                Direction::Asc => Direction::Desc,
                                Direction::Desc => Direction::Asc,
                            },
                            ordering: level.ordering.map(|ordering| Ordering {
                                nulls: match ordering.nulls {
                                    Nulls::First => Nulls::Last,
                                    Nulls::Last => Nulls::First,
                                },
                                ..ordering
                            }),
                            ..::core::clone::Clone::clone(level)
                        })
                        .collect();
                    Self { levels }
                }

                /// The condition that a record comes after `model` in this order, as the records of the
                /// next page of a keyset do: on the first column where they differ, it sorts after
                /// `model`'s, by the column's direction and its NULL order. An error when `model` didn't
                /// load the value of a column, such as a relationship's that the query didn't join.
                fn after(&self, model: &ResourceModel) -> ::laravel::Result<::laravel::db::Condition> {
                    self.after_values(|name| sort_value(model, name))
                }

                /// The condition that a record comes after the one whose value in each level's
                /// column `value` gives, as `after` tells it.
                fn after_values(
                    &self,
                    value: impl Fn(&str) -> ::laravel::Result<::core::option::Option<::laravel::db::Expr>>,
                ) -> ::laravel::Result<::laravel::db::Condition> {
                    use ::halogen::table::Nulls;
                    let mut ties: ::std::vec::Vec<::laravel::db::Condition> = ::std::vec::Vec::new();
                    let mut after: ::std::vec::Vec<::laravel::db::Condition> = ::std::vec::Vec::new();
                    for level in &self.levels {
                        let (name, ordering) = (level.name.as_str(), level.ordering);
                        let target = sort_target(name, ordering);
                        let value = value(name)?;
                        let later = |value: ::laravel::db::Expr| match level.direction {
                            ::laravel::db::Direction::Asc => target.clone().gt(value),
                            ::laravel::db::Direction::Desc => target.clone().lt(value),
                        };
                        let nulls = ordering.filter(|_| is_nullable(name)).map(|ordering| ordering.nulls);
                        let next = match (value.clone(), nulls) {
                            (::core::option::Option::Some(value), ::core::option::Option::None) => {
                                ::core::option::Option::Some(later(value))
                            }
                            (::core::option::Option::Some(value), ::core::option::Option::Some(Nulls::Last)) => {
                                ::core::option::Option::Some(target.clone().is_null() | later(value))
                            }
                            (::core::option::Option::Some(value), ::core::option::Option::Some(Nulls::First)) => {
                                ::core::option::Option::Some(target.clone().is_not_null() & later(value))
                            }
                            (::core::option::Option::None, ::core::option::Option::Some(Nulls::First)) => {
                                ::core::option::Option::Some(target.clone().is_not_null())
                            }
                            (::core::option::Option::None, _) => ::core::option::Option::None,
                        };
                        if let ::core::option::Option::Some(next) = next {
                            after.push(::laravel::db::all(ties.iter().cloned().chain([next])));
                        }
                        ties.push(match value {
                            ::core::option::Option::Some(value) => target.eq(value),
                            ::core::option::Option::None => target.is_null(),
                        });
                    }
                    ::core::result::Result::Ok(::laravel::db::any(after))
                }
            }

            /// The pages of `matching`'s records in `sort`'s order, `CHUNK_SIZE` at a time, with the
            /// relations of the `shown` columns: each page starts after the last record of the page
            /// before it, a keyset on the sort's columns and the key, so that reading a page costs the
            /// same however far into the records it is.
            fn keyset_pages(
                matching: ::laravel::db::Builder<ResourceModel>,
                sort: Sort,
                shown: ::std::vec::Vec<::std::string::String>,
                slug: ::std::string::String,
            ) -> ::laravel::stream::BoxStream<'static, ::laravel::Result<::std::vec::Vec<ResourceModel>>> {
                ::std::boxed::Box::pin(::laravel::stream::try_stream! {
                    let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                    let mut after: ::core::option::Option<::laravel::db::Condition> = ::core::option::Option::None;
                    // An order through a method or a group's labels has no keyset: its pages start at
                    // an offset.
                    let mut offset = 0;
                    loop {
                        let mut builder = eager(::core::clone::Clone::clone(&matching), &shown);
                        for level in sort.levels.iter().filter(|level| matches!(level.by, By::Column)) {
                            if !shown.contains(&level.name.as_str()) {
                                builder = sort_load(builder, &level.name);
                            }
                        }
                        if let ::core::option::Option::Some(after) = after.take() {
                            builder = builder.filter(after);
                        }
                        let mut page = in_order(builder, &sort).limit(::halogen::export::CHUNK_SIZE);
                        if !sort.is_keyset() {
                            page = page.offset(offset);
                        }
                        let page: ::std::vec::Vec<ResourceModel> =
                            ::halogen::macro_support::Trace::new(&slug, "export").query(page.get()).await?;
                        let ::core::option::Option::Some(last) = page.last() else {
                            break;
                        };
                        let is_last = (page.len() as u64) < ::halogen::export::CHUNK_SIZE;
                        offset += ::halogen::export::CHUNK_SIZE;
                        if sort.is_keyset() {
                            after = ::core::option::Option::Some(sort.after(last)?);
                        }
                        yield page;
                        if is_last {
                            break;
                        }
                    }
                })
            }

            /// The value of `model`'s column `name` that a sort orders it by, bound as the column's type,
            /// or `None` for NULL: the model's own column, a relationship's column from its loaded
            /// related record, or a count from its loaded count.
            fn sort_value(
                model: &ResourceModel,
                name: &str,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Expr>> {
                #relation_sort_values
                let ::core::option::Option::Some(column) =
                    <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                else {
                    return ::core::result::Result::Err(::laravel::Error::msg(::std::format!(
                        "{} can't page after a record by `{name}`, which isn't one of its columns",
                        ::core::stringify!(#resource),
                    )));
                };
                let value = (column.value)(model).into_owned();
                ::core::result::Result::Ok((!is_null(&value)).then(|| ::laravel::db::expr(value)))
            }

            /// How a sort orders a column beyond its direction (D41).
            #[derive(Clone, Copy)]
            struct Ordering {
                nulls: ::halogen::table::Nulls,
                collation: ::halogen::table::Collation,
                driver: ::laravel::db::Driver,
            }

            /// Orders the records by `target`, what the table column `name` orders by as `sort_target`
            /// gives it: the records without a value last, unless `ordering` puts them first. Without an
            /// `ordering`, by the column alone.
            fn ordered(
                builder: ::laravel::db::Builder<ResourceModel>,
                target: ::laravel::db::Expr,
                name: &str,
                direction: ::laravel::db::Direction,
                ordering: ::core::option::Option<Ordering>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                use ::halogen::table::Nulls;
                use ::laravel::db::Direction;
                // Postgres puts NULLs last going up and first going down, and MySQL, MariaDB and
                // SQLite the other way round, so the records without a value are ordered apart
                // first, until the query builder orders NULLs itself (U22).
                let builder = match ordering.filter(|_| is_nullable(name)) {
                    ::core::option::Option::Some(Ordering { nulls, .. }) => {
                        let first = match nulls {
                            Nulls::First => Direction::Desc,
                            Nulls::Last => Direction::Asc,
                        };
                        builder.order_by(::laravel::db::expr(target.clone().is_null()).order(first))
                    }
                    ::core::option::Option::None => builder,
                };
                builder.order_by(target.order(direction))
            }

            /// `column`, the table column `name` as the query names it, as a sort compares it: text in
            /// the collation that `ordering` asks for (D41), and without an `ordering`, the column alone.
            fn collated(column: &str, name: &str, ordering: ::core::option::Option<Ordering>) -> ::laravel::db::Expr {
                use ::halogen::table::Collation;
                use ::laravel::db::{Driver, col};
                let ::core::option::Option::Some(Ordering { collation, driver, .. }) = ordering else {
                    return col(column);
                };
                let collate = match (collation, driver) {
                    (Collation::CaseInsensitive, Driver::Sqlite) => "nocase",
                    (Collation::Binary, Driver::Postgres) => "\"C\"",
                    (Collation::Binary, Driver::MySql | Driver::MariaDb) => "utf8mb4_bin",
                    _ => "",
                };
                if collate.is_empty() || !is_text(name) {
                    return col(column);
                }
                let quoted = quote(driver, column);
                ::laravel::db::Expr::from(::laravel::db::raw!(::laravel::db::AssertSqlSafe(::std::format!("{quoted} collate {collate}"))))
            }

            /// Page `page` of the `matching` records in `sort`'s order, the table's own, or the first
            /// without one: never the request's `page`, which another table on the page may own.
            ///
            /// The count is exact, or with a `count_limit`, reads at most `limit + 1` records (D42).
            /// The first page reads its records while the count runs. A page past the last shows the
            /// last page, and a page in the second half of a keyset order reads its records from the
            /// end, in the reversed order, so that the last pages are as fast as the first.
            ///
            /// A visit to another page that carries the `total` that the list counted doesn't count
            /// again, unless the page doesn't hold the records that the total promises, or lies in
            /// the second half, where a total that changed would shift the records read from the end.
            async fn numbered_page(
                matching: &::laravel::db::Builder<ResourceModel>,
                sort: &Sort,
                per_page: u64,
                page: ::core::option::Option<u64>,
                total: ::core::option::Option<u64>,
                count_limit: ::core::option::Option<u64>,
            ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
                let page = page.unwrap_or(1).max(1);
                let ordered = || in_order(::core::clone::Clone::clone(matching), sort);
                let count = || async {
                    match count_limit {
                        ::core::option::Option::Some(limit) => {
                            let first = ::core::clone::Clone::clone(matching).limit(limit + 1);
                            connection()?.table(::laravel::db::sub(first, "counted")).count().await
                        }
                        ::core::option::Option::None => ::core::clone::Clone::clone(matching).count().await,
                    }
                };
                if let ::core::option::Option::Some(limit) = count_limit {
                    // Past the limit, one more record than the page tells whether another page follows.
                    let offset = (page - 1) * per_page;
                    let read = ordered().offset(offset).limit(per_page + 1).get();
                    let (counted, mut items): (u64, ::std::vec::Vec<ResourceModel>) = match total {
                        ::core::option::Option::Some(total) if page > 1 => (total.min(limit + 1), read.await?),
                        _ => ::laravel::task::try_join!(count(), read)?,
                    };
                    let has_more = items.len() as u64 > per_page;
                    items.truncate(per_page as usize);
                    if items.is_empty() && page > 1 {
                        let counted = count().await?;
                        if counted <= limit {
                            return last_page(ordered(), counted, per_page).await;
                        }
                    }
                    let total = ::halogen::table::limited_total(limit, counted, offset, items.len() as u64, has_more);
                    return ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, page));
                }
                let from_end = |total: u64| {
                    let page = page.min(total.div_ceil(per_page).max(1));
                    sort.is_keyset() && ::halogen::table::reversed_window(total, (page - 1) * per_page, per_page).is_some()
                };
                let (total, first) = match total {
                    ::core::option::Option::Some(total) if !from_end(total) => (total, ::core::option::Option::None),
                    _ if page == 1 => {
                        let (total, items) = ::laravel::task::try_join!(count(), ordered().limit(per_page).get())?;
                        (total, ::core::option::Option::Some(items))
                    }
                    _ => (count().await?, ::core::option::Option::None),
                };
                if let ::core::option::Option::Some(items) = first {
                    return ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, 1));
                }
                let paged = window(matching, sort, total, page, per_page).await?;
                let expected = total.saturating_sub((paged.current_page() - 1) * per_page).min(per_page);
                if paged.items().len() as u64 == expected && (expected > 0 || total == 0) {
                    return ::core::result::Result::Ok(paged);
                }
                // The records changed since the list counted them.
                window(matching, sort, count().await?, page, per_page).await
            }

            /// Page `page` of `total` records, or the last page when it lies past it, read from the
            /// end of a keyset order when it lies in its second half.
            async fn window(
                matching: &::laravel::db::Builder<ResourceModel>,
                sort: &Sort,
                total: u64,
                page: u64,
                per_page: u64,
            ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
                let last = total.div_ceil(per_page).max(1);
                let page = page.min(last);
                let offset = (page - 1) * per_page;
                let reversed = sort.is_keyset().then(|| ::halogen::table::reversed_window(total, offset, per_page)).flatten();
                let items = match reversed {
                    ::core::option::Option::Some((from_end, take)) => {
                        let mut items = in_order(::core::clone::Clone::clone(matching), &sort.reversed())
                            .offset(from_end)
                            .limit(take)
                            .get()
                            .await?;
                        items.reverse();
                        items
                    }
                    ::core::option::Option::None if total == 0 => ::std::vec::Vec::new(),
                    ::core::option::Option::None => {
                        in_order(::core::clone::Clone::clone(matching), sort).offset(offset).limit(per_page).get().await?
                    }
                };
                ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, total, per_page, page))
            }

            /// The last page of `counted` records of `ordered`, for a table that counts up to a limit
            /// whose page lies past them.
            async fn last_page(
                ordered: ::laravel::db::Builder<ResourceModel>,
                counted: u64,
                per_page: u64,
            ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
                let last = counted.div_ceil(per_page).max(1);
                let items = ordered.offset((last - 1) * per_page).limit(per_page).get().await?;
                ::core::result::Result::Ok(::laravel::pagination::Paginator::new(items, counted, per_page, last))
            }

            /// Page `page` of the records without a count, the table's own as in `numbered_page`.
            async fn simple_page(
                builder: &::laravel::db::Builder<ResourceModel>,
                per_page: u64,
                page: ::core::option::Option<u64>,
            ) -> ::laravel::Result<::laravel::pagination::SimplePaginator<ResourceModel>> {
                builder.simple_paginate(per_page).page(page.unwrap_or(1)).await
            }

            /// The page after or before `cursor`, the table's own, or the first page without one: never
            /// the request's `cursor`, which another table on the page may own.
            async fn cursor_page(
                builder: ::laravel::db::Builder<ResourceModel>,
                per_page: u64,
                cursor: ::core::option::Option<::std::string::String>,
            ) -> ::laravel::Result<::laravel::pagination::CursorPaginator<ResourceModel>> {
                // Text that isn't a cursor reads as the first page.
                builder.cursor_paginate(per_page).cursor(cursor.unwrap_or_default()).await
            }

            /// The rows of a page's records, with the values of the `shown` relation columns, what
            /// the user may do to each, where the rows that the table gives a URL of their own lead,
            /// what each record action is on each, and which bulk actions each allows, by route key.
            async fn rows(
                user: ::core::option::Option<&#user>,
                table: &::halogen::table::Table<ResourceModel>,
                resource: &#resource,
                records: &[ResourceModel],
                shown: &[&str],
                row: impl Fn(&ResourceModel, Value) -> #index_row,
                scope: Scope<'_>,
            ) -> ::laravel::Result<(
                ::std::vec::Vec<#index_row>,
                (
                    ::std::collections::BTreeMap<::std::string::String, ::halogen::macro_support::Abilities>,
                    ::std::collections::BTreeMap<::std::string::String, ::core::option::Option<::std::string::String>>,
                    ::std::collections::BTreeMap<
                        ::std::string::String,
                        ::std::collections::BTreeMap<::std::string::String, ::halogen::schema::RecordActionState>,
                    >,
                    ::std::collections::BTreeMap<::std::string::String, ::std::vec::Vec<::std::string::String>>,
                    ::std::collections::BTreeMap<::std::string::String, Value>,
                ),
            )> {
                let mut rows = ::std::vec::Vec::with_capacity(records.len());
                let mut can = ::std::collections::BTreeMap::new();
                let mut urls = ::std::collections::BTreeMap::new();
                let mut states = ::std::collections::BTreeMap::new();
                let mut bulk = ::std::collections::BTreeMap::new();
                let mut versions = ::std::collections::BTreeMap::new();
                for model in records {
                    let mut record = to_json(model)?;
                    let key = route_key(&record)?;
                    if let Value::Object(attributes) = &mut record {
                        attributes.extend(relation_values(model, shown)?);
                    }
                    match table.record_url_of(model) {
                        ::halogen::table::RecordUrl::Page => {}
                        ::halogen::table::RecordUrl::Url(url) => {
                            urls.insert(key.clone(), ::core::option::Option::Some(url));
                        }
                        ::halogen::table::RecordUrl::Disabled => {
                            urls.insert(key.clone(), ::core::option::Option::None);
                        }
                    }
                    // A guest runs no action.
                    if let ::core::option::Option::Some(user) = user {
                        #row_states
                    }
                    // A row that a bulk action requiring versions may select, or whose cells write it,
                    // carries its version.
                    if (bulk.contains_key(&key) && resource.toolbar_actions.requires_version())
                        || table.has_editable_columns()
                    {
                        if let ::core::option::Option::Some(version) = current_version(resource, model)? {
                            versions.insert(key.clone(), version);
                        }
                    }
                    can.insert(key, abilities(user, model, scope).await?);
                    rows.push(row(model, record));
                }
                ::core::result::Result::Ok((rows, (can, urls, states, bulk, versions)))
            }

            /// What the user may do to the record: `view`, `update` and `delete`, as the policy allows.
            async fn abilities(
                user: ::core::option::Option<&#user>,
                record: &ResourceModel,
                scope: Scope<'_>,
            ) -> ::laravel::Result<::halogen::macro_support::Abilities> {
                let mut can = ::std::vec::Vec::new();
                let update = allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed();
                if #can_view {
                    can.push("view");
                }
                if update {
                    can.push("update");
                }
                if allows(scope, user, record, ::halogen::RecordAbility::Delete).await?.allowed() {
                    can.push("delete");
                }
                ::core::result::Result::Ok(can)
            }

            /// The record that a create, when `created`, or an update saved: its route key, which the
            /// page redirects to, what the user may now do to it, its title, and the page and the
            /// toast that the resource's hooks choose.
            async fn saved(
                user: &#user,
                record: &ResourceModel,
                scope: Scope<'_>,
                created: bool,
            ) -> ::laravel::Result<::halogen::macro_support::SavedRecord> {
                let attributes = to_json(record)?;
                let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
                let (redirect, notification) = match created {
                    true => (#create_page_redirect, #created_notification),
                    false => (#edit_page_redirect, #saved_notification),
                };
                ::core::result::Result::Ok(::halogen::macro_support::SavedRecord {
                    key: route_key(&attributes)?,
                    model_key: attributes[<ResourceModel as ::laravel::model::Model>::META.key.name()].clone(),
                    can: abilities(::core::option::Option::Some(user), record, scope).await?,
                    title: title.and_then(|title| ::halogen::macro_support::option_text(&attributes[title.as_str()])),
                    redirect,
                    notification,
                })
            }

            /// Inserts the record that a create's input describes, through the model's setters,
            /// which run its hooks and dispatch its events, or through the action's `using` or the
            /// resource's `create_using` in their place.
            async fn create_record(
                form: ::halogen::macro_support::FormInput,
                scope: Scope<'_>,
                user: &#user,
                using: ::core::option::Option<&::halogen::CreateUsing<ResourceModel, #user>>,
            ) -> ::laravel::Result<ResourceModel> {
                let _ = (scope, user);
                if let ::core::option::Option::Some(using) = using {
                    let mut form = form;
                    let data = form.take_data::<ResourceModel>();
                    form.finish()?;
                    #relate_data
                    let data = tenant_data(data)?;
                    let record = using.call(data, user).await?;
                    #relate_created
                    return ::core::result::Result::Ok(record);
                }
                #model_create
            }

            /// Writes an update's input to `record`, as `create_record` does.
            async fn update_record(
                record: &mut ResourceModel,
                form: ::halogen::macro_support::FormInput,
                user: &#user,
                using: ::core::option::Option<&::halogen::SaveUsing<ResourceModel, #user>>,
            ) -> ::laravel::Result<()> {
                let _ = user;
                if let ::core::option::Option::Some(using) = using {
                    let mut form = form;
                    let data = form.take_data::<ResourceModel>();
                    form.finish()?;
                    *record = using.call(::core::clone::Clone::clone(&*record), data, user).await?;
                    #increment_saved
                    return ::core::result::Result::Ok(());
                }
                #model_update
            }

            /// Deletes the record of the resource at `slug` between the `before_delete` and
            /// `after_delete` hooks, through the action's `using`, the resource's `delete_using` or the
            /// model, and dispatches `RecordDeleted`.
            async fn delete_record(
                slug: &str,
                user: &#user,
                record: ResourceModel,
                using: ::core::option::Option<&::halogen::DeleteUsing<ResourceModel, #user>>,
            ) -> ::laravel::Result<()> {
                #before_delete
                let changes = changes(::core::option::Option::Some(&record), ::core::option::Option::None)?;
                let key = key_value(&record)?;
                #keep_deleted
                let trace = ::halogen::macro_support::Trace::new(slug, "delete");
                match using {
                    ::core::option::Option::Some(using) => trace.write(using.call(record, user)).await?,
                    ::core::option::Option::None => {
                        trace.write(#delete_record_write).await?;
                    }
                }
                let (panel, actor) = ::halogen::macro_support::origin(user)?;
                ::laravel::event::dispatch(::halogen::events::RecordDeleted {
                    panel,
                    resource: slug.into(),
                    key,
                    actor,
                    changes,
                })
                .await?;
                #after_delete
                ::core::result::Result::Ok(())
            }

            /// The record's key, as the write events carry it.
            fn key_value(record: &ResourceModel) -> ::laravel::Result<Value> {
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                ::core::result::Result::Ok(to_json(record)?[key].clone())
            }

            // D25: a write event masks the values of the columns whose type keeps them secret.
            struct Mask<T>(::laravel::model::Column<ResourceModel, T>);

            trait Secret {
                fn is_masked(&self) -> bool;
            }

            impl Secret for Mask<::laravel::hash::PasswordHash> {
                fn is_masked(&self) -> bool {
                    true
                }
            }

            impl Secret for Mask<::core::option::Option<::laravel::hash::PasswordHash>> {
                fn is_masked(&self) -> bool {
                    true
                }
            }

            impl<T> Secret for Mask<::laravel::crypt::Encrypted<T>> {
                fn is_masked(&self) -> bool {
                    true
                }
            }

            impl<T> Secret for Mask<::core::option::Option<::laravel::crypt::Encrypted<T>>> {
                fn is_masked(&self) -> bool {
                    true
                }
            }

            trait Plain {
                fn is_masked(&self) -> bool;
            }

            impl<T> Plain for &Mask<T> {
                fn is_masked(&self) -> bool {
                    false
                }
            }

            /// What a write changed in the columns of the form's fields, from the record `before` to
            /// the record `after`: every column on a create or a delete, and those whose value
            /// changed on an update. A secret column's value is masked, as is the value of a column
            /// that the model doesn't serialize.
            fn changes(
                before: ::core::option::Option<&ResourceModel>,
                after: ::core::option::Option<&ResourceModel>,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
                let fields: &[(&str, bool)] = &[
                    #((::laravel::model::Column::name(&ResourceModel::#columns), (&Mask(ResourceModel::#columns)).is_masked()),)*
                ];
                let json = |record: ::core::option::Option<&ResourceModel>| match record {
                    ::core::option::Option::Some(record) => to_json(record),
                    ::core::option::Option::None => ::core::result::Result::Ok(Value::Null),
                };
                let (old, new) = (json(before)?, json(after)?);
                let mut changes = ::std::vec::Vec::new();
                for &(name, masked) in fields {
                    let ::core::option::Option::Some(column) =
                        <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                    else {
                        continue;
                    };
                    let (old_value, new_value) = (before.map(column.value), after.map(column.value));
                    if before.is_some() && after.is_some() && old_value == new_value {
                        continue;
                    }
                    let shown = |json: &Value, value: ::core::option::Option<::laravel::db::Value<'_>>| match value {
                        ::core::option::Option::Some(value) if !is_null(&value) => match json.get(name) {
                            ::core::option::Option::Some(json) if !masked => json.clone(),
                            _ => Value::String(::halogen::events::MASKED.into()),
                        },
                        _ => Value::Null,
                    };
                    changes.push(::halogen::events::FieldChange {
                        field: name.into(),
                        old: shown(&old, old_value),
                        new: shown(&new, new_value),
                    });
                }
                ::core::result::Result::Ok(changes)
            }

            fn is_null(value: &::laravel::db::Value<'_>) -> bool {
                use ::laravel::db::Value as Db;
                ::core::matches!(
                    value,
                    Db::Boolean(::core::option::Option::None)
                        | Db::SmallInteger(::core::option::Option::None)
                        | Db::Integer(::core::option::Option::None)
                        | Db::BigInteger(::core::option::Option::None)
                        | Db::UnsignedInteger(::core::option::Option::None)
                        | Db::Real(::core::option::Option::None)
                        | Db::Double(::core::option::Option::None)
                        | Db::Text(::core::option::Option::None)
                        | Db::Binary(::core::option::Option::None)
                        | Db::Date(::core::option::Option::None)
                        | Db::Time(::core::option::Option::None)
                        | Db::DateTime(::core::option::Option::None)
                        | Db::Timestamp(::core::option::Option::None)
                        | Db::Decimal(::core::option::Option::None)
                        | Db::Json(::core::option::Option::None)
                        | Db::Uuid(::core::option::Option::None)
                        | Db::Ulid(::core::option::Option::None)
                        | Db::Vector(::core::option::Option::None)
                )
            }

            /// The model's connection, whose driver decides the SQL that differs between engines.
            fn connection() -> ::laravel::Result<::laravel::db::Connection> {
                match <ResourceModel as ::laravel::model::Model>::META.connection {
                    ::core::option::Option::Some(name) => ::laravel::db::connection(name),
                    ::core::option::Option::None => ::laravel::db::default_connection(),
                }
            }

            /// Runs `write` in a transaction on the model's connection when `enabled`, so that the
            /// queries of the model's hooks and of the resource's hooks join it, and an error rolls
            /// all of them back.
            ///
            /// SQLite drops `FOR UPDATE`, which the version check and the actions' checks lock their
            /// record with, and a transaction that has read can't write once another has written
            /// since: SQLite refuses it as busy. On SQLite, the transaction first takes the write
            /// lock with a write that changes no row, waiting for the other writers, as
            /// `BEGIN IMMEDIATE` would (U24), so that a check and its write see the same row.
            ///
            /// The write is boxed, so that the transaction's own futures hold it by pointer: on the
            /// `sync` queue an import's whole run nests inside the request that starts it.
            async fn transaction<T>(
                enabled: bool,
                write: impl AsyncFnOnce() -> ::laravel::Result<T>,
            ) -> ::laravel::Result<T> {
                let write = ::std::boxed::Box::pin(write());
                if !enabled {
                    return write.await;
                }
                let connection = connection()?;
                let sqlite = connection.driver() == ::laravel::db::Driver::Sqlite;
                connection
                    .transaction(async move |_| {
                        if sqlite {
                            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                            ResourceModel::query()
                                .filter(::laravel::db::raw!("1 = 0"))
                                .update_values(::laravel::db::Values::new().set(key, ::laravel::db::col(key)))
                                .await?;
                        }
                        write.await
                    })
                    .await
            }

            /// Settles the files that a save stored: once its transaction commits, when it `saved`,
            /// deletes the uploads and the files the record no longer holds, or else deletes the
            /// files it stored.
            async fn settle(files: ::halogen::form::StoredFiles, saved: bool) -> ::laravel::Result<()> {
                if saved {
                    ::laravel::db::after_commit(move || files.commit()).await
                } else {
                    files.discard().await;
                    ::core::result::Result::Ok(())
                }
            }

            /// The record of the edit or View page, and the page's header actions with what each
            /// is on the record for `user`. The record is projected, with its version and the
            /// states of the form's entries that `operation`'s page shows, or on the View page of a
            /// resource with an infolist, only its route key, its title and the states of the
            /// infolist's entries outside lazy sections, with the infolist as the user may see it on
            /// the record. The user may `view` the record when `can_view`.
            async fn form_record(
                resource: &#resource,
                user: &#user,
                model: &ResourceModel,
                operation: ::halogen::form::Operation,
                can_view: bool,
            ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
                let attributes = match to_json(model)? {
                    Value::Object(attributes) => attributes,
                    _ => Map::new(),
                };
                let (mut record, entries, infolist) = match (operation, &resource.infolist) {
                    (::halogen::form::Operation::View, ::core::option::Option::Some(infolist)) => {
                        let access = infolist_access(resource, user, model, infolist).await?;
                        let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
                        let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                            .chain(title.as_deref());
                        let record: Map<::std::string::String, Value> = keys
                            .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                            .collect();
                        let entries = infolist.entry_states(model, &attributes, &access).await?;
                        (Value::Object(record), entries, ::core::option::Option::Some(infolist.to_schema_for(&access)))
                    }
                    _ => {
                        let entries = resource.form.entry_states(operation, model, &attributes)?;
                        let mut record = edit_record(resource, model)?;
                        #child_record
                        #add_version
                        #link_record
                        #mutate_before_fill
                        (record, entries, ::core::option::Option::None)
                    }
                };
                if let Value::Object(record) = &mut record {
                    record.extend(entries.values);
                }
                let entry_urls = entries.urls;
                let locked_form = match operation {
                    ::halogen::form::Operation::Edit => {
                        let reason = form_locked(model, user).await;
                        ::halogen::macro_support::locked_form(&resource.form, user, &attributes, reason).await?
                    }
                    _ => ::core::option::Option::None,
                };
                let key = attributes
                    .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                    .cloned()
                    .unwrap_or_default();
                #form_record_actions
            }

            /// The record of a guest's View page: its route key, its title and the states of the
            /// infolist's entries outside lazy sections, with the infolist as a guest may see it on
            /// the record, and no action, since a guest runs none.
            async fn guest_record(
                resource: &#resource,
                model: &ResourceModel,
            ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
                let infolist = resource.infolist.as_ref().ok_or_else(|| ::laravel::abort(403))?;
                let attributes = match to_json(model)? {
                    Value::Object(attributes) => attributes,
                    _ => Map::new(),
                };
                let access = infolist.access_to(::core::option::Option::None::<&#user>, model).await?;
                let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
                let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                    .chain(title.as_deref());
                let mut record: Map<::std::string::String, Value> = keys
                    .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                    .collect();
                let entries = infolist.entry_states(model, &attributes, &access).await?;
                record.extend(entries.values);
                ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                    key: attributes
                        .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                        .cloned()
                        .unwrap_or_default(),
                    record: Value::Object(record),
                    entry_urls: entries.urls,
                    header_actions: ::std::vec::Vec::new(),
                    action_states: ::std::collections::BTreeMap::new(),
                    can_view: true,
                    locked_form: ::core::option::Option::None,
                    infolist: ::core::option::Option::Some(infolist.to_schema_for(&access)),
                })
            }

            /// Why the record's form is locked, which the resource's `form_locked` says, if it is.
            async fn form_locked(
                record: &ResourceModel,
                user: &#user,
            ) -> ::core::option::Option<::std::string::String> {
                #form_locked
            }

            #extra_input_columns

            /// The record, projected to the attributes that the edit and View pages show.
            fn edit_record(resource: &#resource, model: &ResourceModel) -> ::laravel::Result<Value> {
                let record = to_json(model)?;
                resource.form.format_states(#edit_record_of)
            }

            #version_fns

            #current_version

            #trash_items

            #link_fns

            #child_fns

            fn to_json(record: &ResourceModel) -> ::laravel::Result<Value> {
                ::core::result::Result::Ok(::halogen::macro_support::to_wire(::halogen::json::to_value(record)?))
            }

            /// The records' route keys, as URLs and a bulk action's selection name them.
            fn route_keys(
                records: ::std::vec::Vec<ResourceModel>,
            ) -> ::laravel::Result<::std::vec::Vec<::std::string::String>> {
                records.iter().map(|record| route_key(&to_json(record)?)).collect()
            }

            /// The route key of a record's JSON.
            fn route_key(record: &Value) -> ::laravel::Result<::std::string::String> {
                let name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                ::halogen::macro_support::option_text(&record[name]).ok_or_else(|| ::laravel::abort(500))
            }

            /// The record that a URL names by its route key, which the schema advertises as
            /// `recordRouteKeyName`. A key that doesn't parse, or that no record of the user's
            /// scope has, is a `404`.
            async fn find<'u>(
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                key: &str,
                scope: Scope<'_>,
            ) -> ::laravel::Result<ResourceModel> {
                let key = ::halogen::macro_support::parse_key::<RouteKey>(key)?;
                find_by_route_key(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))
            }

            /// The record of `find`, locked until the transaction ends. None when the key doesn't
            /// parse, or no record of the user's scope has it.
            async fn find_locked(
                user: &#user,
                key: &str,
                scope: Scope<'_>,
            ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
                let ::core::result::Result::Ok(key) = ::halogen::macro_support::parse_key::<RouteKey>(key) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                first(by_route_key(user, key, scope).lock_for_update()).await
            }

            async fn find_by_key(
                user: &#user,
                key: <ResourceModel as ::laravel::model::Model>::Key,
                scope: Scope<'_>,
            ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
                scoped(user, scope).find(key).await
            }

            /// The records of the user's scope that a relationship offers: as its `modify_query` narrows
            /// them, without the record being edited when it ignores it.
            fn offered(
                user: &#user,
                scope: Scope<'_>,
                options: &::halogen::macro_support::RecordOptions,
            ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                let mut builder = untrashed(scoped(user, scope));
                if let ::core::option::Option::Some(key) =
                    options.except().and_then(|key| ::halogen::macro_support::parse_key::<RouteKey>(key).ok())
                {
                    let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    builder = builder.filter(column(route_key).ne(key));
                }
                options.modify_query(builder, user)
            }

            /// The records as the options of a relationship, labelled as `options` labels them.
            fn record_options(
                records: &[ResourceModel],
                options: &::halogen::macro_support::RecordOptions,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::schema::SelectOption>> {
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                records
                    .iter()
                    .map(|record| ::core::result::Result::Ok(options.option(record, &to_json(record)?, key)))
                    .collect()
            }

            async fn find_by_route_key<'u>(
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                key: RouteKey,
                scope: Scope<'_>,
            ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
                first(by_route_key(user, key, scope)).await
            }

            /// The record of the user's scope whose route key is `key`.
            fn by_route_key<'u>(
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                key: RouteKey,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                scoped(user, scope).filter(column(route_key).eq(key))
            }

            async fn first(
                query: ::laravel::db::Builder<ResourceModel>,
            ) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
                query.first().await
            }

            /// `builder` matching no record: what a guest reaches through a hook that takes `&User`,
            /// and a nested resource that no parent record binds.
            #[allow(dead_code)]
            fn reaches_nothing(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                builder.filter(
                    <ResourceModel as ::laravel::model::Model>::META
                        .key
                        .is_in(::std::vec::Vec::<<ResourceModel as ::laravel::model::Model>::Key>::new()),
                )
            }

            /// Whether `query` finds a record for each of `keys`, its model's keys as text, which one
            /// `in (..)` query counts. A key that isn't one of the model's finds none.
            async fn finds_every_key<M: ::laravel::model::Model>(
                query: ::laravel::db::Builder<M>,
                keys: &[::std::string::String],
            ) -> ::laravel::Result<bool> {
                let ::core::option::Option::Some(keys) = keys
                    .iter()
                    .map(|key| ::halogen::macro_support::parse_key::<M::Key>(key).ok())
                    .collect::<::core::option::Option<::std::collections::HashSet<M::Key>>>()
                else {
                    return ::core::result::Result::Ok(false);
                };
                if keys.is_empty() {
                    return ::core::result::Result::Ok(true);
                }
                let count = keys.len() as u64;
                let keys: ::std::vec::Vec<M::Key> = keys.into_iter().collect();
                let found = query.filter(M::META.key.is_in(keys)).count().await?;
                ::core::result::Result::Ok(found == count)
            }

            /// The columns that a create must set: none when the resource's `create_using` inserts.
            fn required() -> ::std::vec::Vec<&'static str> {
                if #creates_itself {
                    return ::std::vec::Vec::new();
                }
                <ResourceModel as ::laravel::model::Model>::META
                    .columns
                    .iter()
                    .filter(|column| column.required)
                    .map(|column| column.name)
                    .collect()
            }

            /// The record's key, which a `unique` rule ignores on edit.
            fn key_of(record: &ResourceModel) -> ::laravel::db::Value<'_> {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let key = meta.key.name();
                let column = meta
                    .columns
                    .iter()
                    .find(|column| column.name == key)
                    .expect("a model's columns include its key");
                (column.value)(record)
            }

            // `Rule::unique` decodes the input as the column's type, which only some types allow.
            // A column of any other type gets no rule, and `new` rejects a unique field on it.
            struct Lookup<T>(::laravel::model::Column<ResourceModel, T>);

            trait Typed {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
            }

            impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>> Typed
                for Lookup<T>
            {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                    ::core::option::Option::Some(
                        <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::unique(self.0),
                    )
                }
            }

            trait Untyped {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
            }

            impl<T> Untyped for &Lookup<T> {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                    ::core::option::Option::None
                }
            }

            // Whether a column's type is an `Option`, told apart the same way.
            struct Nullable<M, T>(::laravel::model::Column<M, T>);

            trait IsOption {
                fn is_nullable(&self) -> bool;
            }

            impl<M, T> IsOption for Nullable<M, ::core::option::Option<T>> {
                fn is_nullable(&self) -> bool {
                    true
                }
            }

            trait NotOption {
                fn is_nullable(&self) -> bool;
            }

            impl<M, T> NotOption for &Nullable<M, T> {
                fn is_nullable(&self) -> bool {
                    false
                }
            }

            /// Whether a table column can hold NULL.
            fn is_nullable(column: &str) -> bool {
                let _ = column;
                #(
                    if column == ::laravel::model::Column::name(&ResourceModel::#sort_columns) {
                        return (&Nullable(ResourceModel::#sort_columns)).is_nullable();
                    }
                )*
                #nullable_relations
                false
            }

            // Whether a column's type is text, which a sort's collation orders, told apart the same way.
            struct Texts<M, T>(::laravel::model::Column<M, T>);

            trait IsText {
                fn is_text(&self) -> bool;
            }

            impl<M> IsText for Texts<M, ::std::string::String> {
                fn is_text(&self) -> bool {
                    true
                }
            }

            impl<M> IsText for Texts<M, ::core::option::Option<::std::string::String>> {
                fn is_text(&self) -> bool {
                    true
                }
            }

            trait NotText {
                fn is_text(&self) -> bool;
            }

            impl<M, T> NotText for &Texts<M, T> {
                fn is_text(&self) -> bool {
                    false
                }
            }

            /// Whether a table column holds text.
            fn is_text(column: &str) -> bool {
                let _ = column;
                #(
                    if column == ::laravel::model::Column::name(&ResourceModel::#sort_columns) {
                        return (&Texts(ResourceModel::#sort_columns)).is_text();
                    }
                )*
                #text_relations
                false
            }

            #relation_fns

            #load_entry_relations

            #search_fns
            #engine_search

            /// The `unique` rule of a form column, on the model's table and connection.
            fn unique_rule(column: &str) -> ::core::option::Option<::laravel::validation::Unique> {
                let _ = column;
                #(
                    if column == ::laravel::model::Column::name(&ResourceModel::#columns) {
                        return (&Lookup(ResourceModel::#columns)).rule();
                    }
                )*
                ::core::option::Option::None
            }

            async fn validate(
                form: &::halogen::form::Form<ResourceModel>,
                operation: ::halogen::form::Operation,
                user: &#user,
                record: ::core::option::Option<&ResourceModel>,
                input: Map<String, Value>,
                related: &[(&str, &dyn ::halogen::Resource<#user>)],
                imported: &[&str],
            ) -> ::laravel::Result<::halogen::macro_support::FormInput> {
                let rules = #rules #(#exists)*;
                // The rule ignores the edited record, then the field's `unique_where` changes it.
                let unique = |column: &'static str| -> ::laravel::validation::Rule {
                    let rule = tenant_unique(unique_rule(column).expect("`new` checks that every unique field has a rule"));
                    let rule = match record {
                        ::core::option::Option::Some(record) => rule
                            .ignore(key_of(record))
                            .ignore_column(<ResourceModel as ::laravel::model::Model>::META.key.name()),
                        ::core::option::Option::None => rule,
                    };
                    match form.fields().find(|field| field.name() == column) {
                        ::core::option::Option::Some(field) => field.modify_unique(rule).into(),
                        ::core::option::Option::None => rule.into(),
                    }
                };
                // An edit's conditions read the record's values for the fields its input leaves out,
                // and the keys that its relations link for its `#[belongs_to_many]` fields.
                let #links_mut stored = match record {
                    ::core::option::Option::Some(record) => match to_json(record)? {
                        Value::Object(stored) => ::core::option::Option::Some(stored),
                        _ => return ::core::result::Result::Err(::laravel::abort(500)),
                    },
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                #link_stored
                // A relationship that ignores the record being edited may not choose it.
                let except = match record {
                    ::core::option::Option::Some(record) => ::core::option::Option::Some(route_key(&to_json(record)?)?),
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                let input = ::halogen::macro_support::FormInput::validate(
                    form,
                    operation,
                    user,
                    input,
                    stored.as_ref(),
                    rules,
                    &required(),
                    imported,
                    unique,
                )
                .await?;
                #check_exists
                input
                    .check_relationships(form, user, related, stored.as_ref(), except.as_deref())
                    .await?;
                input.stop_precognition(|#decoded| {
                    #(let _ = take(form, ResourceModel::#columns);)*
                    #decode_links
                })?;
                ::core::result::Result::Ok(input)
            }

            fn column(name: &str) -> ::laravel::db::Expr {
                ::laravel::db::col(qualified(name))
            }

            /// `column`, as the query names it, quoted for `driver`.
            fn quote(driver: ::laravel::db::Driver, column: &str) -> ::std::string::String {
                let mark = match driver {
                    ::laravel::db::Driver::MySql | ::laravel::db::Driver::MariaDb => '`',
                    ::laravel::db::Driver::Postgres | ::laravel::db::Driver::Sqlite => '"',
                };
                ::halogen::macro_support::quote_identifier(column, mark)
            }

            /// The model's column `name`, named with its table, as the list's joins need.
            fn qualified(name: &str) -> ::std::string::String {
                ::std::format!("{}.{name}", <ResourceModel as ::laravel::model::Model>::META.table)
            }

            /// The condition that the text `column`, as the query names it, contains `term`: ignoring
            /// case and accents when `folded`, so that "pho" finds "Phở", or else the exact text
            /// (D41). Each driver gets there its own way, which `halogen::macro_support::contains_pattern`
            /// tells. In `Trigram` mode, Postgres folds accents through `immutable_unaccent`, which a
            /// trigram index of the column can hold.
            fn text_matches(
                column: &str,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::laravel::db::Condition> {
                use ::laravel::db::{Driver, Expr, col, raw, AssertSqlSafe};
                let connection = connection()?;
                let driver = connection.driver();
                let quoted = quote(driver, column);
                let collated = |collation: &str| Expr::from(raw!(AssertSqlSafe(::std::format!("{quoted} collate {collation}"))));
                let pattern = ::halogen::macro_support::contains_pattern(term);
                ::core::result::Result::Ok(match (driver, folded) {
                    (Driver::Postgres, true) if mode == ::halogen::table::SearchMode::Trigram => {
                        Expr::from(raw!(AssertSqlSafe(::std::format!("immutable_unaccent({quoted})"))))
                            .like(raw!("immutable_unaccent({pattern})"))
                    }
                    (Driver::Postgres, true) => {
                        Expr::from(raw!(AssertSqlSafe(::std::format!("unaccent({quoted})")))).like(raw!("unaccent({pattern})"))
                    }
                    (Driver::MySql, true) => collated("utf8mb4_0900_ai_ci").like(pattern),
                    (Driver::MariaDb, true) => collated("utf8mb4_uca1400_ai_ci").like(pattern),
                    // SQLite's `like` folds the case of ASCII letters only, until it folds Unicode (U23).
                    (Driver::Sqlite, true) => col(column).contains(term),
                    // SQLite's case-sensitive `like` is a `glob`, whose pattern can't hold a literal `%`
                    // or `_`, so the term is a literal there, which the connection escapes.
                    (Driver::Sqlite, false) => {
                        let term = connection.escape(term)?;
                        raw!(AssertSqlSafe(::std::format!("instr({quoted}, {}) > 0", term.as_str()))).into()
                    }
                    (Driver::Postgres | Driver::MySql | Driver::MariaDb, false) => col(column).like_case_sensitive(pattern),
                })
            }

            /// The condition of a filter's constraint, or `None` for a value that its column can't
            /// take, and for a `QueryFilter`'s, which its method applies. A query builder's group of
            /// rules is `None` when one of its rules is.
            fn condition(constraint: ::halogen::table::Constraint) -> ::core::option::Option<::laravel::db::Condition> {
                use ::halogen::table::Constraint;
                ::core::option::Option::Some(match constraint {
                    Constraint::IsNull(name) => column(name).is_null(),
                    Constraint::IsNotNull(name) => column(name).is_not_null(),
                    Constraint::Equals(name, value) => column(name).eq(literal(name, value)?),
                    Constraint::In(name, values) => column(name).is_in(
                        values
                            .into_iter()
                            .map(|value| literal(name, value))
                            .collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                    ),
                    Constraint::Gt(name, value) => column(name).gt(literal(name, value)?),
                    Constraint::Gte(name, value) => column(name).ge(literal(name, value)?),
                    Constraint::Lt(name, value) => column(name).lt(literal(name, value)?),
                    Constraint::Lte(name, value) => column(name).le(literal(name, value)?),
                    Constraint::Between(name, low, high) => {
                        column(name).between(literal(name, low)?, literal(name, high)?)
                    }
                    Constraint::Contains(name, text) => column(name).contains(text),
                    Constraint::StartsWith(name, text) => column(name).starts_with(text),
                    Constraint::EndsWith(name, text) => column(name).ends_with(text),
                    Constraint::Related(name, keys) => related_condition(name, &keys)?,
                    Constraint::Unrelated(name) => unrelated_condition(name)?,
                    Constraint::All(constraints) => ::laravel::db::all(
                        constraints.into_iter().map(condition).collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                    ),
                    Constraint::Any(constraints) => ::laravel::db::any(
                        constraints.into_iter().map(condition).collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                    ),
                    Constraint::Not(constraint) => !condition(*constraint)?,
                    Constraint::Query(..) | Constraint::TabQuery(..) | Constraint::TernaryQuery(..) | Constraint::Trashed(..) => {
                        return ::core::option::Option::None;
                    }
                })
            }

            /// The condition that the relation `name` of a relationship filter relates a record whose
            /// key is one of `keys`. `None` when no key decodes as the related model's.
            fn related_condition(name: &str, keys: &[Value]) -> ::core::option::Option<::laravel::db::Condition> {
                let _ = (name, keys);
                #(#related_conditions)*
                ::core::option::Option::None
            }

            /// The condition that the relation `name` of a relationship filter relates no record.
            fn unrelated_condition(name: &str) -> ::core::option::Option<::laravel::db::Condition> {
                let _ = name;
                #(#unrelated_conditions)*
                ::core::option::Option::None
            }

            /// A filter's value bound as the type of the table's column `name`, so that a date or a
            /// timestamp compares as one rather than as text. `None` for a value that doesn't decode
            /// as the column's type, or that is `null`. A column of a type that doesn't decode from
            /// JSON binds the value as `untyped` does.
            fn literal(name: &str, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                #(
                    if name == ::laravel::model::Column::name(&ResourceModel::#table_columns) {
                        return (&&Filtered(ResourceModel::#table_columns)).literal(value);
                    }
                )*
                let _ = name;
                untyped(value)
            }

            /// A value that an import looks a record up by, bound as the type of the model's column
            /// `name`, as `literal` binds a filter's.
            fn lookup_literal(name: &str, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                #(
                    if name == ::laravel::model::Column::name(&ResourceModel::#lookup_columns) {
                        return (&&Filtered(ResourceModel::#lookup_columns)).literal(value);
                    }
                )*
                let _ = name;
                untyped(value)
            }

            // A column's type that decodes from JSON and binds, or any other, told apart as
            // `Nullable` is. The column is the model's, or a related model's.
            struct Filtered<N, T>(::laravel::model::Column<N, T>);

            trait TypedLiteral {
                fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr>;
            }

            impl<N, T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>>
                TypedLiteral for &Filtered<N, T>
            {
                fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                    let value: ::laravel::db::Value<'static> = ::halogen::json::from_value::<T>(value).ok()?.into();
                    (!is_null(&value)).then(|| ::laravel::db::expr(value))
                }
            }

            trait UntypedLiteral {
                fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr>;
            }

            impl<N, T> UntypedLiteral for Filtered<N, T> {
                fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                    untyped(value)
                }
            }

            /// A filter's value as a bound value: a boolean, a string, or a whole or decimal number.
            fn untyped(value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                ::core::option::Option::Some(match value {
                    Value::Bool(value) => ::laravel::db::expr(value),
                    Value::String(value) => ::laravel::db::expr(value),
                    Value::Number(value) => match value.as_i64() {
                        ::core::option::Option::Some(value) => ::laravel::db::expr(value),
                        ::core::option::Option::None => ::laravel::db::expr(value.as_f64()?),
                    },
                    _ => return ::core::option::Option::None,
                })
            }

            #resource_impls
        };
    })
}

/// What the expansion of a resource and of a relation manager share, which their own parts take.
pub struct Context<'a> {
    pub resource: &'a Ident,
    pub model: &'a syn::Path,
    pub user: &'a syn::Path,
    /// The `Labels` the resource is built with.
    pub labels: &'a TokenStream,
    /// Whether the writes run in a transaction: the panel's setting, or the resource's own.
    pub database_transactions: &'a TokenStream,
    pub navigation_icon: &'a TokenStream,
    /// The resource's `delete_using`, called with `record` and `user`, which deletes in place of the
    /// model.
    pub delete_using: Option<&'a TokenStream>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typo_of_a_hook_suggests_it_and_a_helper_expands() {
        let resource = |extra: TokenStream| {
            quote!(
                impl PostResource {
                    fn form(form: Form<Post>) -> Form<Post> {
                        form
                    }

                    fn table(table: Table<Post>) -> Table<Post> {
                        table
                    }

                    #extra
                }
            )
        };
        let typo = resource(quote!(
            fn after_saev(post: &Post, user: &User) -> laravel::Result<()> {
                Ok(())
            }
        ));
        let error = expand(quote!(model = Post, policy = PostPolicy), typo).unwrap_err();
        assert_eq!(
            error.to_string(),
            "`after_saev` isn't a function that the resource reads: did you mean `after_save`?"
        );

        let helper = resource(quote!(
            fn word_count(post: &Post) -> usize {
                0
            }
        ));
        assert!(expand(quote!(model = Post, policy = PostPolicy), helper).is_ok());
    }

    #[test]
    fn a_nested_resource_has_none_of_the_parts_that_only_its_slug_routes() {
        let nested = |extra: TokenStream| {
            expand(
                quote!(
                    model = AgendaItem,
                    policy = AgendaItemPolicy,
                    parent = MeetupResource,
                    parent_relationship = AgendaItem::meetup
                ),
                quote!(
                    impl AgendaItemResource {
                        fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
                            form
                        }

                        fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
                            table
                        }

                        #extra
                    }
                ),
            )
        };
        let tokens = nested(TokenStream::new()).unwrap().to_string();
        assert!(
            tokens.contains("impl :: halogen :: NestedResource for AgendaItemResource"),
            "{tokens}"
        );
        assert!(tokens.contains("nested_problems"), "{tokens}");

        let error = nested(quote!(
            fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
                actions
            }
        ))
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "a nested resource can't have bulk actions: its pages live under its parent record, whose \
             sub-navigation leads to them"
        );
    }

    #[test]
    fn the_global_search_types_its_columns_and_checks_its_relations_kind() {
        let post = |args: TokenStream, extra: TokenStream| {
            expand(
                quote!(model = Post, policy = PostPolicy, #args),
                quote!(
                    impl PostResource {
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
        let tokens = post(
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
        .unwrap()
        .to_string();
        for expected in [
            "GlobalSearchColumn :: new :: < ResourceModel , _ > (ResourceModel :: title)",
            "GlobalSearchColumn :: relationship :: < ResourceModel , _ , _ , _ > (ResourceModel :: user , \"user\" , User :: name ,)",
            "let _ : & :: laravel :: model :: BelongsTo < _ > = & model . user ;",
            ". sort (2)",
            "PostResource :: global_search_result_url (record)",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }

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
            error(
                quote!(
                    parent = AuthorResource,
                    parent_relationship = Post::user,
                    globally_searchable_attributes = [Post::title]
                ),
                TokenStream::new()
            )
            .contains("nested resource")
        );
    }
}
