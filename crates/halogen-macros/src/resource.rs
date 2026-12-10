use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ImplItem, ItemFn, ItemImpl, LitStr, Type};

use crate::args::{Args, GlobalColumn};
use crate::columns::{
    BoundColumns, EntryRelation, ManyRelationship, RelatedColumn, RelationColumn, RelationValue, Relationship,
    ShownColumns, bound_columns, chain_root, entry_relations, is_has_many, is_relationship_constraint, shown_columns,
};
use crate::import::ImportCode;
use crate::relation_manager::Manager;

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

    let labels = match &manager {
        None => labels(&args, &model_name.to_string()),
        Some(_) => crate::relation_manager::labels(&args, &model_name.to_string()),
    };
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
    // struct that isn't a `#[model]` fails the first check. The model is then named `ResourceModel`
    // through the type its create returns, which stays unknown for such a struct rather than
    // becoming a type whose every use is another error. Records only pass through functions whose
    // signatures name `ResourceModel`, which keeps them unknown too.
    // A model without its `halogen::columns!` line fails the second check, once, here, whose message
    // names the line, before each of its columns fails in `form()` and `table()`.
    let is_model = quote_spanned!(model.span()=>
        const _: fn() = || {
            fn is_model<T: ::laravel::model::Model>() {}
            is_model::<#model>();
            fn has_columns<T: ::halogen::macro_support::HasKey>() {}
            has_columns::<#model>();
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
    let export_plan = format_ident!("{resource}ExportPlan");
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
                type Plan = #export_plan;
                type Chunk = #export_chunk;
                type Finished = #export_finished;
            }

            /// The job that a queued export starts with, which freezes its records' keys and queues
            /// the batch that writes them, or, when it fails, tells the user who asked for the export
            /// and deletes the keys that it froze.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_plan {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::job(timeout = ::halogen::export::PLAN_TIMEOUT)]
            impl #export_plan {
                async fn handle(self) -> ::laravel::Result<()> {
                    #resource::new().queue_export_batch(&self.user, self.export).await
                }

                async fn failed(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    let cleaned = self.export.clean_up().await;
                    let notification = self.export.fail::<#user>().await?;
                    (&Notifies(&self.user)).send(notification).await?;
                    cleaned
                }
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
                /// Plans `export` once the panel's access rule and the policy's export ability still
                /// let `user` in, and queues its batch: a job for each range of its records, then the
                /// callback.
                async fn queue_export_batch(
                    &self,
                    user: &#user,
                    export: ::halogen::export::QueuedExport,
                ) -> ::laravel::Result<()> {
                    export.authorize(user).await?;
                    ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), "export")
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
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
                }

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
                    let plan = #export_plan {
                        user: ::core::clone::Clone::clone(user),
                        export,
                    };
                    ::laravel::queue::dispatch(plan).await?;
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

/// The parts of the expansion that differ between a resource and a relation manager: how they reach
/// their records (`Scope`, `scoped`), whose policy decides what a user may do (`allows`), their
/// actions, and the bodies of the `Resource` methods that depend on them. Each statement of a
/// `Resource` method runs with `scope`, the `Scope` of `self`, in hand.
pub struct Mode {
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
    /// `impl Resource<User> for ..`.
    pub impl_header: TokenStream,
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

/// The functions that run a bulk action on the selected records, which a resource and a relation
/// manager share: beside the action's own `authorize`, `allows` is whether the user may run it on
/// `record`, and `write` runs it on the locked `record`. `title` is the name of the column that titles
/// a record, as an `Option<&str>`.
pub(crate) fn bulk_items(
    context: &Context,
    allows: TokenStream,
    write: TokenStream,
    title: TokenStream,
) -> TokenStream {
    let Context { resource, user, .. } = *context;
    quote! {
        /// Runs a bulk action on the selected record whose route key is `key`, read again, locked,
        /// and authorized again inside its run's transaction, as a record action's is: `false` when
        /// it is gone, or the action no longer allows it. A record that changed since the user
        /// selected it is skipped, for an action that requires versions.
        async fn run_bulk_key(
            resource: &#resource,
            slug: &str,
            user: &#user,
            run: &::halogen::macro_support::BulkRun<'_, #resource>,
            trace: ::halogen::macro_support::Trace<'_>,
            key: &str,
            scope: Scope<'_>,
        ) -> ::laravel::Result<bool> {
            let ::core::option::Option::Some(mut record) = find_locked(user, key, scope).await? else {
                return ::core::result::Result::Ok(false);
            };
            if !trace.authorize(run.allows(user, &record)).await? || !#allows {
                return ::core::result::Result::Ok(false);
            }
            if run.requires_version() {
                run.check_version(key, current_version(resource, &record)?.as_ref()).await?;
            }
            let before = ::core::clone::Clone::clone(&record);
            #write
            bulk_action_ran(resource, slug, user, run.name(), &before, &record).await?;
            ::core::result::Result::Ok(true)
        }

        /// Dispatches `BulkActionRan` with what the bulk action named `action` changed in the form's
        /// columns of `record`, which was `before`, and keeps the version that the run left `record` at,
        /// inside its transaction, for an undoable run's undo.
        async fn bulk_action_ran(
            resource: &#resource,
            slug: &str,
            user: &#user,
            action: &str,
            before: &ResourceModel,
            record: &ResourceModel,
        ) -> ::laravel::Result<()> {
            let (panel, actor) = ::halogen::macro_support::origin(user)?;
            let key = key_value(record)?;
            ::halogen::macro_support::keep_undo_version(slug, &key, || current_version(resource, record))?;
            ::laravel::event::dispatch(::halogen::events::BulkActionRan {
                panel,
                resource: ::std::string::String::from(slug),
                key,
                actor,
                action: ::std::string::String::from(action),
                changes: changes(::core::option::Option::Some(before), ::core::option::Option::Some(record))?,
            })
            .await
        }

        /// The record's title, as a bulk action's outcome names it: the value of the column that
        /// titles the records, as text.
        fn record_title(record: &ResourceModel) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
            let name: ::core::option::Option<&str> = #title;
            let ::core::option::Option::Some(name) = name else {
                return ::core::result::Result::Ok(::core::option::Option::None);
            };
            ::core::result::Result::Ok(match &to_json(record)?[name] {
                Value::Null => ::core::option::Option::None,
                Value::String(title) => ::core::option::Option::Some(::core::clone::Clone::clone(title)),
                title => ::core::option::Option::Some(::std::string::ToString::to_string(title)),
            })
        }
    }
}

/// The body of `run_bulk_action`, which a resource and a relation manager share: each runs its
/// `toolbar_actions` on the records of its scope, with `bulk_items`' functions. The outcome holds each
/// selected key once: a key that finds no record in the scope stays rejected.
pub(crate) fn bulk_run(database_transactions: &TokenStream, user: &syn::Path, allows: &TokenStream) -> TokenStream {
    quote! {
        let bulk_action = self.toolbar_actions.find(action)?;
        let slug = ::halogen::Resource::<#user>::slug(self);
        let trace = ::halogen::macro_support::Trace::new(slug, bulk_action.name());
        bulk_action.throttle(user, slug).await?;
        let relationships = ::halogen::action::Relationships::new(self, related);
        let run = bulk_action.prepare(user, input, &relationships).await?.with_versions(versions);
        let enabled = #database_transactions;
        let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
        let mut outcome = run.outcome(keys);
        // An atomic run and a collection's run take the records that the action allows together,
        // in one transaction, once the selection is read.
        let together = run.is_atomic() || run.handles_all();
        let mut allowed = ::std::vec::Vec::new();
        // A run during the request stops between two records once it has spent its time, rather
        // than meet the request's timeout halfway, and the toast tells what it didn't get to.
        let budget = ::halogen::macro_support::TimeBudget::start::<#user>().await?;
        for (index, chunk) in keys.chunks(::halogen::macro_support::BULK_CHUNK).enumerate() {
            if !together && budget.is_spent() {
                for key in &keys[index * ::halogen::macro_support::BULK_CHUNK..] {
                    outcome.set(key, ::core::option::Option::None, budget.not_attempted());
                }
                break;
            }
            let keys: ::std::vec::Vec<RouteKey> =
                chunk.iter().filter_map(|key| ::halogen::macro_support::parse_key(key).ok()).collect();
            let records = trace.query(scoped(user, scope).filter(column(route_key_name).is_in(keys)).get()).await?;
            for record in records {
                let key = route_key(&to_json(&record)?)?;
                let title = record_title(&record)?;
                if let ::core::option::Option::Some(rejected) = trace.authorize(run.rejection(user, &record)).await? {
                    outcome.set(&key, title, rejected);
                    continue;
                }
                if !#allows {
                    outcome.set(&key, title, ::halogen::action::RecordOutcome::Rejected(::core::option::Option::None));
                    continue;
                }
                if together {
                    // Not attempted until the run gets to it.
                    outcome.set(&key, title, ::halogen::action::RecordOutcome::NotAttempted(::core::option::Option::None));
                    allowed.push(key);
                    continue;
                }
                if budget.is_spent() {
                    outcome.set(&key, title, budget.not_attempted());
                    continue;
                }
                // A run that fails, such as a delete that a foreign key restricts, rolls its
                // record back, so that the outcome still tells what the others did.
                let ran = transaction(enabled, async || run_bulk_key(self, slug, user, &run, trace, &key, scope).await).await;
                outcome.record(&key, title, ran);
            }
        }
        if allowed.is_empty() {
            return ::core::result::Result::Ok(outcome);
        }
        if run.handles_all() {
            let ran = transaction(enabled, async || {
                let mut records = ::std::vec::Vec::with_capacity(allowed.len());
                let mut ran_on = ::std::vec::Vec::with_capacity(allowed.len());
                for key in &allowed {
                    let ::core::option::Option::Some(record) = find_locked(user, key, scope).await? else {
                        continue;
                    };
                    if trace.authorize(run.allows(user, &record)).await? && #allows {
                        if run.requires_version() && run.is_stale(key, current_version(self, &record)?.as_ref()) {
                            continue;
                        }
                        records.push(record);
                        ran_on.push(::core::clone::Clone::clone(key));
                    }
                }
                let before = ::core::clone::Clone::clone(&records);
                let result = trace.write(run.run_all(user, &mut records)).await?;
                for (before, record) in before.iter().zip(&records) {
                    bulk_action_ran(self, slug, user, run.name(), before, record).await?;
                }
                ::core::result::Result::Ok((ran_on, result))
            })
            .await;
            match ran {
                ::core::result::Result::Ok((ran_on, result)) => {
                    // A record that changed or left the user's reach since the selection was read
                    // stays rejected.
                    for key in allowed.iter().filter(|key| !ran_on.contains(key)) {
                        outcome.set(key, ::core::option::Option::None, ::halogen::action::RecordOutcome::Rejected(::core::option::Option::None));
                    }
                    outcome.collect(&ran_on, result);
                }
                ::core::result::Result::Err(error) => outcome.fail_all(&allowed, &error),
            }
            return ::core::result::Result::Ok(outcome);
        }
        // Each record of an atomic run writes in a savepoint of the run's transaction, so that a
        // `Skip` rolls back its record alone, and any other error the whole run, which then
        // fails the record it came from, and leaves the others not attempted. The run promises
        // that, so it takes its transaction even where the resource's writes run without one.
        let mut failed = ::core::option::Option::None;
        let ran = transaction(true, async || {
            for key in &allowed {
                match transaction(true, async || run_bulk_key(self, slug, user, &run, trace, key, scope).await).await {
                    ::core::result::Result::Err(error) if !error.is::<::halogen::action::Skip>() => {
                        failed = ::core::option::Option::Some(::core::clone::Clone::clone(key));
                        return ::core::result::Result::Err(error);
                    }
                    ran => outcome.record(key, ::core::option::Option::None, ran),
                }
            }
            ::core::result::Result::Ok(())
        })
        .await;
        if let ::core::result::Result::Err(error) = ran {
            outcome.roll_back(&allowed, failed.as_deref(), &error);
        }
        ::core::result::Result::Ok(outcome)
    }
}
/// A resource reaches the records of its `query`, under its policy, whose methods the macro calls
/// directly.
fn resource_mode(args: &Args, context: &Context, narrow: &TokenStream) -> Mode {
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
    let policy_check = |method: &str, takes_record: bool| {
        let method = format_ident!("{method}", span = policy.span());
        let check = if takes_record {
            quote_spanned!(policy.span()=> check_record)
        } else {
            quote_spanned!(policy.span()=> check)
        };
        let record = takes_record.then(|| quote!(, record));
        quote_spanned!(policy.span()=> #check({
                    #[allow(unused_imports)]
                    use policy_fallback::PolicyFallback as _;
                    #policy::#method
                }, user #record))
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
    let delete_model_write = match context.delete_using {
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
    let activity_items = crate::activity_log::resource_items(policy, user);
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
    );
    let Nesting {
        scope_items,
        urls,
        record_urls,
        resource_methods,
        boot_checks,
        bound,
    } = nesting(args, context);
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

        /// A policy method that takes no record, or the default that stands for a missing one.
        trait PickAbility<M> {
            fn pick<'a>(
                self,
                user: &'a #user,
                default: ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A: ::laravel::auth::Ability<#user, (), M> + 'static, M: 'static> PickAbility<M> for A {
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

        /// What the policy says of `ability` on the resource: an export needs `view_any`, then the
        /// policy's `export`, if any; an import needs the policy's `import`, or else its `create`, or
        /// its `view_any` for an import that only updates records, whose rows `update` authorizes.
        async fn resource_access(
            user: &#user,
            ability: ::halogen::ResourceAbility,
            is_update_only: bool,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            use policy_defaults::PolicyDefaults as _;
            match ability {
                ::halogen::ResourceAbility::Export => {
                    let listed = #view_any.await?;
                    if !listed.allowed() {
                        return ::core::result::Result::Ok(listed);
                    }
                    let allowed = ::std::boxed::Box::pin(async {
                        ::core::result::Result::Ok(::laravel::auth::Access::allow())
                    });
                    PickAbility::pick(#policy::export, user, allowed).await
                }
                ::halogen::ResourceAbility::Import => {
                    let default = if is_update_only { #view_any } else { #create_ability };
                    PickAbility::pick(#policy::import, user, default).await
                }
            }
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

        /// `query`, narrowed to the records that the user, or a guest with `None`, may reach through
        /// the resource: the request's tenant's, when a tenant owns them, of its `query`.
        fn narrow(
            query: ::laravel::db::Builder<ResourceModel>,
            user: ::core::option::Option<&#user>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            let query = tenant_scope(query);
            #narrow
        }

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
            // `DeleteAction::using` deletes through the resource's path, with the action's write.
            let (result, files) = match action.delete_using() {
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
        resource_items: urls,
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
        impl_header: quote!(impl ::halogen::Resource<#user> for #resource),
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
            ::core::result::Result::Ok(#create_ability.await?.allowed())
        }),
        authorize_view_any: quote!(trace.authorize(#view_any).await?.authorize()?;),
        authorize_create: quote!(trace.authorize(#create_ability).await?.authorize()?;),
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
            let trace = ::halogen::macro_support::Trace::new(::halogen::Resource::<#user>::slug(self), action.name());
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
                let saved = self.store_input(user, input, related, database_transactions, ::core::option::Option::None, ::core::option::Option::None).await?;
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
                    action.check_version(version, current.as_ref(), &self.labels.model_label).await?;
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
        scope: quote! {
            let _ = scope;
            ::halogen::relation_manager::ModelQuery::new(untrashed(narrow(query.downcast(), user)))
        },
        access: quote! {
            let record = record.downcast_ref::<ResourceModel>().ok_or_else(|| ::laravel::abort(500))?;
            allows(scope, user, record, ability).await
        },
        boot_checks,
        resource_methods: quote! {
            #resource_methods
            #trash_methods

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

/// Whose a resource's records are in a panel with tenants (`tenant`, `tenant_ownership_relationship`,
/// `without_tenant_scope`): the code that keeps each of its queries to the request's tenant, writes
/// the tenant into what it creates and checks it after each save, and registers how it owns its
/// model's records, which a resource owned through one of them and a relation manager that creates
/// one read back.
struct TenancyCode {
    /// The items of the expansion's block.
    items: TokenStream,
    /// The registration of the model's owner and the problems of the ownership, in `new`.
    boot: TokenStream,
    /// The methods of the resource's `impl Resource`.
    methods: TokenStream,
    /// `scoped_query`, on a resource that the panel lists by itself.
    scoped_query: TokenStream,
}

fn tenancy(args: &Args, resource: &Ident, user: &syn::Path, lists_itself: bool) -> TenancyCode {
    let model = &args.model;
    let requires_subscription = match args.tenancy.requires_tenant_subscription {
        Some(required) => quote!(::core::option::Option::Some(#required)),
        None => quote!(::core::option::Option::None),
    };
    let subscription = quote! {
        fn requires_tenant_subscription(&self) -> ::core::option::Option<bool> {
            #requires_subscription
        }
    };
    let (Some(tenant), Some(path)) = (&args.tenancy.tenant, &args.tenancy.ownership) else {
        let ownership = match args.tenancy.without_tenant_scope {
            true => quote!(::halogen::tenancy::TenantOwnership::Shared),
            false => quote!(::halogen::tenancy::TenantOwnership::Undeclared),
        };
        let scoped_query = lists_itself.then(|| {
            quote! {
                /// The records that `user` reaches through the resource, as its list starts from them:
                /// its `query`, outside the trash, for a navigation badge's count or a widget's query.
                pub fn scoped_query(user: &#user) -> ::laravel::Result<::laravel::db::Builder<#model>> {
                    ::core::result::Result::Ok(untrashed(narrow(ResourceModel::query(), ::core::option::Option::Some(user))))
                }
            }
        });
        return TenancyCode {
            items: quote! {
                /// The records of every tenant: a resource that no tenant owns reaches what its `query` does.
                #[allow(dead_code)]
                fn tenant_scope(query: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                    query
                }

                /// A create as it is, unless a tenant-owned resource owns the model for the request's
                /// tenant, as a relation manager's or a shared resource's create of a tenant's record:
                /// the owner writes the tenant in.
                fn tenant_fill(
                    create: <ResourceModel as ::laravel::model::Model>::Create,
                ) -> ::laravel::Result<<ResourceModel as ::laravel::model::Model>::Create> {
                    match ::halogen::macro_support::owner_of::<
                        ResourceModel,
                        ::laravel::db::Condition,
                        ::laravel::model::CreateBuilder<ResourceModel>,
                    >(::core::option::Option::None)
                    {
                        ::core::option::Option::Some(owner) => ::core::result::Result::Ok(::core::convert::From::from(
                            (owner.fill)(::core::convert::Into::into(create))?,
                        )),
                        ::core::option::Option::None => ::core::result::Result::Ok(create),
                    }
                }

                #[allow(dead_code)]
                fn tenant_data(
                    data: ::halogen::form::FormData<ResourceModel>,
                ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                    ::core::result::Result::Ok(data)
                }

                /// Links a created record to the request's tenant when the model's owner holds its
                /// tenants in a join table.
                async fn tenant_created(record: &ResourceModel) -> ::laravel::Result<()> {
                    if let ::core::option::Option::Some(owner) = ::halogen::macro_support::owner_of::<
                        ResourceModel,
                        ::laravel::db::Condition,
                        ::laravel::model::CreateBuilder<ResourceModel>,
                    >(::core::option::Option::None)
                    {
                        (owner.attach)(record).await?;
                    }
                    ::core::result::Result::Ok(())
                }

                async fn tenant_saved(record: &ResourceModel) -> ::laravel::Result<()> {
                    let _ = record;
                    ::core::result::Result::Ok(())
                }

                #[allow(dead_code)]
                fn tenant_unique(rule: ::laravel::validation::Unique) -> ::laravel::validation::Unique {
                    rule
                }

                #[allow(dead_code)]
                fn tenant_ownership() -> ::halogen::tenancy::TenantOwnership {
                    #ownership
                }
            },
            boot: TokenStream::new(),
            methods: quote! {
                fn tenant_ownership(&self) -> ::halogen::tenancy::TenantOwnership {
                    tenant_ownership()
                }

                #subscription
            },
            scoped_query: scoped_query.unwrap_or_default(),
        };
    };
    let relation = path.to_string();
    let owner = quote_spanned!(path.span()=> ResourceModel::#path);
    // The trait picks the ownership by what the path is, as its marker type infers: a column of the
    // tenant's key, a relation to a parent, or a relation to the tenants through a join table.
    let owner_trait = quote_spanned!(path.span()=>
        #[diagnostic::on_unimplemented(
            message = "`{Self}` can't hold the tenant of a record",
            label = "expected a column of the tenant's key, a `#[belongs_to]` relation or a `#[belongs_to_many]` relation to the tenants",
            note = "a column holds a record's tenant when its type is the tenant's key, never an `Option`, so that every record has one",
            note = "a `#[belongs_to_many]` relation holds them when it relates the tenants' model, with a join table of no columns of its own"
        )]
        trait TenantOwner<Marker>: ::core::marker::Copy {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::OwnedBy;

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition>;

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel>;

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>>;

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey) -> ::halogen::macro_support::BoxFuture<'a, ()>;
        }
    );
    let items = quote! {
        type TenantModel = #tenant;
        type TenantKey = <TenantModel as ::halogen::macro_support::HasKey>::Key;

        #owner_trait

        struct ByColumn;
        struct ByParent<R>(::core::marker::PhantomData<fn() -> R>);
        struct ByPivot;

        impl TenantOwner<ByColumn> for ::laravel::model::Column<ResourceModel, TenantKey> {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::OwnedBy {
                let _ = relation;
                ::halogen::tenancy::OwnedBy::Column(::laravel::model::Column::name(&self))
            }

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                ::core::option::Option::Some(self.eq(key))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                create.set(self, key)
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let mut values = ::halogen::macro_support::form_values(data);
                values.insert(
                    ::std::string::String::from(::laravel::model::Column::name(&self)),
                    ::halogen::json::to_value(key)?,
                );
                ::core::result::Result::Ok(::halogen::macro_support::form_data(values))
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                let _ = (record, key);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(()) })
            }
        }

        impl<F, R> TenantOwner<ByParent<R>> for F
        where
            F: Fn(&ResourceModel) -> ::laravel::db::Builder<R> + ::core::marker::Copy + Send + Sync + 'static,
            R: ::laravel::model::Model + 'static,
        {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::OwnedBy {
                ::halogen::tenancy::OwnedBy::Parent {
                    relation,
                    model: ::core::any::TypeId::of::<R>(),
                    model_name: <R as ::laravel::model::Model>::META.name,
                }
            }

            /// The parent's own condition, which its tenant-owned resource registered.
            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                let _ = key;
                let parent = ::halogen::macro_support::owner_of::<
                    R,
                    ::laravel::db::Condition,
                    ::laravel::model::CreateBuilder<R>,
                >(::core::option::Option::Some(::core::any::type_name::<TenantModel>()))?;
                (parent.condition)().map(|condition| ::laravel::model::Relation::exists_where(self, condition))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                let _ = key;
                create
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let _ = key;
                ::core::result::Result::Ok(data)
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                let _ = (record, key);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(()) })
            }
        }

        impl<F> TenantOwner<ByPivot> for F
        where
            F: Fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, TenantModel>
                + ::core::marker::Copy
                + Send
                + Sync
                + 'static,
        {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::OwnedBy {
                ::halogen::tenancy::OwnedBy::Pivot(relation)
            }

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                ::core::option::Option::Some(::laravel::model::Relation::exists_where(
                    self,
                    <TenantModel as ::laravel::model::Model>::META.key.eq(key),
                ))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                let _ = key;
                create
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let _ = key;
                ::core::result::Result::Ok(data)
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move { self(record).attach(::std::vec![key]).await })
            }
        }

        fn tenant_owned_by() -> ::halogen::tenancy::OwnedBy {
            TenantOwner::owned_by(#owner, #relation)
        }

        fn tenant_ownership() -> ::halogen::tenancy::TenantOwnership {
            ::halogen::tenancy::TenantOwnership::Owned {
                tenant: ::halogen::tenancy::TenantType::of::<TenantModel>(),
                by: tenant_owned_by(),
            }
        }

        /// The condition of the request's tenant's records, or none when no tenant was identified.
        fn tenant_condition() -> ::core::option::Option<::laravel::db::Condition> {
            let key = ::halogen::tenancy::key::<TenantModel>().ok()?;
            TenantOwner::condition(#owner, key)
        }

        /// `query`, kept to the request's tenant's records, before the resource's `query` hook. It
        /// reaches nothing when no tenant was identified.
        fn tenant_scope(query: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            match tenant_condition() {
                ::core::option::Option::Some(condition) => query.filter(condition),
                ::core::option::Option::None => reaches_nothing(query),
            }
        }

        fn tenant_fill_builder(
            create: ::laravel::model::CreateBuilder<ResourceModel>,
        ) -> ::laravel::Result<::laravel::model::CreateBuilder<ResourceModel>> {
            let key = ::halogen::tenancy::key::<TenantModel>()?;
            ::core::result::Result::Ok(TenantOwner::fill(#owner, create, key))
        }

        /// A create with the request's tenant written in, whatever the input says.
        fn tenant_fill(
            create: <ResourceModel as ::laravel::model::Model>::Create,
        ) -> ::laravel::Result<<ResourceModel as ::laravel::model::Model>::Create> {
            ::core::result::Result::Ok(::core::convert::From::from(tenant_fill_builder(
                ::core::convert::Into::into(create),
            )?))
        }

        /// The data of a replaced create with the request's tenant in its ownership column.
        #[allow(dead_code)]
        fn tenant_data(
            data: ::halogen::form::FormData<ResourceModel>,
        ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
            let key = ::halogen::tenancy::key::<TenantModel>()?;
            TenantOwner::fill_data(#owner, data, key)
        }

        fn tenant_attach(record: &ResourceModel) -> ::halogen::macro_support::BoxFuture<'_, ()> {
            ::std::boxed::Box::pin(async move {
                let key = ::halogen::tenancy::key::<TenantModel>()?;
                TenantOwner::attach(#owner, record, key).await
            })
        }

        /// Links a created record to the request's tenant through a join table, then checks that the
        /// tenant owns it.
        async fn tenant_created(record: &ResourceModel) -> ::laravel::Result<()> {
            tenant_attach(record).await?;
            tenant_saved(record).await
        }

        /// Checks that the request's tenant owns the saved record, as a parent that another tenant
        /// owns, or a replaced write that left the tenant out, would not: the save fails, and its
        /// transaction rolls it back.
        async fn tenant_saved(record: &ResourceModel) -> ::laravel::Result<()> {
            let condition = tenant_condition().ok_or_else(|| ::laravel::abort(404))?;
            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
            let owned = ResourceModel::query()
                .filter(condition)
                .filter(::laravel::db::col(qualified(key)).eq(key_of(record)))
                .exists()
                .await?;
            match owned {
                true => ::core::result::Result::Ok(()),
                false => ::core::result::Result::Err(::laravel::abort(403)),
            }
        }

        /// A `unique` rule kept to the request's tenant's records, so that two tenants may each have
        /// the value and one tenant never learns what another stores.
        #[allow(dead_code)]
        fn tenant_unique(rule: ::laravel::validation::Unique) -> ::laravel::validation::Unique {
            match tenant_condition() {
                ::core::option::Option::Some(condition) => rule.filter(condition),
                ::core::option::Option::None => rule,
            }
        }
    };
    let boot = quote! {
        if let ::core::option::Option::Some(problem) = ::halogen::macro_support::register_owner::<
            ResourceModel,
            TenantModel,
            ::laravel::db::Condition,
            ::laravel::model::CreateBuilder<ResourceModel>,
        >(
            ::core::stringify!(#resource),
            tenant_owned_by(),
            ::halogen::macro_support::ModelOwner {
                condition: tenant_condition,
                fill: tenant_fill_builder,
                attach: tenant_attach,
            },
        ) {
            problems.push(problem);
        }
        // What holds the tenant, which no field, column or filter may write or filter: the column
        // and the relations whose key it is, or the join table's relation; for a parent, its foreign
        // key, which the form may write.
        let owning: ::std::vec::Vec<&str> = match tenant_owned_by() {
            ::halogen::tenancy::OwnedBy::Column(column) => ::core::iter::once(column)
                .chain(
                    <ResourceModel as ::laravel::model::Model>::META
                        .columns
                        .iter()
                        .filter(|field| field.name == column)
                        .flat_map(|field| field.relations.iter().copied()),
                )
                .collect(),
            ::halogen::tenancy::OwnedBy::Parent { relation, .. } => <ResourceModel as ::laravel::model::Model>::META
                .columns
                .iter()
                .filter(|field| field.relations.contains(&relation))
                .map(|field| field.name)
                .collect(),
            ::halogen::tenancy::OwnedBy::Pivot(relation) => ::std::vec![relation],
        };
        problems.extend(::halogen::macro_support::tenant_problems(
            ::core::stringify!(#resource),
            tenant_ownership(),
            &owning,
            &form,
            &table,
        ));
    };
    let scoped_query = lists_itself.then(|| {
        quote! {
            /// The records that `user` reaches through the resource, as its list starts from them: the
            /// request's tenant's, of its `query`, outside the trash, for a navigation badge's count or
            /// a widget's query.
            ///
            /// # Errors
            ///
            /// Fails when no tenant was identified, outside a request of the panel's tenant or a job
            /// that it dispatched.
            pub fn scoped_query(user: &#user) -> ::laravel::Result<::laravel::db::Builder<#model>> {
                ::halogen::tenancy::key::<TenantModel>()?;
                ::core::result::Result::Ok(untrashed(narrow(ResourceModel::query(), ::core::option::Option::Some(user))))
            }
        }
    });
    TenancyCode {
        items,
        boot,
        methods: quote! {
            fn tenant_ownership(&self) -> ::halogen::tenancy::TenantOwnership {
                tenant_ownership()
            }

            #subscription
        },
        scoped_query: scoped_query.unwrap_or_default(),
    }
}

/// What differs between a resource and a nested resource (`parent = ..`): how it reaches its records
/// (`Scope`, `scoped`), its URLs, and for a nested resource, the resource bound to a parent record,
/// `Nested`, which implements `Resource` beside the resource itself.
struct Nesting {
    /// `Scope`, the `current_scope` of the resource, `scoped`, and a nested resource's `Nested`.
    scope_items: TokenStream,
    /// The resource's typed URL helpers.
    urls: TokenStream,
    /// `ModelResource`'s `index_url` and `record_url`.
    record_urls: TokenStream,
    /// The methods of the resource's own `impl Resource` that only a nested resource has.
    resource_methods: TokenStream,
    /// The checks that `new` runs on a nested resource.
    boot_checks: TokenStream,
    /// The `impl Resource` of the resource bound to a parent record.
    bound: Option<NestedImpl>,
}

/// The `impl Resource` of a nested resource bound to its parent record, `Nested`.
pub struct NestedImpl {
    pub impl_header: TokenStream,
    pub slug: TokenStream,
    pub schema: TokenStream,
    pub write_target: TokenStream,
    /// The methods of its `impl Resource` that the resource's own has too, as `parent_model`.
    pub methods: TokenStream,
}

fn nesting(args: &Args, context: &Context) -> Nesting {
    let Context {
        resource,
        model,
        user,
        labels,
        ..
    } = *context;
    let (Some(parent), Some(relation)) = (&args.parent, &args.parent_relationship) else {
        // A simple resource's list opens its create and edit modals.
        let (page_url, simple) = match args.simple {
            true => (quote!(simple_url), quote!(true)),
            false => (quote!(url), quote!(false)),
        };
        return Nesting {
            scope_items: quote! {
                /// A resource reaches its records through its `query` alone.
                #[derive(Clone, Copy, Default)]
                struct Scope<'a>(::core::marker::PhantomData<&'a ()>);

                impl #resource {
                    fn current_scope(&self) -> Scope<'_> {
                        Scope(::core::marker::PhantomData)
                    }
                }

                /// The records that the user, or a guest with `None`, may reach through the resource.
                fn scoped<'u>(
                    user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                    scope: Scope<'_>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    let _ = scope;
                    narrow(ResourceModel::query(), user.into())
                }
            },
            urls: quote! {
                /// The URL of one of the resource's pages in the panel `Admin`, as in
                /// `PostResource::url(ResourcePage::Edit(&post.id))`.
                pub fn url(page: ::halogen::ResourcePage<'_, RouteKey>) -> ::laravel::Result<::std::string::String> {
                    Self::url_in::<::halogen::Admin>(page)
                }

                /// The URL of one of the resource's pages in the panel `W`, as in
                /// `PostResource::url_in::<Write>(ResourcePage::Edit(&post.id))`.
                pub fn url_in<W: ::halogen::PanelId>(
                    page: ::halogen::ResourcePage<'_, RouteKey>,
                ) -> ::laravel::Result<::std::string::String> {
                    page.#page_url::<#user, W>(&#labels.slug)
                }

                /// The URL of the create page, starting the fields that `fill` sets with its values, as in
                /// `CommentResource::create_url_with(|data| data.set(Comment::post_id, post.id))`. The page
                /// leaves out a value for a field that the user may not see or change.
                pub fn create_url_with(
                    fill: impl ::core::ops::FnOnce(&mut ::halogen::form::FormData<#model>),
                ) -> ::laravel::Result<::std::string::String> {
                    let mut data = ::halogen::form::FormData::new();
                    fill(&mut data);
                    ::core::result::Result::Ok(::halogen::macro_support::fill_url(
                        ::halogen::ResourcePage::<RouteKey>::Create.url::<#user, ::halogen::Admin>(&#labels.slug)?,
                        data,
                    ))
                }

                /// The URL of the list that opens the modal of the record action `A` on the record whose
                /// route key is `key`, as in `PostResource::action_url::<Publish>(&post.id)`: the list
                /// opens it once the server authorizes it as it would the run, and opens nothing for an
                /// action without a modal, so that a link never runs one.
                pub fn action_url<A: ::halogen::Action<Self>>(key: &RouteKey) -> ::laravel::Result<::std::string::String> {
                    ::core::result::Result::Ok(::halogen::macro_support::action_url(
                        ::halogen::ResourcePage::<RouteKey>::Index.url::<#user, ::halogen::Admin>(&#labels.slug)?,
                        A::NAME,
                        key,
                    ))
                }
            },
            record_urls: quote! {
                fn index_url() -> ::laravel::Result<::std::string::String> {
                    ::halogen::macro_support::current_url::<#user, RouteKey>(
                        ::halogen::ResourcePage::Index,
                        &#labels.slug,
                        #simple,
                    )
                }

                fn record_url(
                    record: &ResourceModel,
                    page: ::halogen::macro_support::RecordPage,
                ) -> ::laravel::Result<::std::string::String> {
                    let key = ::halogen::macro_support::parse_key::<RouteKey>(&route_key(&to_json(record)?)?)?;
                    let page = match page {
                        ::halogen::macro_support::RecordPage::Edit => ::halogen::ResourcePage::Edit(&key),
                        ::halogen::macro_support::RecordPage::View => ::halogen::ResourcePage::View(&key),
                    };
                    ::halogen::macro_support::current_url::<#user, RouteKey>(page, &#labels.slug, #simple)
                }
            },
            resource_methods: TokenStream::new(),
            boot_checks: TokenStream::new(),
            bound: None,
        };
    };
    let parent_model = quote_spanned!(parent.span()=> <#parent as ::halogen::ModelResource>::Model);
    let parent_model_method = quote! {
        fn parent_model(&self) -> ::core::option::Option<::core::any::TypeId> {
            ::core::option::Option::Some(::core::any::TypeId::of::<ParentModel>())
        }
    };
    Nesting {
        scope_items: quote! {
            type ParentModel = #parent_model;
            type ParentKey = <ParentModel as ::laravel::routing::RouteModel>::Key;

            impl ::halogen::NestedResource for #resource {
                type Parent = #parent;
            }

            /// A nested resource reaches the records of its `query` that belong to the parent record
            /// that binds it, and none while no record binds it.
            #[derive(Clone, Copy, Default)]
            struct Scope<'a>(::core::option::Option<&'a ParentModel>);

            impl #resource {
                fn current_scope(&self) -> Scope<'_> {
                    Scope(::core::option::Option::None)
                }
            }

            /// The resource bound to a record of its parent's, whose records it reaches, under the
            /// parent record's path.
            struct Nested {
                resource: ::std::sync::Arc<#resource>,
                parent: ParentModel,
                slug: ::std::string::String,
                breadcrumbs: ::std::vec::Vec<::halogen::schema::Breadcrumb>,
            }

            impl ::core::ops::Deref for Nested {
                type Target = #resource;

                fn deref(&self) -> &#resource {
                    &self.resource
                }
            }

            impl Nested {
                fn current_scope(&self) -> Scope<'_> {
                    Scope(::core::option::Option::Some(&self.parent))
                }
            }

            /// The records that the user, or a guest with `None`, may reach through the resource, under
            /// its parent record.
            fn scoped<'u>(
                user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
                scope: Scope<'_>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let query = narrow(ResourceModel::query(), user.into());
                match scope.0 {
                    ::core::option::Option::Some(parent) => {
                        let key = <ParentModel as ::laravel::model::Model>::META.key;
                        query.filter(::laravel::model::Relation::exists_where(
                            ResourceModel::#relation,
                            key.eq(::core::clone::Clone::clone(key.get(parent))),
                        ))
                    }
                    ::core::option::Option::None => reaches_nothing(query),
                }
            }
        },
        urls: quote! {
            /// The URL of one of the resource's pages under the parent record whose route key is
            /// `parent`, as in `AgendaItemResource::url(&meetup.id, ResourcePage::Edit(&item.id))`.
            pub fn url(
                parent: &ParentKey,
                page: ::halogen::ResourcePage<'_, RouteKey>,
            ) -> ::laravel::Result<::std::string::String> {
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                ::core::result::Result::Ok(page.nested_url(&index, parent, &#labels.slug))
            }
        },
        record_urls: quote! {
            /// The list under the parent record that binds the resource in the current request.
            fn index_url() -> ::laravel::Result<::std::string::String> {
                let labels = #labels;
                let parent = ::halogen::macro_support::nested_parent(&labels.slug)?;
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                ::core::result::Result::Ok(
                    ::halogen::ResourcePage::<RouteKey>::Index.nested_url(&index, parent.as_str(), &labels.slug),
                )
            }

            /// The record's page under the parent record that binds the resource in the current request.
            fn record_url(
                record: &ResourceModel,
                page: ::halogen::macro_support::RecordPage,
            ) -> ::laravel::Result<::std::string::String> {
                let labels = #labels;
                let parent = ::halogen::macro_support::nested_parent(&labels.slug)?;
                let index = <#parent as ::halogen::ModelResource>::index_url()?;
                let key = route_key(&to_json(record)?)?;
                let page = match page {
                    ::halogen::macro_support::RecordPage::Edit => ::halogen::ResourcePage::Edit(key.as_str()),
                    ::halogen::macro_support::RecordPage::View => ::halogen::ResourcePage::View(key.as_str()),
                };
                ::core::result::Result::Ok(page.nested_url(&index, parent.as_str(), &labels.slug))
            }
        },
        resource_methods: quote! {
            #parent_model_method

            fn nest(
                self: ::std::sync::Arc<Self>,
                parent: ::halogen::ParentRecord,
            ) -> ::laravel::Result<::std::sync::Arc<dyn ::halogen::Resource<#user>>> {
                let slug = ::std::format!("{}/{}", parent.path, self.labels.slug);
                ::core::result::Result::Ok(::std::sync::Arc::new(Nested {
                    parent: parent.record.downcast()?,
                    resource: self,
                    slug,
                    breadcrumbs: parent.breadcrumbs,
                }))
            }
        },
        boot_checks: quote! {
            problems.extend(::halogen::macro_support::nested_problems(
                ::core::stringify!(#resource),
                &(#labels).slug,
                &form,
                &table,
            ));
        },
        bound: Some(NestedImpl {
            impl_header: quote!(impl ::halogen::Resource<#user> for Nested),
            slug: quote!(&self.slug),
            schema: quote!({
                let mut schema = resource_schema(self);
                schema.slug = ::core::clone::Clone::clone(&self.slug);
                schema.breadcrumbs = ::core::clone::Clone::clone(&self.breadcrumbs);
                schema
            }),
            write_target: quote!(Nested),
            methods: parent_model_method,
        }),
    }
}

/// What a resource that soft-deletes its records (`soft_deletes = Comment::deleted_at`) generates,
/// and what stands for it in one that doesn't.
struct SoftDeleting {
    /// `untrashed` and `trashed_scope`, which every resource and relation manager has.
    items: TokenStream,
    /// The write that deletes a record: an update of its deletion time, or the model's delete.
    delete: TokenStream,
    /// The items of `impl ModelResource` that say whether a record is in the trash.
    model_resource: TokenStream,
    /// `impl SoftDeletes`, with the writes that restore a record and delete it for good.
    soft_deletes_impl: TokenStream,
    /// The methods of the resource's `impl Resource` that restore its records.
    resource_methods: TokenStream,
    /// The arms of `allows` for `restore` and `force_delete`.
    abilities: TokenStream,
    /// The built-in actions that the resource runs without listing them: the `RestoreAction` that a
    /// delete's toast offers.
    hidden_actions: TokenStream,
}

fn soft_deleting(args: &Args, context: &Context, policy_check: impl Fn(&str) -> TokenStream) -> SoftDeleting {
    let Context {
        resource, user, labels, ..
    } = *context;
    let Some(column) = &args.soft_deletes else {
        return SoftDeleting {
            items: quote! {
                /// `builder`, whose records no trash holds.
                fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                    builder
                }

                /// `builder`, whose records no trash holds, whatever a `TrashedFilter` asks.
                fn trashed_scope(
                    builder: ::laravel::db::Builder<ResourceModel>,
                    trashed: ::core::option::Option<::halogen::table::Trashed>,
                ) -> ::laravel::db::Builder<ResourceModel> {
                    let _ = trashed;
                    builder
                }
            },
            delete: quote!(record.delete()),
            model_resource: TokenStream::new(),
            soft_deletes_impl: TokenStream::new(),
            resource_methods: TokenStream::new(),
            abilities: quote! {
                ::halogen::RecordAbility::Restore | ::halogen::RecordAbility::ForceDelete => {
                    ::core::result::Result::Ok(::laravel::auth::Access::deny_as_not_found())
                }
            },
            hidden_actions: quote!(::halogen::action::Actions::new()),
        };
    };
    let (restore, force_delete) = (policy_check("restore"), policy_check("force_delete"));
    let deleted_at = quote_spanned!(column.span()=> ResourceModel::#column);
    SoftDeleting {
        items: quote! {
            // The trash's column is a nullable time, which a delete sets and a restore clears.
            const _: fn() = || {
                let _: ::laravel::model::Column<ResourceModel, ::core::option::Option<::laravel::time::Timestamp>> =
                    #deleted_at;
            };

            /// `builder` without the records in the trash.
            fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                builder.filter(#deleted_at.is_null())
            }

            /// `builder`'s records outside the trash, or as a `TrashedFilter` asks, with them or only them.
            fn trashed_scope(
                builder: ::laravel::db::Builder<ResourceModel>,
                trashed: ::core::option::Option<::halogen::table::Trashed>,
            ) -> ::laravel::db::Builder<ResourceModel> {
                match trashed {
                    ::core::option::Option::None => builder.filter(#deleted_at.is_null()),
                    ::core::option::Option::Some(::halogen::table::Trashed::With) => builder,
                    ::core::option::Option::Some(::halogen::table::Trashed::Only) => builder.filter(#deleted_at.is_not_null()),
                }
            }

            /// Puts `record` in the trash through the model's setter.
            async fn trash_record(mut record: ResourceModel) -> ::laravel::Result<()> {
                record.update().#column(::laravel::now()).await
            }

            /// Takes `record` out of the trash through the model's setter, and dispatches `RecordUpdated`.
            async fn restore_record(slug: &str, user: &#user, record: ResourceModel) -> ::laravel::Result<()> {
                let before = ::core::clone::Clone::clone(&record);
                let mut restored = record;
                ::halogen::macro_support::Trace::new(slug, "restore")
                    .write(restored.update().#column(::core::option::Option::None::<::laravel::time::Timestamp>))
                    .await?;
                let (panel, actor) = ::halogen::macro_support::origin(user)?;
                ::laravel::event::dispatch(::halogen::events::RecordUpdated {
                    panel,
                    resource: slug.into(),
                    key: key_value(&restored)?,
                    actor,
                    changes: changes(::core::option::Option::Some(&before), ::core::option::Option::Some(&restored))?,
                })
                .await
            }

            /// Deletes `record` from the database through the model, and dispatches `RecordDeleted`.
            async fn force_delete_record(slug: &str, user: &#user, record: ResourceModel) -> ::laravel::Result<()> {
                let changes = changes(::core::option::Option::Some(&record), ::core::option::Option::None)?;
                let key = key_value(&record)?;
                ::halogen::macro_support::Trace::new(slug, "force-delete").write(record.delete()).await?;
                let (panel, actor) = ::halogen::macro_support::origin(user)?;
                ::laravel::event::dispatch(::halogen::events::RecordDeleted {
                    panel,
                    resource: slug.into(),
                    key,
                    actor,
                    changes,
                })
                .await
            }
        },
        delete: quote!(trash_record(record)),
        model_resource: quote! {
            const SOFT_DELETES: bool = true;

            fn is_trashed(record: &ResourceModel) -> bool {
                record.#column.is_some()
            }
        },
        soft_deletes_impl: quote! {
            impl ::halogen::SoftDeletes for #resource {
                async fn restore(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    restore_record(&(#labels).slug, user, ::core::clone::Clone::clone(record)).await
                }

                async fn force_delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    force_delete_record(&(#labels).slug, user, ::core::clone::Clone::clone(record)).await
                }
            }
        },
        resource_methods: quote! {
            fn soft_deletes(&self) -> bool {
                true
            }

            fn restorable<'a>(
                &'a self,
                user: &'a #user,
                keys: &'a [::std::string::String],
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let wanted: ::std::vec::Vec<RouteKey> = keys
                        .iter()
                        .filter_map(|key| ::halogen::macro_support::parse_key::<RouteKey>(key).ok())
                        .collect();
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let records: ::std::vec::Vec<ResourceModel> = scoped(user, scope)
                        .filter(column(route_key_name).is_in(wanted))
                        .filter(#deleted_at.is_not_null())
                        .get()
                        .await?;
                    let mut restorable = ::std::vec::Vec::new();
                    for record in &records {
                        if allows(scope, user, record, ::halogen::RecordAbility::Restore).await?.allowed() {
                            restorable.push(route_key(&to_json(record)?)?);
                        }
                    }
                    ::core::result::Result::Ok(restorable)
                })
            }

            fn restore<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let record = find_locked(user, key, scope)
                        .await?
                        .filter(|record| record.#column.is_some())
                        .ok_or_else(|| ::laravel::abort(404))?;
                    allows(scope, user, &record, ::halogen::RecordAbility::Restore).await?.authorize()?;
                    restore_record(&self.labels.slug, user, record).await
                })
            }
        },
        abilities: quote! {
            ::halogen::RecordAbility::Restore => #restore.await,
            ::halogen::RecordAbility::ForceDelete => #force_delete.await,
        },
        hidden_actions: quote!(::halogen::action::Actions::new().add::<::halogen::action::RestoreAction>()),
    }
}

/// The name of the column that titles the records, `title`, as an `Option<&str>` expression.
pub(crate) fn title_name(title: Option<&Ident>) -> TokenStream {
    match title {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(#name))
        }
        None => quote!(::core::option::Option::None),
    }
}

/// The body of a resource's `doctor`: its model's table, read through the model's connection with
/// laravel-rust's schema inspection, the rows it holds, and how the resource reads it.
fn doctor(args: &Args) -> TokenStream {
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a resource's policy");
    let policy_name = quote!(#policy).to_string().replace(' ', "");
    let view = if args.view { "view" } else { "update" };
    let abilities = [
        ("view_any", "view_any"),
        ("view", view),
        ("create", "create"),
        ("update", "update"),
        ("delete", "delete"),
    ]
    .map(|(ability, method)| {
        let method = format!("{policy_name}::{method}");
        quote!((#ability, ::std::string::String::from(#method)))
    });
    let is_projected = !args.without_projection;
    let parent_key = match &args.parent_relationship {
        Some(relation) => {
            let relation = relation.to_string();
            quote! {
                meta.columns
                    .iter()
                    .find(|column| column.relations.contains(&#relation))
                    .map(|column| column.name)
            }
        }
        None => quote!(::core::option::Option::None),
    };
    quote! {
        ::core::option::Option::Some(::std::boxed::Box::pin(async move {
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            let connection = match meta.connection {
                ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
                ::core::option::Option::None => ::laravel::db::default_connection()?,
            };
            let columns = connection.schema().columns(meta.table).await?;
            let rows = match columns.is_empty() {
                true => 0,
                false => ResourceModel::query().count().await?,
            };
            ::core::result::Result::Ok(::halogen::macro_support::Inspection {
                table: meta.table,
                model_columns: meta.columns.iter().map(|column| column.name).collect(),
                relation_keys: meta
                    .columns
                    .iter()
                    .filter(|column| !column.relations.is_empty())
                    .map(|column| column.name)
                    .collect(),
                parent_key: #parent_key,
                tenant_key: match tenant_ownership() {
                    ::halogen::tenancy::TenantOwnership::Owned {
                        by: ::halogen::tenancy::OwnedBy::Column(column),
                        ..
                    } => ::core::option::Option::Some(column),
                    _ => ::core::option::Option::None,
                },
                columns: columns
                    .into_iter()
                    .map(|column| ::halogen::macro_support::DatabaseColumn {
                        name: column.name,
                        nullable: column.nullable,
                    })
                    .collect(),
                indexes: connection
                    .schema()
                    .indexes(meta.table)
                    .await?
                    .into_iter()
                    .map(|index| ::halogen::macro_support::DatabaseIndex {
                        columns: index.columns,
                        unique: index.unique || index.primary,
                    })
                    .collect(),
                foreign_keys: connection
                    .schema()
                    .foreign_keys(meta.table)
                    .await?
                    .into_iter()
                    .map(|key| key.columns)
                    .collect(),
                rows,
                pagination: self.table.pagination_mode(),
                is_projected: #is_projected,
                policy: ::std::vec![#(#abilities),*],
            })
        }))
    }
}

/// The code of the form's `#[belongs_to_many]` fields, which link records through their relation's
/// join table after the write, rather than writing a column.
struct Links {
    /// The fields' names, which are the relations'.
    names: Vec<LitStr>,
    /// `linked`, `take_links` and `sync_links`.
    fns: TokenStream,
    /// The statement of `validate` that adds the keys that an edited record links to its JSON.
    link_stored: TokenStream,
    /// The statements of `validate` that check that each key a field adds exists, when the panel has
    /// no resource of its related model, whose scope `check_relationships` checks.
    check_exists: TokenStream,
    /// `relationships`' `(field, TypeId)` pairs.
    types: Vec<TokenStream>,
    /// The statements of a save that take the fields' keys from the input, then sync them on a create
    /// or an update, and add what the sync changed to the event's `changes`.
    take: TokenStream,
    sync_create: TokenStream,
    sync_update: TokenStream,
    add_changes: TokenStream,
    /// The statements of `form_record` and of a conflict that add the keys that the record links to
    /// its JSON.
    link_record: TokenStream,
    link_theirs: TokenStream,
}

fn links(resource: &Ident, many: &[ManyRelationship]) -> Links {
    let names: Vec<LitStr> = many
        .iter()
        .map(|many| LitStr::new(&many.relation.unraw().to_string(), many.relation.span()))
        .collect();
    let model_key = |related: &syn::Path| quote_spanned!(related.span()=> <#related as ::laravel::model::Model>::Key);
    let each = |body: &dyn Fn(&LitStr, &ManyRelationship) -> TokenStream| -> Vec<TokenStream> {
        names.iter().zip(many).map(|(name, many)| body(name, many)).collect()
    };
    if many.is_empty() {
        return Links {
            names,
            fns: TokenStream::new(),
            link_stored: TokenStream::new(),
            check_exists: TokenStream::new(),
            types: Vec::new(),
            take: TokenStream::new(),
            sync_create: TokenStream::new(),
            sync_update: TokenStream::new(),
            add_changes: TokenStream::new(),
            link_record: TokenStream::new(),
            link_theirs: TokenStream::new(),
        };
    }
    // The relation's method, as a function that returns a `ManyToMany`, which only a
    // `#[belongs_to_many]` relation's does: any other is one type error, at the relation.
    let many_to_many = |relation: &Ident, related: &syn::Path| {
        quote_spanned!(relation.span()=>
            let relation: fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, #related, _> =
                ResourceModel::#relation;
        )
    };
    let linked = each(&|name, ManyRelationship { relation, related, .. }| {
        let many_to_many = many_to_many(relation, related);
        quote_spanned!(related.span()=> {
            #many_to_many
            let key = <#related as ::laravel::model::Model>::META.key;
            let keys = relation(record).query().order_by(key).pluck(key).await?;
            linked.insert(
                ::std::string::String::from(#name),
                Value::Array(keys.iter().map(|key| Value::String(::std::string::ToString::to_string(key))).collect()),
            );
        })
    });
    let sync = each(&|name, ManyRelationship { relation, related, .. }| {
        let key = model_key(related);
        let many_to_many = many_to_many(relation, related);
        quote_spanned!(related.span()=>
            if let ::core::option::Option::Some(::core::option::Option::Some(keys)) = links.next() {
                #many_to_many
                let column = <#related as ::laravel::model::Model>::META.key;
                let current_keys = async || -> ::laravel::Result<Value> {
                    let keys = relation(record).query().order_by(column).pluck(column).await?;
                    ::core::result::Result::Ok(Value::Array(
                        keys.iter().map(|key| Value::String(::std::string::ToString::to_string(key))).collect(),
                    ))
                };
                let old = if created { Value::Null } else { current_keys().await? };
                let keys = keys
                    .iter()
                    .map(|key| ::halogen::macro_support::parse_key::<#key>(key))
                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?;
                relation(record).sync(keys).await?;
                let new = current_keys().await?;
                if old != new {
                    changes.push(::halogen::events::FieldChange {
                        field: ::std::string::String::from(#name),
                        old,
                        new,
                    });
                }
            }
        )
    });
    let fns = quote! {
        /// The keys of the records that each `#[belongs_to_many]` field's relation links to
        /// `record`, as text, by field.
        async fn linked(record: &ResourceModel) -> ::laravel::Result<Map<::std::string::String, Value>> {
            let mut linked = Map::new();
            #(#linked)*
            ::core::result::Result::Ok(linked)
        }

        /// Adds the keys that `model` links through each of the form's `#[belongs_to_many]` fields
        /// to `record`, its JSON.
        async fn add_links(resource: &#resource, model: &ResourceModel, record: &mut Value) -> ::laravel::Result<()> {
            if let Value::Object(record) = record {
                for (name, keys) in linked(model).await? {
                    if resource.form.fields().any(|field| field.name() == name) {
                        record.insert(name, keys);
                    }
                }
            }
            ::core::result::Result::Ok(())
        }

        /// The keys that the input links through each `#[belongs_to_many]` field, in `form()`'s
        /// order: `None` for a field that it doesn't write.
        fn take_links(
            form: &mut ::halogen::macro_support::FormInput,
        ) -> ::std::vec::Vec<::core::option::Option<::std::vec::Vec<::std::string::String>>> {
            ::std::vec![#(form.take::<::halogen::macro_support::RelatedKeys>(#names)),*]
        }

        /// Links `record`, which the save `created` or updated, to exactly the records of `links`,
        /// which `take_links` took, through each relation's `sync`, inside the save's transaction.
        /// Returns the changes of the fields whose keys changed, for the write's event: their keys
        /// before, `null` on a create, and after.
        async fn sync_links(
            record: &ResourceModel,
            links: ::std::vec::Vec<::core::option::Option<::std::vec::Vec<::std::string::String>>>,
            created: bool,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let mut links = links.into_iter();
            let mut changes = ::std::vec::Vec::new();
            #(#sync)*
            ::core::result::Result::Ok(changes)
        }
    };
    let check_exists = each(&|name, ManyRelationship { related, .. }| {
        quote_spanned!(related.span()=>
            if !related.iter().any(|(field, _)| *field == #name) {
                let keys = input.attached(#name, stored.as_ref()).unwrap_or_default();
                if !finds_every_key(#related::query(), &keys).await? {
                    return ::core::result::Result::Err(::halogen::macro_support::invalid_choice(form, #name));
                }
            }
        )
    });
    let types = each(
        &|name, ManyRelationship { related, .. }| quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>())),
    );
    Links {
        fns,
        link_stored: quote! {
            if let (::core::option::Option::Some(record), ::core::option::Option::Some(stored)) = (record, stored.as_mut()) {
                stored.extend(linked(record).await?);
            }
        },
        check_exists: quote!(#(#check_exists)*),
        types,
        take: quote!(let links = take_links(&mut form);),
        sync_create: quote!(let link_changes = sync_links(&record, links, true).await?;),
        sync_update: quote!(let link_changes = sync_links(&record, links, false).await?;),
        add_changes: quote!(changes.extend(link_changes);),
        link_record: quote!(add_links(resource, model, &mut record).await?;),
        // A conflict's record holds the keys, so that merging it never sends back keys that another
        // save changed.
        link_theirs: quote!(add_links(self, &record, &mut theirs).await?;),
        names,
    }
}

/// The `EntryRelation` that an infolist's relationship entry shows: a column of its related records,
/// read from their JSON as a relation column's is, or the records themselves.
fn entry_relation(entry: &EntryRelation) -> TokenStream {
    let span = entry.relation.span();
    let relation = &entry.relation;
    let key = LitStr::new(&entry.key(), span);
    match &entry.column {
        Some(RelatedColumn { model, column }) => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::column(
                ResourceModel::#relation,
                #model::#column,
                #key,
                |model: &ResourceModel| {
                    ::halogen::json::to_value(model.#relation.try_loaded()).map_or(Value::Null, ::halogen::macro_support::to_wire)
                },
            )
        ),
        None => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::records(
                ResourceModel::#relation,
                #key,
                |model: &ResourceModel| model.#relation.try_loaded().unwrap_or_default(),
            )
        ),
    }
}

/// `load_entry_relations`, which loads the relations that the infolist's relationship entries show
/// into the record of the View page, one query each, when the page shows them, and `entry_relations`,
/// which names them with their related models. A relation whose related model has a resource in the
/// panel loads through it, as a relationship column or select does: only the records of its `query`
/// scope, and none for a user whom its policy doesn't allow to `view_any`.
fn load_entry_relations(user: &syn::Path, entries: &[EntryRelation]) -> TokenStream {
    let mut relations: Vec<&Ident> = Vec::new();
    for entry in entries {
        if !relations.contains(&&entry.relation) {
            relations.push(&entry.relation);
        }
    }
    let name = |relation: &Ident| LitStr::new(&relation.unraw().to_string(), relation.span());
    let loads = relations.iter().map(|relation| {
        let name = name(relation);
        quote_spanned!(relation.span()=>
            if infolist.shows_relation(ResourceModel::#relation, section) {
                match related.iter().find(|(relation, _)| *relation == #name) {
                    ::core::option::Option::Some((_, resource)) => {
                        if resource.can_view_any(user).await? {
                            let scoped = ::laravel::model::Relation::query(ResourceModel::#relation, |query| {
                                resource.scope(user, ::halogen::relation_manager::ModelQuery::new(query)).downcast()
                            });
                            ::laravel::model::ModelList::load(::core::slice::from_mut(&mut *model), scoped).await?;
                        } else {
                            // The resource's own query may have loaded the relation already.
                            model.#relation = ::core::default::Default::default();
                        }
                    }
                    ::core::option::Option::None => {
                        ::laravel::model::ModelList::load(::core::slice::from_mut(&mut *model), ResourceModel::#relation)
                            .await?;
                    }
                }
            }
        )
    });
    let types = relations.iter().map(|relation| {
        let name = name(relation);
        quote_spanned!(relation.span()=> (#name, related_model(ResourceModel::#relation)))
    });
    let related_model = (!relations.is_empty()).then(|| {
        quote! {
            fn related_model<R: ::laravel::model::Relation<ResourceModel>>(_: R) -> ::core::any::TypeId {
                ::core::any::TypeId::of::<R::Related>()
            }
        }
    });
    quote! {
        /// Loads into the record the relations that the infolist's relationship entries show with the
        /// record, or with the lazy section whose key is `section`, through their related models'
        /// resources in `related`.
        async fn load_entry_relations(
            model: &mut ResourceModel,
            infolist: &::halogen::entries::Infolist<ResourceModel>,
            section: ::core::option::Option<&str>,
            user: ::core::option::Option<&#user>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<()> {
            let _ = (&model, infolist, section, user, related);
            #(#loads)*
            ::core::result::Result::Ok(())
        }

        /// The relations of the infolist's relationship entries, with their related models.
        fn entry_relations() -> ::std::vec::Vec<(&'static str, ::core::any::TypeId)> {
            #related_model
            ::std::vec![#(#types),*]
        }
    }
}

/// The code of a table's relation columns.
struct Relations {
    /// The `RelationKey`s that name the columns, which `new` builds the table with.
    keys: Vec<TokenStream>,
    /// `eager`, `relation_values`, `order`, `joined`, `sort_target` and `sort_load`, and the helpers
    /// they and `search_condition` call.
    fns: TokenStream,
    /// The branches of `sort_value` for the relationships' columns and the counts.
    sort_values: TokenStream,
    /// The checks that `new` runs on the built table: that a relationship's sortable column has a
    /// `#[belongs_to]` relation, whose foreign key the record holds.
    boot_checks: TokenStream,
    /// The branches of `is_nullable` for the relationships' columns.
    nullable: TokenStream,
    /// The branches of `is_text` for the relationships' columns.
    texts: TokenStream,
    /// The names of the count columns, which a cursor can't hold.
    counts: Vec<LitStr>,
    /// The branches of `search_condition` for the relationships' columns.
    searches: Vec<TokenStream>,
    /// The names of the relationships' columns, which a search can look in.
    search_keys: Vec<LitStr>,
}

/// The code that loads, reads, searches and sorts the table's relation columns, and loads and reads
/// the export's `exported` ones, which the table doesn't show. Each column's value comes from its
/// relation field, as in `post.comments.count()`, so a model's `serde(rename_all)` doesn't change its
/// key. A column's relation is the field and the relation method of its name.
fn relations(resource: &Ident, columns: &[RelationColumn], exported: &[RelationColumn]) -> Relations {
    let mut keys = Vec::new();
    let mut loads = Vec::new();
    let mut values = Vec::new();
    let mut searches = Vec::new();
    let mut search_keys = Vec::new();
    let mut joins = Vec::new();
    let mut targets = Vec::new();
    let mut sort_loads = Vec::new();
    let mut sort_values = Vec::new();
    let mut checks = Vec::new();
    let mut nullable = Vec::new();
    let mut texts = Vec::new();
    let mut counts = Vec::new();
    let exported = exported
        .iter()
        .filter(|column| columns.iter().all(|shown| shown.key() != column.key()));
    for (column, is_table) in columns
        .iter()
        .map(|column| (column, true))
        .chain(exported.map(|column| (column, false)))
    {
        let span = column.span();
        let relation = &column.relation;
        let relation_name = LitStr::new(&relation.unraw().to_string(), span);
        let key = LitStr::new(&column.key(), span);
        let name = |related: &RelatedColumn| {
            let RelatedColumn { model, column } = related;
            quote_spanned!(span=> ::laravel::model::Column::name(&#model::#column))
        };
        let (value, load, read) = match &column.value {
            RelationValue::Column(related) => {
                let title = name(related);
                (
                    quote!(Column(#title)),
                    quote_spanned!(span=> with(ResourceModel::#relation)),
                    // A relation to many records, such as tags, holds the column of each.
                    quote_spanned!(span=>
                        ::halogen::macro_support::to_wire(match ::halogen::json::to_value(model.#relation.try_loaded())? {
                            Value::Array(related) => Value::Array(
                                related
                                    .iter()
                                    .map(|related| related.get(#title).cloned().unwrap_or(Value::Null))
                                    .collect(),
                            ),
                            related => related.get(#title).cloned().unwrap_or(Value::Null),
                        })
                    ),
                )
            }
            RelationValue::Count => (
                quote!(Count),
                quote_spanned!(span=> with_count(ResourceModel::#relation)),
                quote_spanned!(span=> Value::from(model.#relation.count())),
            ),
            RelationValue::Exists => (
                quote!(Exists),
                quote_spanned!(span=> with_exists(ResourceModel::#relation)),
                quote_spanned!(span=> Value::from(model.#relation.exists())),
            ),
            RelationValue::Sum(related @ RelatedColumn { model, column }) => (
                {
                    let column = name(related);
                    quote!(Sum(#column))
                },
                quote_spanned!(span=> with_sum(ResourceModel::#relation, #model::#column)),
                quote_spanned!(span=> ::halogen::macro_support::to_wire(::halogen::json::to_value(model.#relation.sum(#model::#column))?)),
            ),
            RelationValue::Avg(related @ RelatedColumn { model, column }) => (
                {
                    let column = name(related);
                    quote!(Avg(#column))
                },
                quote_spanned!(span=> with_avg(ResourceModel::#relation, #model::#column)),
                quote_spanned!(span=> ::halogen::json::to_value(model.#relation.avg(#model::#column))?),
            ),
        };
        keys.push(quote_spanned!(span=>
            ::halogen::table::RelationKey::new(ResourceModel::#relation, ::halogen::table::RelationValue::#value, #key)
        ));
        loads.push(quote!(if shown.contains(&#key) { builder = builder.#load; }));
        values.push(quote! {
            if shown.contains(&#key) {
                values.insert(::std::string::String::from(#key), #read);
            }
        });
        if !is_table {
            continue;
        }
        match &column.value {
            RelationValue::Column(RelatedColumn { model, column }) => {
                searches.push(quote_spanned!(span=>
                    if name == #key {
                        return (&Related(ResourceModel::#relation, #model::#column, #model::query()))
                            .contains(#relation_name, term, folded, mode)
                            .await;
                    }
                ));
                search_keys.push(key.clone());
                // Joined under the column's name, so that a relation to the model's own table, or
                // two relations to one table, don't clash.
                joins.push(quote_spanned!(span=>
                    if name == #key {
                        let related = <#model as ::laravel::model::Model>::META;
                        let foreign = foreign_key(#relation_name).map_or("", |field| field.name);
                        return builder.left_join(
                            ::std::format!("{} as {}", related.table, #key),
                            ::laravel::db::col(::std::format!("{}.{}", #key, related.key.name())).eq(column(foreign)),
                        );
                    }
                ));
                targets.push(quote_spanned!(span=>
                    if name == #key {
                        let column = ::std::format!("{}.{}", #key, ::laravel::model::Column::name(&#model::#column));
                        return collated(&column, name, ordering);
                    }
                ));
                sort_loads.push(quote_spanned!(span=>
                    if name == #key {
                        return builder.with(ResourceModel::#relation);
                    }
                ));
                sort_values.push(quote_spanned!(span=>
                    if name == #key {
                        let ::core::option::Option::Some(related) = model.#relation.try_loaded() else {
                            return ::core::result::Result::Err(::laravel::Error::msg(::std::format!(
                                "{} can't page after a record by `{name}` without its related record",
                                ::core::stringify!(#resource),
                            )));
                        };
                        let title = ::laravel::model::Column::name(&#model::#column);
                        let value = ::halogen::json::to_value(related)?.get(title).cloned().unwrap_or(Value::Null);
                        return ::core::result::Result::Ok((&&Filtered(#model::#column)).literal(value));
                    }
                ));
                checks.push(quote! {
                    if name == #key && foreign_key(#relation_name).is_none() {
                        problems.push(::std::format!(
                            "{} can't sort by `{name}`: a table sorts by a related record's column through a \
                             `#[belongs_to]` relation, whose foreign key the record holds",
                            ::core::stringify!(#resource),
                        ));
                    }
                });
                // A record without a related record has NULL in the joined column.
                nullable.push(quote_spanned!(span=>
                    if column == #key {
                        return (&Nullable(#model::#column)).is_nullable()
                            || foreign_key(#relation_name).is_none_or(|field| !field.required);
                    }
                ));
                texts.push(quote_spanned!(span=>
                    if column == #key {
                        return (&Texts(#model::#column)).is_text();
                    }
                ));
            }
            RelationValue::Count => {
                targets.push(quote_spanned!(span=>
                    if name == #key {
                        return ::laravel::db::expr(::laravel::model::Relation::count(ResourceModel::#relation));
                    }
                ));
                sort_loads.push(quote_spanned!(span=>
                    if name == #key {
                        return builder.with_count(ResourceModel::#relation);
                    }
                ));
                sort_values.push(quote_spanned!(span=>
                    if name == #key {
                        return ::core::result::Result::Ok(::core::option::Option::Some(
                            ::laravel::db::expr(model.#relation.count()),
                        ));
                    }
                ));
                counts.push(key.clone());
            }
            RelationValue::Exists | RelationValue::Sum(_) | RelationValue::Avg(_) => {}
        }
    }

    let has_relationships = !searches.is_empty();
    let search_helpers = has_relationships.then(|| {
        quote! {
            // A relationship's column, which a search looks in through its relation when it is
            // text, told apart as `Lookup` does, with a query of the related model.
            struct Related<R, N: ::laravel::model::Model, T>(R, ::laravel::model::Column<N, T>, ::laravel::db::Builder<N>);

            // The related column is named alone, which the related model's query reads from its own
            // table, even when the relation relates the model's table to itself.
            trait SearchesText {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model> SearchesText
                for Related<R, N, ::std::string::String>
            {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                    related_matches(self.0, &self.2, relation, matches).await.map(::core::option::Option::Some)
                }
            }

            impl<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model> SearchesText
                for Related<R, N, ::core::option::Option<::std::string::String>>
            {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                    related_matches(self.0, &self.2, relation, matches).await.map(::core::option::Option::Some)
                }
            }

            trait SearchesNothing {
                async fn contains(
                    &self,
                    relation: &str,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<R, N: ::laravel::model::Model, T> SearchesNothing for &Related<R, N, T> {
                async fn contains(
                    &self,
                    _: &str,
                    _: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            }

            /// The records whose related record through `relation` meets `matches`. Through a
            /// `#[belongs_to]` relation, the related records' keys come first, so that the foreign
            /// key's index finds the records, beside the search's other columns, as `fk in (keys)`;
            /// past `MAX_RELATED_MATCHES` of them, and through any other relation, a subquery finds
            /// the records.
            async fn related_matches<R: ::laravel::model::Relation<ResourceModel>, N: ::laravel::model::Model>(
                relation: R,
                related: &::laravel::db::Builder<N>,
                name: &str,
                matches: ::laravel::db::Condition,
            ) -> ::laravel::Result<::laravel::db::Condition> {
                let max = ::halogen::table::MAX_RELATED_MATCHES;
                if let ::core::option::Option::Some(foreign) = foreign_key(name) {
                    let keys: ::std::vec::Vec<N::Key> = ::core::clone::Clone::clone(related)
                        .filter(::core::clone::Clone::clone(&matches))
                        .limit(max + 1)
                        .pluck(<N as ::laravel::model::Model>::META.key)
                        .await?;
                    if keys.len() as u64 <= max {
                        return ::core::result::Result::Ok(column(foreign.name).is_in(keys));
                    }
                }
                ::core::result::Result::Ok(::laravel::model::Relation::exists_where(relation, matches))
            }

            /// The column that holds the foreign key of the model's `#[belongs_to]` relation of
            /// that name.
            fn foreign_key(relation: &str) -> ::core::option::Option<&'static ::laravel::model::Field<ResourceModel>> {
                <ResourceModel as ::laravel::model::Model>::META
                    .columns
                    .iter()
                    .find(|column| column.relations.iter().any(|name| *name == relation))
            }
        }
    });
    let (eager, read) = if loads.is_empty() {
        (
            quote!(let _ = shown;),
            quote! {
                let _ = (model, shown);
                ::core::result::Result::Ok(Map::new())
            },
        )
    } else {
        (
            quote! {
                let mut builder = builder;
                #(#loads)*
            },
            quote! {
                let mut values = Map::new();
                #(#values)*
                ::core::result::Result::Ok(values)
            },
        )
    };
    let fns = quote! {
        /// Loads the relations, or their aggregates, of the relation columns that the table or the
        /// export shows.
        fn eager(
            builder: ::laravel::db::Builder<ResourceModel>,
            shown: &[&str],
        ) -> ::laravel::db::Builder<ResourceModel> {
            #eager
            builder
        }

        /// The values of the relation columns that the table or the export shows, by name, from the
        /// record's loaded relations.
        fn relation_values(
            model: &ResourceModel,
            shown: &[&str],
        ) -> ::laravel::Result<Map<::std::string::String, Value>> {
            #read
        }

        /// Orders the records by the column `name`: a relationship's column by joining its table,
        /// and a count by its subquery.
        fn order(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
            direction: ::laravel::db::Direction,
            ordering: ::core::option::Option<Ordering>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            let builder = joined(builder, name);
            ordered(builder, sort_target(name, ordering), name, direction, ordering)
        }

        /// `builder` with what a sort by the column `name` reads: a relationship's related table,
        /// joined under the column's name.
        fn joined(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
        ) -> ::laravel::db::Builder<ResourceModel> {
            #(#joins)*
            let _ = name;
            builder
        }

        /// What a sort by the column `name` orders by: a relationship's joined column, a count's
        /// subquery, or the model's column, as `collated` compares it.
        fn sort_target(name: &str, ordering: ::core::option::Option<Ordering>) -> ::laravel::db::Expr {
            #(#targets)*
            collated(&qualified(name), name, ordering)
        }

        /// `builder` loading what `sort_value` reads of the column `name`: a relationship's related
        /// record, or a count.
        fn sort_load(
            builder: ::laravel::db::Builder<ResourceModel>,
            name: &str,
        ) -> ::laravel::db::Builder<ResourceModel> {
            #(#sort_loads)*
            let _ = name;
            builder
        }

        #search_helpers
    };
    let boot_checks = has_relationships.then(|| {
        quote! {
            for name in table.sortable_columns() {
                #(#checks)*
            }
        }
    });
    Relations {
        keys,
        fns,
        sort_values: quote!(#(#sort_values)*),
        boot_checks: boot_checks.unwrap_or_default(),
        nullable: quote!(#(#nullable)*),
        texts: quote!(#(#texts)*),
        counts,
        searches,
        search_keys,
    }
}

/// `search_condition`, which matches a term of the search in a searchable column, `is_text_column`,
/// which tells the text columns that a full-text search looks in, and `can_search`, which tells the
/// columns it knows. A relationship's column matches through its relation, a text column with
/// `text_matches`, and any other column when the term decodes as its type and equals its value, an
/// exact match that an index finds. Each of the model's `columns` is told apart by its type, as
/// `Lookup` does, so the macro never writes a type.
fn search(relation_searches: &[TokenStream], relation_keys: &[LitStr], columns: &[Ident]) -> TokenStream {
    let helpers = (!columns.is_empty()).then(|| {
        quote! {
            struct Searched<T>(::laravel::model::Column<ResourceModel, T>);

            trait MatchesText {
                fn is_text(&self) -> bool {
                    true
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl MatchesText for &&Searched<::std::string::String> {
                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let column = qualified(::laravel::model::Column::name(&self.0));
                    ::core::result::Result::Ok(::core::option::Option::Some(text_matches(&column, term, folded, mode)?))
                }
            }

            impl MatchesText for &&Searched<::core::option::Option<::std::string::String>> {
                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let column = qualified(::laravel::model::Column::name(&self.0));
                    ::core::result::Result::Ok(::core::option::Option::Some(text_matches(&column, term, folded, mode)?))
                }
            }

            trait MatchesValue {
                fn is_text(&self) -> bool {
                    false
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            // A number or a key decodes from the term as JSON, and an enum or a UUID as a string.
            // A term that decodes as `null` matches nothing, rather than the rows without a value.
            impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>>
                MatchesValue for &Searched<T>
            {
                fn condition(
                    &self,
                    term: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let decoded = ::halogen::json::from_value::<T>(Value::String(::std::string::String::from(term)))
                        .or_else(|_| ::halogen::json::from_str(term));
                    let ::core::result::Result::Ok(value) = decoded else {
                        return ::core::result::Result::Ok(::core::option::Option::None);
                    };
                    let value: ::laravel::db::Value<'static> = value.into();
                    let condition = (!is_null(&value)).then(|| column(::laravel::model::Column::name(&self.0)).eq(value));
                    ::core::result::Result::Ok(condition)
                }
            }

            trait MatchesNothing {
                fn is_text(&self) -> bool {
                    false
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<T> MatchesNothing for Searched<T> {
                fn condition(
                    &self,
                    _: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            }
        }
    });
    quote! {
        /// The condition that the term `term` of a search puts on the searchable column `name`, or
        /// `None` when no value of the column can match it. A text column's ignores case and accents
        /// when `folded`, and matches through a trigram index in `mode`'s `Trigram`.
        async fn search_condition(
            name: &str,
            term: &str,
            folded: bool,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            let _ = (name, term, folded, mode);
            #(#relation_searches)*
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return (&&&Searched(ResourceModel::#columns)).condition(term, folded, mode);
                }
            )*
            ::core::result::Result::Ok(::core::option::Option::None)
        }

        /// Whether the searchable column `name` is one of the model's text columns, which a
        /// full-text search looks in.
        fn is_text_column(name: &str) -> bool {
            let _ = name;
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return (&&&Searched(ResourceModel::#columns)).is_text();
                }
            )*
            false
        }

        /// Whether `search_condition` knows the column `name`: a column that `table()` names as
        /// `Model::field`, or a relationship's column.
        fn can_search(name: &str) -> bool {
            [#(#relation_keys,)* #(::laravel::model::Column::name(&ResourceModel::#columns)),*].contains(&name)
        }

        #helpers
    }
}

/// `engine_searched`, which keeps the records that the model's search engine finds for a search, at
/// most `MAX_ENGINE_RESULTS` of them, and tells whether it found more. Only a `table()` that names
/// `SearchMode::Engine` searches the engine, through the model's own `search`, which
/// `#[model(searchable)]` generates, so that a model that isn't searchable fails to compile there.
/// The search runs behind Halogen's `search` feature.
fn engine_search(table: &syn::ImplItemFn) -> syn::Result<TokenStream> {
    let Some(path) = engine_mode(table) else {
        return Ok(quote! {
            /// Whether the table searches the model's search engine.
            const SEARCHES_ENGINE: bool = false;

            async fn engine_searched(
                builder: ::laravel::db::Builder<ResourceModel>,
                _: &::halogen::table::Table<ResourceModel>,
                _: &str,
            ) -> ::laravel::Result<(::laravel::db::Builder<ResourceModel>, bool)> {
                ::core::result::Result::Ok((builder, false))
            }
        });
    };
    if !cfg!(feature = "search") {
        return Err(syn::Error::new_spanned(
            path,
            "`SearchMode::Engine` searches through `laravel::search`: enable Halogen's `search` feature",
        ));
    }
    Ok(quote_spanned! {path.span()=>
        /// Whether the table searches the model's search engine.
        const SEARCHES_ENGINE: bool = true;

        async fn engine_searched(
            builder: ::laravel::db::Builder<ResourceModel>,
            table: &::halogen::table::Table<ResourceModel>,
            search: &str,
        ) -> ::laravel::Result<(::laravel::db::Builder<ResourceModel>, bool)> {
            if table.search_terms(search).is_empty() {
                return ::core::result::Result::Ok((builder, false));
            }
            let max = ::halogen::table::MAX_ENGINE_RESULTS;
            let mut keys = ResourceModel::search(search.trim()).limit(max + 1).keys().await?;
            let capped = keys.len() as u64 > max;
            keys.truncate(max as usize);
            let key = <ResourceModel as ::laravel::model::Model>::META.key;
            ::core::result::Result::Ok((builder.filter(key.is_in(keys)), capped))
        }
    })
}

/// The path of `SearchMode::Engine` in `table()`, when the table names it.
fn engine_mode(table: &syn::ImplItemFn) -> Option<syn::ExprPath> {
    struct Engine(Option<syn::ExprPath>);

    impl<'ast> Visit<'ast> for Engine {
        fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
            if let [.., mode, variant] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && mode.ident == "SearchMode"
                && variant.ident == "Engine"
            {
                self.0.get_or_insert_with(|| path.clone());
            }
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut engine = Engine(None);
    engine.visit_impl_item_fn(table);
    engine.0
}

/// The global search's code: the items beside the resource, and its methods of `Resource`.
struct GlobalSearchCode {
    items: TokenStream,
    methods: TokenStream,
}

/// The hooks that tune a resource's global search, each an optional function of its `impl`.
const GLOBAL_SEARCH_HOOKS: [&str; 5] = [
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
];

/// The resource's global search (P12), which `globally_searchable_attributes` opts into: its
/// columns, typed against the model and its `#[belongs_to]` relations, and `global_search`, which
/// searches as the list does and keeps the records the policy lets the user `view` or `update`.
fn global_search(args: &Args, resource: &Ident, items: &[ImplItem], is_manager: bool) -> syn::Result<GlobalSearchCode> {
    let user = &args.user;
    let hook = |name: &str| {
        items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let Some(global) = &args.global_search else {
        if let Some(function) = GLOBAL_SEARCH_HOOKS.iter().find_map(|name| hook(name)) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                "this hook tunes the global search, which the resource opts into with \
                 `globally_searchable_attributes = [..]`",
            ));
        }
        return Ok(GlobalSearchCode {
            items: TokenStream::new(),
            methods: TokenStream::new(),
        });
    };
    // The engine matches a term in every text field of the model's index, so the search asks it only
    // when each of those is a column that the user may search, and otherwise searches the columns.
    let engine_covers = match hook("table").and_then(engine_mode) {
        Some(_) => quote! {
            ::laravel::search::Index::of::<ResourceModel>()
                .fields
                .iter()
                .filter(|field| field.text.is_some())
                .all(|field| {
                    columns
                        .iter()
                        .any(|column| column.relation().is_none() && column.name() == field.name)
                })
        },
        None => quote!(false),
    };
    if is_manager {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "a relation manager's records are searched through their own resource",
        ));
    }
    if let Some(parent) = &args.parent {
        return Err(syn::Error::new_spanned(
            parent,
            "a nested resource's records live under their parent record, whose own resource is the one \
             the global search finds",
        ));
    }
    for name in GLOBAL_SEARCH_HOOKS {
        if let Some(function) = hook(name)
            && function.sig.asyncness.is_some()
        {
            return Err(syn::Error::new_spanned(
                function.sig.asyncness,
                format!("`{name}` reads the record or builds the query rather than running it, so it isn't `async`"),
            ));
        }
    }
    let call = |name: &str, arguments: TokenStream, default: TokenStream| match hook(name) {
        Some(function) => {
            let name = &function.sig.ident;
            quote_spanned!(name.span()=> #resource::#name(#arguments))
        }
        None => default,
    };
    let mut columns = Vec::new();
    let mut belongs_to = Vec::new();
    let mut relation_conditions = Vec::new();
    for column in &global.columns {
        match column {
            GlobalColumn::Model(column) => columns.push(quote_spanned!(column.span()=>
                ::halogen::global_search::GlobalSearchColumn::new::<ResourceModel, _>(ResourceModel::#column)
            )),
            GlobalColumn::Relation { relation, related } => {
                let crate::columns::RelatedColumn { model, column } = related;
                let name = LitStr::new(&relation.unraw().to_string(), relation.span());
                columns.push(quote_spanned!(relation.span()=>
                    ::halogen::global_search::GlobalSearchColumn::relationship::<ResourceModel, _, _, _>(
                        ResourceModel::#relation,
                        #name,
                        #model::#column,
                    )
                ));
                // A `#[belongs_to]` relation holds one related record, whose column a record
                // matches; any other kind of relation fails to compile here.
                belongs_to.push(quote_spanned!(relation.span()=>
                    let _: &::laravel::model::BelongsTo<_> = &model.#relation;
                ));
                relation_conditions.push(quote_spanned!(relation.span()=>
                    if column.relation() == ::core::option::Option::Some(#name)
                        && column.name() == ::laravel::model::Column::name(&#model::#column)
                    {
                        return (&GlobalRelated(ResourceModel::#relation, #model::#column)).condition(term, folded, mode);
                    }
                ));
            }
        }
    }
    let limit = global
        .results_limit
        .as_ref()
        .map(|limit| quote!(.results_limit(#limit)));
    let sort = global.sort.as_ref().map(|sort| quote!(.sort(#sort)));
    let split = global.split_terms.map(|split| quote!(.split_terms(#split)));
    let modify = call(
        "modify_global_search_query",
        quote!(builder, search),
        quote!({
            let _ = search;
            builder
        }),
    );
    let title = call(
        "global_search_result_title",
        quote!(record),
        quote!(::halogen::Resource::<#user>::record_title(self, record)?),
    );
    let details = call(
        "global_search_result_details",
        quote!(record),
        quote!(::std::vec::Vec::new()),
    );
    let url = call(
        "global_search_result_url",
        quote!(record),
        quote!(::core::option::Option::None),
    );
    let actions = call(
        "global_search_result_actions",
        TokenStream::new(),
        quote!(::std::vec::Vec::new()),
    );
    let has_view = args.view;
    let belongs_to = (!belongs_to.is_empty()).then(|| {
        quote! {
            let _ = |model: &ResourceModel| {
                #(#belongs_to)*
            };
        }
    });
    let items = quote! {
        impl #resource {
            /// The resource's global search, as its arguments declare it.
            fn global_search_of() -> ::halogen::global_search::GlobalSearch<ResourceModel> {
                #belongs_to
                ::halogen::global_search::GlobalSearch::new([#(#columns),*]) #limit #sort #split
            }
        }

        /// A related column of the global search, which matches a term through its relation when it
        /// is text, told apart as `Lookup` does.
        struct GlobalRelated<R, N, T>(R, ::laravel::model::Column<N, T>);

        trait GlobalRelatedText {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
        }

        impl<R: ::laravel::model::Relation<ResourceModel>, N> GlobalRelatedText for GlobalRelated<R, N, ::std::string::String> {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                ::core::result::Result::Ok(::core::option::Option::Some(::laravel::model::Relation::exists_where(self.0, matches)))
            }
        }

        impl<R: ::laravel::model::Relation<ResourceModel>, N> GlobalRelatedText
            for GlobalRelated<R, N, ::core::option::Option<::std::string::String>>
        {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                let matches = text_matches(::laravel::model::Column::name(&self.1), term, folded, mode)?;
                ::core::result::Result::Ok(::core::option::Option::Some(::laravel::model::Relation::exists_where(self.0, matches)))
            }
        }

        trait GlobalRelatedNothing {
            fn condition(
                &self,
                term: &str,
                folded: bool,
                mode: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
        }

        impl<R, N, T> GlobalRelatedNothing for &GlobalRelated<R, N, T> {
            fn condition(
                &self,
                _: &str,
                _: bool,
                _: ::halogen::table::SearchMode,
            ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                ::core::result::Result::Ok(::core::option::Option::None)
            }
        }

        /// The condition that a term of the global search puts on the related column `column`.
        fn global_relation_condition(
            column: &::halogen::global_search::GlobalSearchColumn,
            term: &str,
            folded: bool,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            let _ = (column, term, folded, mode);
            #(#relation_conditions)*
            ::core::result::Result::Ok(::core::option::Option::None)
        }

        /// `builder`'s records that match each term of `search` in one of `columns`, the columns of
        /// `global` that the user may search, in the table's search mode: a full-text table's index,
        /// ordered by relevance, when `columns` hold the text columns that it covers, and the
        /// engine's records for a table that searches its model's search engine, when every field
        /// that the engine matches is one of `columns`.
        async fn global_searched(
            builder: ::laravel::db::Builder<ResourceModel>,
            table: &::halogen::table::Table<ResourceModel>,
            global: &::halogen::global_search::GlobalSearch<ResourceModel>,
            columns: &[::halogen::global_search::GlobalSearchColumn],
            search: &str,
        ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
            use ::halogen::table::SearchMode;
            let mode = table.searches_with();
            if SEARCHES_ENGINE && matches!(mode, SearchMode::Engine) && #engine_covers {
                return ::core::result::Result::Ok(engine_searched(builder, table, search).await?.0);
            }
            let index = global.full_text_columns(table, is_text_column);
            let terms = table.search_terms(search);
            let others: ::std::vec::Vec<&str> = columns
                .iter()
                .filter(|column| column.relation().is_none())
                .map(::halogen::global_search::GlobalSearchColumn::name)
                .filter(|name| index.as_ref().is_none_or(|index| !index.contains(name)))
                .collect();
            let related: ::std::vec::Vec<_> = columns.iter().filter(|column| column.relation().is_some()).collect();
            let term_mode = match mode {
                SearchMode::FullText | SearchMode::Engine => SearchMode::Contains,
                mode => mode,
            };
            let mut each_term = ::std::vec::Vec::new();
            for term in &terms {
                let mut conditions = ::std::vec::Vec::new();
                for name in &others {
                    conditions.extend(search_condition(name, term, table.is_search_folded(name), term_mode).await?);
                }
                for column in &related {
                    let key = ::std::format!("{}__{}", column.relation().unwrap_or_default(), column.name());
                    conditions.extend(global_relation_condition(column, term, table.is_search_folded(&key), term_mode)?);
                }
                each_term.push(::laravel::db::any(conditions));
            }
            let ::core::option::Option::Some(index) = index else {
                return ::core::result::Result::Ok(each_term.into_iter().fold(builder, |builder, condition| builder.filter(condition)));
            };
            let mut branches: ::std::vec::Vec<::laravel::db::Condition> =
                full_text_match(table, &index, &terms)?.into_iter().collect();
            if !others.is_empty() || !related.is_empty() {
                branches.push(::laravel::db::all(each_term));
            }
            let builder = builder.filter(::laravel::db::any(branches));
            ::core::result::Result::Ok(match relevance_in(table, &index, search)? {
                ::core::option::Option::Some((relevance, direction)) => builder.order_by(relevance.order(direction)),
                ::core::option::Option::None => builder,
            })
        }
    };
    let methods = quote! {
        fn is_globally_searchable(&self) -> bool {
            true
        }

        fn global_search_sort(&self) -> ::core::option::Option<i32> {
            #resource::global_search_of().sort_order()
        }

        fn global_search<'a>(
            &'a self,
            user: &'a #user,
            search: &'a str,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::schema::GlobalSearchResultGroup>> {
            ::std::boxed::Box::pin(async move {
                let global = #resource::global_search_of();
                let slug = ::halogen::Resource::<#user>::slug(self);
                let trace = ::halogen::macro_support::Trace::new(slug, "global_search");
                if !::halogen::Resource::<#user>::can_view_any(self, ::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let table = global.table(self.table.visible_to(::core::option::Option::Some(user)).await?);
                let columns = global.columns_for(&table);
                if columns.is_empty() || table.search_terms(search).is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let scope = self.current_scope();
                let builder = trashed_scope(scoped(user, scope), ::core::option::Option::None);
                let builder = global_searched(builder, &table, &global, &columns, search).await?;
                let builder = #modify.limit(global.limit());
                let records = trace.query(builder.get()).await?;
                let actions: ::std::vec::Vec<::halogen::action::UrlAction<ResourceModel>> = #actions;
                let mut results = ::std::vec::Vec::new();
                for record in &records {
                    let can_view = #has_view
                        && allows(scope, user, record, ::halogen::RecordAbility::View).await?.allowed();
                    let page = if can_view {
                        ::halogen::macro_support::RecordPage::View
                    } else if allows(scope, user, record, ::halogen::RecordAbility::Update).await?.allowed() {
                        ::halogen::macro_support::RecordPage::Edit
                    } else {
                        continue;
                    };
                    let page = <#resource as ::halogen::ModelResource>::record_url(record, page)?;
                    let title: ::std::string::String = #title;
                    let custom: ::core::option::Option<::std::string::String> = #url;
                    let details: ::std::vec::Vec<(&'static str, ::std::string::String)> = #details;
                    results.extend(global.result(slug, record, title, (page, custom), details, &actions));
                }
                ::core::result::Result::Ok(::core::option::Option::Some(::halogen::schema::GlobalSearchResultGroup {
                    resource: ::std::string::String::from(slug),
                    label: ::core::clone::Clone::clone(&self.labels.plural_model_label),
                    results,
                }))
            })
        }
    };
    Ok(GlobalSearchCode { items, methods })
}

/// The model's columns that `table()` names in the first argument of its calls of `method`: as `id`
/// and `slug` in `.searchable((Post::id, Post::slug))`, which adds them to the search,
/// `last_name` in `.sortable_by([Subscriber::last_name])`, or `published_at` in
/// `.default_sort(Post::published_at, SortDirection::Desc)`. A column's own `searchable()` takes no
/// argument.
fn named_columns(model: &syn::Path, table: &syn::ImplItemFn, method: &str) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        method: &'a str,
        columns: Vec<Ident>,
    }

    struct Columns<'a, 'b>(&'b mut Calls<'a>);

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            if call.method == self.method
                && let Some(first) = call.args.first()
            {
                Columns(self).visit_expr(first);
            }
            visit::visit_expr_method_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    impl<'ast> Visit<'ast> for Columns<'_, '_> {
        fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
            if let [.., model, column] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.0.model
                && !self.0.columns.contains(&column.ident)
            {
                self.0.columns.push(column.ident.clone());
            }
        }
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        method,
        columns: Vec::new(),
    };
    calls.visit_block(&table.block);
    calls.columns
}

/// The model's columns that `rules()` puts rules on, as `user_id` in
/// `Rules::new().field(Post::user_id, [..])`.
fn ruled_columns(model: &syn::Path, rules: &syn::ImplItemFn) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        columns: Vec<Ident>,
    }

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            if call.method == "field"
                && let Some(Expr::Path(path)) = call.args.first()
                && let [.., model, column] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.model
                && !self.columns.contains(&column.ident)
            {
                self.columns.push(column.ident.clone());
            }
            visit::visit_expr_method_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        columns: Vec::new(),
    };
    calls.visit_block(&rules.block);
    calls.columns
}

/// A method that applies a `QueryFilter` of the table, as in `#[filter("mine")] fn mine(..)`.
struct FilterMethod {
    name: LitStr,
    method: Ident,
    /// Whether the method takes `Option<&User>`, which a guest's list runs it with.
    takes_guests: bool,
}

/// The methods that `#[filter("name")]` marks (see [`named_methods`]).
fn filter_methods(items: &mut [ImplItem], signature: &str) -> syn::Result<Vec<FilterMethod>> {
    named_methods(items, Marked::FILTER, signature)
}

/// An attribute that names a method that the resource's table applies by name, as `#[filter("mine")]`.
struct Marked {
    /// The attribute: `filter`.
    attribute: &'static str,
    /// What the method applies, in the errors: `filter`.
    what: &'static str,
    /// A name for the errors' example: `mine`.
    example: &'static str,
}

impl Marked {
    const FILTER: Self = Self::new("filter", "filter", "mine");
    const SEARCH: Self = Self::new("search", "search", "full_text");
    const SORT: Self = Self::new("sort", "sort", "next_occurrence");
    const TAB: Self = Self::new("tab", "tab", "scheduled");
    const TERNARY: Self = Self::new("ternary", "ternary filter", "has_comments");

    const fn new(attribute: &'static str, what: &'static str, example: &'static str) -> Self {
        Self {
            attribute,
            what,
            example,
        }
    }
}

/// The methods that `marked`'s attribute marks, as in `#[filter("mine")]`, whose attributes it takes
/// off, since the compiler knows no such attribute. `signature` is such a method's, after its name,
/// for the errors.
fn named_methods(items: &mut [ImplItem], marked: Marked, signature: &str) -> syn::Result<Vec<FilterMethod>> {
    let Marked {
        attribute,
        what,
        example,
    } = marked;
    let mut methods: Vec<FilterMethod> = Vec::new();
    for item in items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let (marks, attrs) = std::mem::take(&mut function.attrs)
            .into_iter()
            .partition::<Vec<_>, _>(|attr| attr.path().is_ident(attribute));
        function.attrs = attrs;
        let ident = &function.sig.ident;
        let mut marks = marks.into_iter();
        let Some(mark) = marks.next() else {
            continue;
        };
        if let Some(extra) = marks.next() {
            return Err(syn::Error::new_spanned(
                extra,
                format!("a method applies one {what}: remove this `#[{attribute}]`"),
            ));
        }
        let name: LitStr = mark.parse_args().map_err(|error| {
            syn::Error::new(
                error.span(),
                format!("expected the {what}'s name, as in `#[{attribute}(\"{example}\")] fn {ident}{signature}`"),
            )
        })?;
        if let Some(asyncness) = function.sig.asyncness {
            return Err(syn::Error::new_spanned(
                asyncness,
                format!(
                    "a {what} builds the query rather than running it, so it isn't `async`: `fn {ident}{signature}`"
                ),
            ));
        }
        if methods.iter().any(|method| method.name.value() == name.value()) {
            return Err(syn::Error::new_spanned(
                &name,
                format!("another method already applies the {what} {:?}", name.value()),
            ));
        }
        methods.push(FilterMethod {
            name,
            method: ident.clone(),
            takes_guests: takes_guests(function),
        });
    }
    Ok(methods)
}

/// Whether `function`'s second parameter, the user of a hook such as `query` or a `#[filter]`
/// method, is an `Option`, as in `user: Option<&User>`, so that a guest's list runs it with `None`.
/// A hook that takes `&User` reaches no record for a guest, as a policy method that takes `&User`
/// denies one.
fn takes_guests(function: &syn::ImplItemFn) -> bool {
    let Some(syn::FnArg::Typed(user)) = function.sig.inputs.iter().nth(1) else {
        return false;
    };
    matches!(&*user.ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "Option"))
}

/// `call`, a hook's call with `user`, for a user or a guest: a hook that `takes_guests` runs with
/// `user` as it is, and one that takes `&User` runs for a user, while a guest reaches no record of
/// `builder`.
fn hook_call(takes_guests: bool, builder: TokenStream, call: TokenStream) -> TokenStream {
    match takes_guests {
        true => call,
        false => quote! {
            match user {
                ::core::option::Option::Some(user) => #call,
                ::core::option::Option::None => reaches_nothing(#builder),
            }
        },
    }
}

/// The names of the `QueryFilter::new("name")` calls in `table()`.
fn query_filter_names(table: &syn::ImplItemFn) -> Vec<LitStr> {
    struct Calls(Vec<LitStr>);

    impl<'ast> Visit<'ast> for Calls {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            if let syn::Expr::Path(path) = &*call.func
                && let [.., filter, new] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && filter.ident == "QueryFilter"
                && new.ident == "new"
                && let Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(name),
                    ..
                })) = call.args.first()
            {
                self.0.push(name.clone());
            }
            visit::visit_expr_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls(Vec::new());
    calls.visit_block(&table.block);
    calls.0
}

/// The relations of the model `model` that `RelationshipConstraint::new(Model::relation)` calls in
/// `table()` constrain.
fn constraint_relations(model: &syn::Path, table: &syn::ImplItemFn) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        relations: Vec<Ident>,
    }

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            if is_relationship_constraint(call)
                && let Some(Expr::Path(argument)) = call.args.first()
                && let [.., model, relation] = &argument.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.model
                && !self.relations.contains(&relation.ident)
            {
                self.relations.push(relation.ident.clone());
            }
            visit::visit_expr_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        relations: Vec::new(),
    };
    calls.visit_block(&table.block);
    calls.relations
}

/// A method name for the filter `name`, as `has_comments` for `has-comments`.
fn filter_ident(name: &LitStr) -> String {
    name.value()
        .chars()
        .map(|character| if character.is_alphanumeric() { character } else { '_' })
        .collect()
}

/// The functions that `#[halogen::resource]` and `#[halogen::relation_manager]` read from their `impl`
/// by name.
pub(crate) const HOOKS: [&str; 43] = [
    "form",
    "table",
    "infolist",
    "query",
    "rules",
    "export",
    "import",
    "record_actions",
    "toolbar_actions",
    "index_header_actions",
    "create_header_actions",
    "edit_header_actions",
    "view_header_actions",
    "header_actions",
    "relation_managers",
    "record_sub_navigation",
    "header_widgets",
    "footer_widgets",
    "navigation_badge",
    "badge",
    "is_visible",
    "before_create",
    "after_create",
    "before_save",
    "after_save",
    "before_delete",
    "after_delete",
    "mutate_before_fill",
    "mutate_before_create",
    "mutate_before_save",
    "create_using",
    "save_using",
    "delete_using",
    "form_locked",
    "create_page_redirect",
    "edit_page_redirect",
    "created_notification",
    "saved_notification",
    "modify_global_search_query",
    "global_search_result_title",
    "global_search_result_details",
    "global_search_result_url",
    "global_search_result_actions",
];

/// Rejects a function whose name is a typo of a hook's, such as `fn rule`, which the macro would
/// otherwise leave uncalled: a misspelt `query` or `rules` silently drops a scope or a rule. The
/// methods that an attribute names, as `#[filter]` does, are left alone.
fn check_hook_names(items: &[ImplItem], marked: &[&[FilterMethod]]) -> syn::Result<()> {
    let filters: Vec<&FilterMethod> = marked.iter().flat_map(|methods| methods.iter()).collect();
    for item in items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let ident = &function.sig.ident;
        let name = ident.unraw().to_string();
        if HOOKS.contains(&name.as_str()) || filters.iter().any(|filter| filter.method == *ident) {
            continue;
        }
        let closest = HOOKS
            .iter()
            .map(|hook| (edit_distance(&name, hook), hook))
            .filter(|(distance, hook)| *distance <= if hook.len() <= 5 { 1 } else { 2 })
            .min_by_key(|(distance, _)| *distance);
        if let Some((_, hook)) = closest {
            return Err(syn::Error::new_spanned(
                ident,
                format!("`{name}` isn't a function that the resource reads: did you mean `{hook}`?"),
            ));
        }
    }
    Ok(())
}

/// The optimal string alignment distance between `a` and `b`: the insertions, deletions,
/// substitutions and swaps of adjacent characters that turn one into the other.
pub(crate) fn edit_distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    rows[0] = (0..=b.len()).collect();
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut distance = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                distance = distance.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = distance;
        }
    }
    rows[a.len()][b.len()]
}

/// A has-many repeater of `form()`, as in
/// `Repeater::has_many(Post::comments).schema(|item| ..).order_column(Comment::position)`.
struct HasManyRepeater {
    /// The relation, which names the field: `comments`.
    relation: Ident,
    /// The related model, from the paths of the item form's columns or of the order column:
    /// `Comment`. None when neither names one.
    related: Option<syn::Path>,
    /// The related model's columns that the item form binds, in order and without repeats.
    columns: Vec<Ident>,
    /// The order column: `position`.
    order_column: Option<Ident>,
}

/// The has-many repeaters of `form()`, in order.
fn has_many_repeaters(model: &syn::Path, form: &syn::ImplItemFn) -> Vec<HasManyRepeater> {
    let mut finder = HasManyFinder {
        model: &model.segments.last().expect("a path has a segment").ident,
        found: Vec::new(),
    };
    finder.visit_block(&form.block);
    finder.found
}

struct HasManyFinder<'a> {
    model: &'a Ident,
    found: Vec<HasManyRepeater>,
}

impl HasManyFinder<'_> {
    /// Adds the repeater that `root`, a `has_many` call, builds, with the modifiers of `chain`, the
    /// outermost method call of its chain, when its relation is one of the model's.
    fn add(&mut self, root: &ExprCall, chain: Option<&ExprMethodCall>) {
        let Some(relation) = split_path(root.args.first())
            .filter(|(model, _)| model.segments.last().is_some_and(|model| model.ident == *self.model))
            .map(|(_, relation)| relation)
        else {
            return;
        };
        let mut schema = None;
        let mut order_column = None;
        let mut call = chain;
        while let Some(method) = call {
            match method.method.to_string().as_str() {
                "schema" => schema = method.args.first(),
                "order_column" => order_column = split_path(method.args.first()),
                _ => {}
            }
            call = match &*method.receiver {
                Expr::MethodCall(receiver) => Some(receiver),
                _ => None,
            };
        }
        let mut columns = ItemColumns::default();
        if let Some(schema) = schema {
            columns.visit_expr(schema);
        }
        let related = columns
            .found
            .iter()
            .find(|(_, _, is_constructor)| *is_constructor)
            .map(|(model, _, _)| model.clone())
            .or_else(|| order_column.as_ref().map(|(model, _)| model.clone()));
        let mut bound = Vec::new();
        if let Some(related) = &related {
            for (model, column, _) in columns.found {
                if same_path(&model, related) && !bound.contains(&column) {
                    bound.push(column);
                }
            }
        }
        if !self.found.iter().any(|known| known.relation == relation) {
            self.found.push(HasManyRepeater {
                relation,
                related,
                columns: bound,
                order_column: order_column.map(|(_, column)| column),
            });
        }
    }
}

impl<'ast> Visit<'ast> for HasManyFinder<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        match chain_root(call) {
            Some(root) if is_has_many(root) => self.add(root, Some(call)),
            _ => visit::visit_expr_method_call(self, call),
        }
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if is_has_many(call) {
            self.add(call, None);
        } else {
            visit::visit_expr_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The columns that the calls of an item form take first, as `Comment` and `body` in
/// `TextInput::new(Comment::body)`, in order, each with whether a component's constructor, such as
/// `TextInput::new`, takes it.
#[derive(Default)]
struct ItemColumns {
    found: Vec<(syn::Path, Ident, bool)>,
}

impl<'ast> Visit<'ast> for ItemColumns {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some((model, column)) = split_path(call.args.first()) {
            let is_constructor = matches!(&*call.func, Expr::Path(function) if function.path.segments.len() > 1);
            self.found.push((model, column, is_constructor));
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The model and its column or relation that `argument` names, as `Post` and `comments` in
/// `Post::comments`.
fn split_path(argument: Option<&Expr>) -> Option<(syn::Path, Ident)> {
    let Some(Expr::Path(argument)) = argument else {
        return None;
    };
    let mut model = argument.path.clone();
    let column = model.segments.pop()?.into_value().ident;
    model.segments.pop_punct();
    (!model.segments.is_empty()).then_some((model, column))
}

fn same_path(a: &syn::Path, b: &syn::Path) -> bool {
    quote!(#a).to_string() == quote!(#b).to_string()
}

/// The code of the form's has-many repeaters, which write the related records after the record.
struct HasManyCode {
    /// The fields' names, which are the relations'.
    names: Vec<LitStr>,
    /// The helpers, `stored_keys`, `take_children`, `write_children` and `add_children`, and the check
    /// that each relation is a `#[has_many]` one.
    fns: TokenStream,
    /// The checks that `new` runs on the built form: that the macro read each item field's column.
    boot_checks: TokenStream,
    /// `relationships`' `(field, TypeId)` pairs.
    types: Vec<TokenStream>,
    /// The statement of a save that reads the items' keys from the input, before validation drops
    /// them.
    keys: TokenStream,
    /// The statements of a save that take the items from the input, then write them on a create or
    /// an update, and add what they changed to the event's `changes`.
    take: TokenStream,
    write_create: TokenStream,
    write_update: TokenStream,
    add_changes: TokenStream,
    /// The statements of `form_record` and of a version check that add the related records to its
    /// JSON. The check's lock the records, and keep their keys in `checked_children`.
    record: TokenStream,
    theirs: TokenStream,
}

fn has_many_code(resource: &Ident, user: &syn::Path, repeaters: &[HasManyRepeater]) -> HasManyCode {
    let names: Vec<LitStr> = repeaters
        .iter()
        .map(|repeater| LitStr::new(&repeater.relation.unraw().to_string(), repeater.relation.span()))
        .collect();
    if repeaters.is_empty() {
        return HasManyCode {
            names,
            fns: TokenStream::new(),
            boot_checks: TokenStream::new(),
            types: Vec::new(),
            keys: TokenStream::new(),
            take: TokenStream::new(),
            write_create: TokenStream::new(),
            write_update: TokenStream::new(),
            add_changes: TokenStream::new(),
            record: TokenStream::new(),
            theirs: TokenStream::new(),
        };
    }
    let relations: Vec<&Ident> = repeaters.iter().map(|repeater| &repeater.relation).collect();
    // The relation's method, as a function that returns a query of its related model: a
    // `#[belongs_to_many]` relation's returns a `ManyToMany`, which is one type error, at the
    // relation. Its field must be a `HasMany`, which tells it from a `#[belongs_to]` or a
    // `#[has_one]` relation.
    let relation_fn = |relation: &Ident| {
        quote_spanned!(relation.span()=>
            let relation: fn(&ResourceModel) -> ::laravel::db::Builder<_> = ResourceModel::#relation;
        )
    };
    let is_has_many = relations.iter().map(|relation| {
        quote_spanned!(relation.span()=>
            const _: fn(&ResourceModel) = |model| {
                let _: &::laravel::model::HasMany<_> = &model.#relation;
            };
        )
    });
    let boot_checks = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let columns = repeater.related.as_ref().map(|related| {
            let columns = &repeater.columns;
            quote_spanned!(related.span()=> #(::laravel::model::Column::name(&#related::#columns)),*)
        });
        let related = repeater
            .related
            .as_ref()
            .map_or_else(|| "Model".to_owned(), |related| quote!(#related).to_string().replace(' ', ""));
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#name) {
                let columns: &[&str] = &[#columns];
                for item in field.fields().iter().filter(|item| !columns.contains(*item)) {
                    problems.push(::std::format!(
                        "{} can't save the `{item}` field of the `{}` repeater's items: write its column as `{}::{item}` \
                         in the repeater's `schema`",
                        ::core::stringify!(#resource),
                        #name,
                        #related,
                    ));
                }
            }
        }
    });
    let types = repeaters
        .iter()
        .zip(&names)
        .map(|(repeater, name)| {
            let relation = &repeater.relation;
            quote_spanned!(relation.span()=> (#name, related_type(ResourceModel::#relation)))
        })
        .collect();
    let adds = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let relation_fn = relation_fn(&repeater.relation);
        quote! {
            if let ::core::option::Option::Some(field) = resource.form.has_many(#name) {
                #relation_fn
                let records = related_records(relation(model), field, lock).await?;
                children.insert(::std::string::String::from(#name), items_of(&records, field, key_name(relation)));
            }
        }
    });
    let writes = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let relation_fn = relation_fn(&repeater.relation);
        let setters = |builder: TokenStream| {
            let related = repeater.related.as_ref();
            let columns = repeater.columns.iter().map(|column| {
                quote_spanned!(column.span()=>
                    if let ::core::option::Option::Some(value) = take_child(&mut item, #related::#column) {
                        #builder = through(&#related::#column, #builder).#column(value);
                    }
                )
            });
            let order = repeater.order_column.as_ref().map(|column| {
                quote_spanned!(column.span()=>
                    #builder = through(&#related::#column, #builder).#column(position(#related::#column, &item)?);
                )
            });
            quote!(#(#columns)* #order)
        };
        let item_mut = (!repeater.columns.is_empty()).then(|| quote!(mut));
        let builder_mut = (!repeater.columns.is_empty() || repeater.order_column.is_some()).then(|| quote!(mut));
        let update_setters = setters(quote!(update));
        let create_setters = setters(quote!(create));
        quote! {
            if let (::core::option::Option::Some(::core::option::Option::Some(items)), ::core::option::Option::Some(field)) =
                (children.next(), resource.form.has_many(#name))
            {
                #relation_fn
                let key = key_name(relation);
                let mut policy = ::halogen::form::ChildPolicy::new(related, #name, user)?;
                let mut stored = if created {
                    ::std::vec::Vec::new()
                } else {
                    related_records(relation(record), field, false).await?
                };
                if let ::core::option::Option::Some(keys) = checked.as_mut().map(|keys| keys.next().unwrap_or_default()) {
                    ::halogen::form::Children::retain_checked(&mut stored, key, &keys);
                }
                let old = if created { Value::Null } else { items_of(&stored, field, key) };
                let ::halogen::form::ChildWrites { writes, left_out } = items.pair(stored, key, field.order_column());
                let deletes = if field.is_deletable() { left_out } else { ::std::vec::Vec::new() };
                let wrote = !writes.is_empty() || !deletes.is_empty();
                for write in writes {
                    match write {
                        ::halogen::form::ChildWrite::Update(#item_mut item, mut child) => {
                            policy.authorize(&child, ::halogen::RecordAbility::Update).await?;
                            let #builder_mut update = child.update();
                            #update_setters
                            item.finish()?;
                            update.await?;
                        }
                        ::halogen::form::ChildWrite::Create(#item_mut item) => {
                            policy.authorize_create().await?;
                            let #builder_mut create = relation(record).create();
                            #create_setters
                            item.finish()?;
                            create.await?;
                        }
                    }
                }
                for child in deletes {
                    policy.authorize(&child, ::halogen::RecordAbility::Delete).await?;
                    child.delete().await?;
                }
                if wrote {
                    let new = items_of(&related_records(relation(record), field, false).await?, field, key);
                    changes.push(::halogen::events::FieldChange {
                        field: ::std::string::String::from(#name),
                        old,
                        new,
                    });
                }
            }
        }
    });
    let fns = quote! {
        #(#is_has_many)*

        /// The keys that the items of each has-many repeater carry in `input`, a save's input or an
        /// edit record, in `form()`'s order.
        fn stored_keys(input: &Map<::std::string::String, Value>) -> ::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>> {
            ::std::vec![#(::halogen::form::Children::keys(input, #names, key_name(ResourceModel::#relations))),*]
        }

        /// The items that the input writes through each has-many repeater, in `form()`'s order,
        /// with the keys that `stored_keys` read: `None` for a repeater that it doesn't write.
        fn take_children(
            form: &mut ::halogen::macro_support::FormInput,
            keys: ::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>>,
        ) -> ::std::vec::Vec<::core::option::Option<::halogen::form::Children>> {
            let mut keys = keys.into_iter();
            ::std::vec![#(::halogen::form::Children::take(form, #names, keys.next().unwrap_or_default())),*]
        }

        /// Writes the items that `take_children` took as the related records of `record`, which the
        /// save `created` or updated, inside the save's transaction, each authorized by the policy
        /// of its model's resource in `related` (see `Repeater::has_many`). An update whose version
        /// check locked the related records passes their keys, as `stored_keys` read them, as
        /// `checked`: the items pair with those records only, so that one that another save added
        /// since stays as it is. Returns the changes of the repeaters whose records changed, for the
        /// write's event: their items before, `null` on a create, and after.
        async fn write_children(
            resource: &#resource,
            user: &#user,
            record: &ResourceModel,
            children: ::std::vec::Vec<::core::option::Option<::halogen::form::Children>>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
            created: bool,
            checked: ::core::option::Option<::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>>>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let mut children = children.into_iter();
            let mut checked = checked.map(::core::iter::IntoIterator::into_iter);
            let mut changes = ::std::vec::Vec::new();
            #(#writes)*
            ::core::result::Result::Ok(changes)
        }

        /// Adds the related records of each of the form's has-many repeaters to `record`, the JSON
        /// of `model`, as their items. A version check `lock`s them until the save's transaction
        /// ends, so that no other save changes or deletes them before it writes its items.
        async fn add_children(
            resource: &#resource,
            model: &ResourceModel,
            record: &mut Value,
            lock: bool,
        ) -> ::laravel::Result<()> {
            let mut children = Map::new();
            #(#adds)*
            if let (Value::Object(record), Value::Object(children)) =
                (record, resource.form.format_states(Value::Object(children))?)
            {
                record.extend(children);
            }
            ::core::result::Result::Ok(())
        }

        /// The name of the key column of a relation's related model.
        fn key_name<N: ::laravel::model::Model>(_: fn(&ResourceModel) -> ::laravel::db::Builder<N>) -> &'static str {
            N::META.key.name()
        }

        fn related_type<N: 'static>(_: fn(&ResourceModel) -> ::laravel::db::Builder<N>) -> ::core::any::TypeId {
            ::core::any::TypeId::of::<N>()
        }

        /// The related records that `query` finds, with their JSON, in the order of the repeater's
        /// order column, else of their keys, as many as the repeater reads, locked for the update
        /// when `lock`.
        async fn related_records<N: ::laravel::model::Model + ::halogen::json::Serialize>(
            query: ::laravel::db::Builder<N>,
            field: &::halogen::form::HasMany,
            lock: bool,
        ) -> ::laravel::Result<::std::vec::Vec<(N, Value)>> {
            let mut query = query;
            if lock {
                query = query.lock_for_update();
            }
            if let ::core::option::Option::Some(order) = field.order_column() {
                query = query.order_by(
                    ::laravel::db::col(::std::format!("{}.{order}", N::META.table)).order(::laravel::db::Direction::Asc),
                );
            }
            query = query.order_by(N::META.key);
            if let ::core::option::Option::Some(limit) = field.limit() {
                query = query.limit(limit);
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|record| {
                    let json = ::halogen::macro_support::to_wire(::halogen::json::to_value(&record)?);
                    ::core::result::Result::Ok((record, json))
                })
                .collect()
        }

        /// The related records as the repeater's items.
        fn items_of<N>(records: &[(N, Value)], field: &::halogen::form::HasMany, key: &str) -> Value {
            Value::Array(records.iter().map(|(_, json)| field.project(json.clone(), key)).collect())
        }

        /// Decodes an item's value of a column into the column's type, as `take` does a field's.
        fn take_child<N, T: ::halogen::form::FormValue>(
            item: &mut ::halogen::form::Child,
            column: ::laravel::model::Column<N, T>,
        ) -> ::core::option::Option<T::Input> {
            item.take::<T>(column.name())
        }

        /// An item's position, as the type of the order column.
        fn position<N, T: ::halogen::form::Position>(
            _: ::laravel::model::Column<N, T>,
            item: &::halogen::form::Child,
        ) -> ::laravel::Result<T> {
            item.position::<T>()
        }
    };
    HasManyCode {
        fns,
        boot_checks: quote!(#(#boot_checks)*),
        types,
        keys: quote!(let item_keys = stored_keys(&input);),
        take: quote!(let children = take_children(&mut form, item_keys);),
        write_create: quote!(
            let child_changes = write_children(self, user, &record, children, related, true, ::core::option::Option::None).await?;
        ),
        write_update: quote!(
            let child_changes = write_children(self, user, &record, children, related, false, checked_children).await?;
        ),
        add_changes: quote!(changes.extend(child_changes);),
        record: quote!(add_children(resource, model, &mut record, false).await?;),
        theirs: quote! {
            add_children(self, &record, &mut theirs, true).await?;
            if let Value::Object(theirs) = &theirs {
                checked_children = ::core::option::Option::Some(stored_keys(theirs));
            }
        },
        names,
    }
}

/// The typed write of a create or an update: one setter call per form column on the builder,
/// which is then named `kind`.
fn write(kind: TokenStream, builder: TokenStream, columns: &[syn::Ident]) -> TokenStream {
    let mutable = (!columns.is_empty()).then(|| quote!(mut));
    quote! {
        let #mutable form = form;
        let #mutable #kind = #builder;
        #(
            if let ::core::option::Option::Some(value) = take(&mut form, ResourceModel::#columns) {
                #kind = through(&ResourceModel::#columns, #kind).#columns(value);
            }
        )*
        form.finish()?;
    }
}

fn labels(args: &Args, model: &str) -> TokenStream {
    let overrides = [
        ("model_label", &args.model_label),
        ("plural_model_label", &args.plural_model_label),
        ("navigation_label", &args.navigation_label),
        ("slug", &args.slug),
    ]
    .into_iter()
    .filter_map(|(method, value)| {
        let method = format_ident!("{method}");
        value.as_ref().map(|value| quote!(.#method(#value)))
    });
    let labels = quote!(::halogen::macro_support::Labels::new(#model) #(#overrides)*);
    match &args.cluster {
        // A member of a cluster lives under the cluster's path, which its slug is the whole of.
        Some(cluster) => quote_spanned!(cluster.span()=> {
            let labels = #labels;
            let slug = ::std::format!("{}/{}", <#cluster as ::halogen::Cluster>::SLUG, labels.slug);
            labels.slug(&slug)
        }),
        None => labels,
    }
}

/// What a resource's pages receive of a record, in the parts that the expansion places.
struct Projection {
    /// The row structs, beside the resource.
    rows: TokenStream,
    /// Their constructors and `Serialize` impls, which name the model as `ResourceModel`.
    row_impls: TokenStream,
    /// The resource's fields of the attributes that the list and edit pages show.
    attributes_fields: TokenStream,
    /// The end of `new`, which builds the resource from `form`, `table` and `labels`.
    construct: TokenStream,
    /// The type of a list row.
    index_row: TokenStream,
    /// The statement that names, as `names`, the attributes of the list rows that the user's table
    /// shows, in `paginate`.
    index_names: TokenStream,
    /// The list row of `model`, given `record`, the record as its model serializes it with the
    /// values of its relation columns, in `paginate`.
    index_row_of: TokenStream,
    /// The edit and View pages' record of `record`, as a `Value`, in `form_record`.
    edit_record_of: TokenStream,
}

impl Projection {
    /// `without_projection`: the pages receive whole records, as the model serializes them. The
    /// resource is built from `form`, `table`, `labels` and `fields`, its action lists.
    fn whole(fields: &TokenStream) -> Self {
        Self {
            rows: TokenStream::new(),
            row_impls: TokenStream::new(),
            attributes_fields: TokenStream::new(),
            construct: quote!(Self {
                form,
                table,
                labels,
                #fields
            }),
            index_row: quote!(Value),
            index_names: TokenStream::new(),
            index_row_of: quote!({
                let mut record = record;
                if let Value::Object(attributes) = &mut record {
                    attributes.extend(table.computed_states(model));
                }
                record
            }),
            edit_record_of: quote!(record),
        }
    }

    /// D11: each page receives a struct of the attributes it shows, so that a column the resource
    /// doesn't declare can't reach it, because the struct has no field for it. The values are the
    /// record's as its model serializes it, so the model's `#[serde(skip)]` and custom serializers
    /// still keep secrets out. Each struct also leaves out, at run time, the fields that the built
    /// table or form shows no value of: a column that `table()` adds in a branch that didn't run, and
    /// passwords, whose inputs start blank. The list row also holds the values of the table's
    /// relation columns, and of its computed columns. The form's entries add their values to the
    /// edit page's record after it.
    fn rows(
        args: &Args,
        resource: &Ident,
        shown_columns: &[Ident],
        relation_columns: &[RelationColumn],
        form_columns: &[Ident],
        edit_relations: &[&Ident],
        fields: &TokenStream,
    ) -> syn::Result<Self> {
        let model = &args.model.segments.last().expect("a path has a segment").ident;
        let mut index = Vec::new();
        let mut edit = Vec::new();
        if let Some(title) = &args.record_title_attribute {
            RowField::push(&mut index, title.clone(), column_name(title));
            RowField::push(&mut edit, title.clone(), column_name(title));
        }
        for column in shown_columns {
            RowField::push(&mut index, column.clone(), column_name(column));
        }
        for column in relation_columns {
            let key = LitStr::new(&column.key(), column.span());
            RowField::push(&mut index, column.ident(), quote!(#key));
        }
        for column in form_columns {
            RowField::push(&mut edit, column.clone(), column_name(column));
        }
        // `form_record` adds the keys that a `#[belongs_to_many]` field's relation links, and a
        // has-many repeater's related records.
        for &relation in edit_relations {
            let name = LitStr::new(&relation.unraw().to_string(), relation.span());
            RowField::push(&mut edit, relation.clone(), quote!(#name));
        }

        let base = resource.to_string();
        let base = ["RelationManager", "Resource"]
            .into_iter()
            .find_map(|suffix| base.strip_suffix(suffix).filter(|base| !base.is_empty()))
            .unwrap_or(&base);
        let index_row = format_ident!("{base}IndexRow", span = resource.span());
        let edit_record = format_ident!("{base}EditRecord", span = resource.span());
        let (index_struct, index_impl, states) = row(
            &index_row,
            &format!("A row of `{resource}`'s list page: the record's route key, its title and the table's columns."),
            &index,
            true,
        );
        let states = states.expect("a list row holds its computed columns' values");
        let (edit_struct, edit_impl, _) = row(
            &edit_record,
            &format!(
                "The record of `{resource}`'s edit page: its route key, its title, and its attributes that the form's \
                 fields show."
            ),
            &edit,
            false,
        );
        let index_keys = index.iter().map(|field| &field.key);
        let edit_keys = edit.iter().map(|field| &field.key);
        Ok(Self {
            rows: quote!(#index_struct #edit_struct),
            row_impls: quote!(#index_impl #edit_impl),
            attributes_fields: quote! {
                index_attributes: ::std::vec::Vec<::std::string::String>,
                edit_attributes: ::std::vec::Vec<::std::string::String>,
            },
            construct: quote! {
                let mut resource = Self {
                    form,
                    table,
                    labels,
                    #fields
                    index_attributes: ::std::vec::Vec::new(),
                    edit_attributes: ::std::vec::Vec::new(),
                };
                let schema = resource_schema(&resource);
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                resource.index_attributes = ::halogen::macro_support::index_attributes(&schema);
                let index_keys: &[&str] = &[#(#index_keys),*];
                for name in &resource.index_attributes {
                    let is_computed = resource
                        .table
                        .iter_columns()
                        .any(|column| column.is_computed() && column.name() == name);
                    if name != route_key && !index_keys.contains(&name.as_str()) && !is_computed {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the list page: write its column as `{}::{name}` in `table()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                resource.edit_attributes = ::halogen::macro_support::edit_attributes(&schema);
                // No column holds an extra input, so the record has none to show.
                let form = &resource.form;
                resource
                    .edit_attributes
                    .retain(|name| !form.fields().any(|field| field.name() == name && field.is_extra_input()));
                let edit_keys: &[&str] = &[#(#edit_keys),*];
                for name in &resource.edit_attributes {
                    if name != route_key && !edit_keys.contains(&name.as_str()) {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the edit page: write its column as `{}::{name}` in `form()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                resource
            },
            index_row: quote!(#index_row),
            index_names: quote! {
                let names: ::std::vec::Vec<::std::string::String> = resource
                    .index_attributes
                    .iter()
                    .cloned()
                    .chain(shown.iter().map(|name| ::std::string::String::from(*name)))
                    .chain(
                        table
                            .iter_columns()
                            .filter_map(::halogen::table::Column::description)
                            .map(::std::string::String::from),
                    )
                    .collect();
            },
            index_row_of: quote!({
                let mut row = #index_row::new(record, &names);
                row.#states = table.computed_states(model);
                row
            }),
            edit_record_of: quote!(::halogen::json::to_value(#edit_record::new(record, &resource.edit_attributes))?),
        })
    }
}

/// A field of a row struct, and the attribute of the record that it holds.
struct RowField {
    ident: Ident,
    /// The attribute's name: a column's `Column::name`, or a string literal.
    key: TokenStream,
}

impl RowField {
    /// Adds the field, unless the struct has one of its name already.
    fn push(fields: &mut Vec<Self>, ident: Ident, key: TokenStream) {
        if !fields.iter().any(|field| field.ident.unraw() == ident.unraw()) {
            fields.push(Self { ident, key });
        }
    }
}

/// A row struct, and its constructor and `Serialize` impl, which name the model as `ResourceModel`.
/// The row keeps only the attributes that `names` names. With `states`, it also holds the values of
/// the table's computed columns, in the field that the third item names, which its constructor
/// leaves empty.
///
/// The impl is written out rather than derived: its keys are the record's, a column's
/// `Column::name` and the model's route key name, which only the compiled model knows. A derive
/// would also need Halogen to re-export all of `serde`, and compiler errors in the host would then
/// spell `Option` as `std::option::Option`.
fn row(name: &Ident, doc: &str, fields: &[RowField], states: bool) -> (TokenStream, TokenStream, Option<Ident>) {
    let unused = |base: &str| {
        let mut ident = format_ident!("{base}");
        while fields.iter().any(|field| field.ident.unraw() == ident) {
            ident = format_ident!("{ident}_");
        }
        ident
    };
    let route_key = unused("route_key");
    let states = states.then(|| unused("states"));
    let idents: Vec<&Ident> = fields.iter().map(|field| &field.ident).collect();
    let keys: Vec<&TokenStream> = fields.iter().map(|field| &field.key).collect();
    let states_field = states
        .as_ref()
        .map(|states| quote!(#states: ::halogen::json::Map<::std::string::String, ::halogen::json::Value>,));
    let states_value = states.as_ref().map(|states| quote!(#states: Map::new(),));
    let serialized_states = match &states {
        Some(states) => quote!(.chain(self.#states.iter().map(|(key, value)| (key.as_str(), value)))),
        None => TokenStream::new(),
    };
    // A relation column's field is named as laravel-rust names its key, such as `user__name`.
    let declaration = quote! {
        #[doc = #doc]
        #[allow(non_snake_case)]
        struct #name {
            #route_key: ::core::option::Option<::halogen::json::Value>,
            #(#idents: ::core::option::Option<::halogen::json::Value>,)*
            #states_field
        }
    };
    let implementation = quote! {
        impl #name {
            /// The row of `record`, the record as its model serializes it, with the attributes
            /// of the row's fields that `names` names.
            fn new(record: Value, names: &[::std::string::String]) -> Self {
                let mut record = match record {
                    Value::Object(record) => record,
                    _ => Map::new(),
                };
                let mut take = |key: &str| names.iter().any(|name| name == key).then(|| record.remove(key)).flatten();
                Self {
                    #route_key: take(<ResourceModel as ::laravel::model::Model>::META.route_key),
                    #(#idents: take(#keys),)*
                    #states_value
                }
            }
        }

        impl ::halogen::json::Serialize for #name {
            fn serialize<S: ::halogen::json::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                let attributes: &[(&str, &::core::option::Option<Value>)] = &[
                    (<ResourceModel as ::laravel::model::Model>::META.route_key, &self.#route_key),
                    #((#keys, &self.#idents),)*
                ];
                serializer.collect_map(
                    attributes
                        .iter()
                        .filter_map(|(key, value)| ::core::option::Option::Some((*key, value.as_ref()?)))
                        #serialized_states,
                )
            }
        }
    };
    (declaration, implementation, states)
}

fn column_name(column: &Ident) -> TokenStream {
    quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_runs_for_guests_when_its_user_is_an_option() {
        let hook = |function: &str| takes_guests(&syn::parse_str::<syn::ImplItemFn>(function).unwrap());
        assert!(hook(
            "fn query(query: Builder<Post>, _user: Option<&User>) -> Builder<Post> { query }"
        ));
        assert!(hook(
            "fn mine(query: Builder<Post>, user: core::option::Option<&User>, _: &FilterValue) -> Builder<Post> { query }"
        ));
        assert!(!hook(
            "fn query(query: Builder<Post>, user: &User) -> Builder<Post> { query }"
        ));
        assert!(!hook("fn sort(query: Builder<Post>) -> Builder<Post> { query }"));
    }

    #[test]
    fn edits_count_each_insertion_deletion_substitution_and_swap() {
        assert_eq!(edit_distance("rules", "rules"), 0);
        assert_eq!(edit_distance("rule", "rules"), 1);
        assert_eq!(edit_distance("qeury", "query"), 1);
        assert_eq!(edit_distance("befor_saves", "before_save"), 2);
        assert_eq!(edit_distance("label", "table"), 2);
        assert_eq!(edit_distance("mine", "form"), 4);
    }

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

    #[test]
    fn the_global_search_asks_the_engine_only_when_it_matches_no_other_column() {
        let search = |table: TokenStream| {
            let args = Args::parse(quote!(
                model = Post,
                policy = PostPolicy,
                globally_searchable_attributes = [Post::title]
            ))
            .unwrap();
            let block: ItemImpl = syn::parse2(quote!(
                impl PostResource {
                    fn table(table: Table<Post>) -> Table<Post> {
                        #table
                    }
                }
            ))
            .unwrap();
            let resource = self_type(&block, "halogen::resource", "PostResource").unwrap().clone();
            let code = global_search(&args, &resource, &block.items, false).unwrap();
            code.items.to_string()
        };
        let engine = search(quote!(table.search_mode(SearchMode::Engine)));
        assert!(
            engine.contains("Index :: of :: < ResourceModel > ()") && engine.contains("field . text . is_some ()"),
            "{engine}"
        );
        let columns = search(quote!(table));
        assert!(
            columns.contains("SEARCHES_ENGINE && matches ! (mode , SearchMode :: Engine) && false"),
            "{columns}"
        );
    }
}
