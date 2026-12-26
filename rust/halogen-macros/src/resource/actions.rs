use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::Declaration;
use super::export::Exchange;
use crate::relation_manager::Uses;

pub(super) fn action_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    match declaration.manager {
        None => resource_lists(declaration, exchange),
        Some(manager) => manager_lists(declaration, exchange, &manager.uses),
    }
}

fn list(
    declaration: &Declaration,
    name: &str,
    kind: &str,
    module: &str,
    default: TokenStream,
) -> syn::Result<TokenStream> {
    match declaration.function(name) {
        Some(actions) if declaration.args.simple && matches!(name, "create_header_actions" | "edit_header_actions") => {
            Err(simple_header(actions, name))
        }
        Some(actions) => {
            let call = declaration.call(actions);
            let (kind, module) = (format_ident!("{kind}"), format_ident!("{module}"));
            Ok(quote!(#call(::halogen::#module::#kind::new())))
        }
        None => Ok(default),
    }
}

pub(crate) fn simple_header(actions: &syn::ImplItemFn, name: &str) -> syn::Error {
    syn::Error::new_spanned(
        &actions.sig.ident,
        format!(
            "a simple resource creates and edits its records in its list's modals, which have no header, so it has no \
             `{name}`: remove it, or remove `simple` to give the records their own pages"
        ),
    )
}

fn resource_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    let Declaration { resource, user, .. } = *declaration;
    let function = |name: &str| declaration.function(name);
    let lists =
        |name: &str, kind: &str, module: &str, default: TokenStream| list(declaration, name, kind, module, default);
    let (import, export) = (&exchange.import, &exchange.export);
    let args = declaration.args;
    let edit = (!args.without_edit_page).then(|| quote!(.add::<::halogen::action::EditAction>()));
    // The record's tabs hold a page that its sub-navigation lists, which its header then doesn't link again.
    let unless_a_tab = |has_page: bool, listed: &str, action: TokenStream| {
        let listed = format_ident!("{listed}");
        has_page.then(|| {
            quote! {
                let actions = if sub_navigation.iter().any(::halogen::SubNavigationPage::#listed) {
                    actions
                } else {
                    actions.add::<::halogen::action::#action>()
                };
            }
        })
    };
    let record_actions = lists(
        "record_actions",
        "Actions",
        "action",
        quote!(
            ::halogen::action::Actions::<#resource>::new().group(
                ::halogen::action::ActionGroup::new()
                    #edit
                    .add::<::halogen::action::DeleteAction>()
            )
        ),
    )?;
    let toolbar_actions = lists(
        "toolbar_actions",
        "BulkActions",
        "action",
        quote!(::halogen::action::BulkActions::<#resource>::new().add::<::halogen::action::DeleteBulkAction>()),
    )?;
    let (place_import, place_export) = (
        place(import.is_some(), quote!(add_import), quote!(Import)),
        place(export.is_some(), quote!(add_export), quote!(Export)),
    );
    let index_header_actions = match function("index_header_actions") {
        Some(actions) => {
            let (call, configuration) = (declaration.call(actions), declaration.configuration_argument());
            quote!(#call(::halogen::action::Actions::new(), #configuration))
        }
        None => quote!({
            let actions = ::halogen::action::Actions::<#resource>::new();
            #place_import
            #place_export
            actions
        }),
    };
    let create_header_actions = lists(
        "create_header_actions",
        "Actions",
        "action",
        quote!(::halogen::action::Actions::<#resource>::new()),
    )?;
    let edit_header_actions = lists(
        "edit_header_actions",
        "Actions",
        "action",
        if declaration.args.simple {
            quote!(::halogen::action::Actions::<#resource>::new())
        } else {
            let view = unless_a_tab(!args.without_view_page, "is_view", quote!(ViewAction));
            quote!({
                let actions = ::halogen::action::Actions::<#resource>::new();
                #view
                actions.add::<::halogen::action::DeleteAction>()
            })
        },
    )?;
    let view_header_actions = lists("view_header_actions", "Actions", "action", {
        let edit = unless_a_tab(!args.without_edit_page, "is_edit", quote!(EditAction));
        quote!({
            let actions = ::halogen::action::Actions::<#resource>::new();
            #edit
            actions
        })
    })?;
    let built = |name: &str, new: TokenStream| match function(name) {
        Some(hook) => {
            let call = declaration.call(hook);
            quote!(#call(#new).into_vec())
        }
        None => quote!(::std::vec::Vec::new()),
    };
    let relation_managers = built(
        "relation_managers",
        quote!(::halogen::relation_manager::RelationManagers::new()),
    );
    let sub_navigation = built("record_sub_navigation", quote!(::halogen::SubNavigation::new()));
    let header_widgets = built("header_widgets", quote!(::halogen::widgets::Widgets::new()));
    let footer_widgets = built("footer_widgets", quote!(::halogen::widgets::Widgets::new()));
    let exposures = super::exposure::exposures(declaration)?;
    // Another registration than the default may leave the import and the export out, as an archive
    // that takes no new records does.
    let is_default_registration = match &declaration.args.configuration {
        Some(_) => quote!(labels.slug == labels_of(&::core::default::Default::default()).slug),
        None => quote!(true),
    };
    Ok(quote! {
        let sub_navigation: ::std::vec::Vec<::halogen::SubNavigationPage<#user>> = #sub_navigation;
        let record_actions = ::halogen::macro_support::ActionsSpec::from(#record_actions);
        let toolbar_actions = ::halogen::macro_support::BulkActionsSpec::from(#toolbar_actions);
        let index_actions = ::halogen::macro_support::ActionsSpec::from(#index_header_actions);
        let create_actions = ::halogen::macro_support::ActionsSpec::from(#create_header_actions);
        let edit_actions = ::halogen::macro_support::ActionsSpec::from(#edit_header_actions);
        let view_actions = ::halogen::macro_support::ActionsSpec::from(#view_header_actions);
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
            if configured && !placed && #is_default_registration {
                problems.push(::std::format!(
                    "{}'s `fn {method}` configures the {method}, which no place shows: add `add_{method}()` to \
                     `index_header_actions` or `toolbar_actions`",
                    ::core::stringify!(#resource),
                ));
            }
        }
        // A relation page's manager is one of the resource's managers, which its endpoints find
        // by relation, beside the tabs'.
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
        #exposures
    })
}

// A list's header shows the import and the export that are configured, unless the toolbar shows them.
fn place(configured: bool, method: TokenStream, name: TokenStream) -> Option<TokenStream> {
    configured.then(|| {
        quote! {
            let actions = if toolbar_actions.has_builtin(::halogen::schema::BuiltinActionName::#name) {
                actions
            } else {
                actions.#method()
            };
        }
    })
}

fn manager_lists(declaration: &Declaration, exchange: &Exchange, uses: &Uses) -> syn::Result<TokenStream> {
    let resource = declaration.resource;
    let compiled = [
        (uses.attach, quote!(Attach)),
        (uses.detach, quote!(Detach)),
        (uses.associate, quote!(Associate)),
        (uses.dissociate, quote!(Dissociate)),
    ]
    .into_iter()
    .filter_map(|(used, name)| used.map(|_| name));
    let lists =
        |name: &str, kind: &str, module: &str, default: TokenStream| list(declaration, name, kind, module, default);
    let record_actions = lists(
        "record_actions",
        "Actions",
        "action",
        quote!(
            ::halogen::action::Actions::<#resource>::new().group(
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
        quote!(::halogen::action::BulkActions::<#resource>::new()),
    )?;
    let (exports, imports) = (exchange.export.is_some(), exchange.import.is_some());
    let (place_export, place_import) = (
        place(exports, quote!(add_export), quote!(Export)),
        place(imports, quote!(add_import), quote!(Import)),
    );
    let header_actions = lists(
        "header_actions",
        "HeaderActions",
        "relation_manager",
        // A `#[has_many_through]` relation only reads, so its manager's header creates nothing by default.
        quote!({
            let actions = ::halogen::relation_manager::HeaderActions::<#resource>::new();
            let actions = if is_through() {
                actions
            } else {
                actions.add::<::halogen::action::CreateAction>()
            };
            #place_export
            #place_import
            actions
        }),
    )?;
    Ok(quote! {
        let record_actions = ::halogen::macro_support::ActionsSpec::from(#record_actions);
        let toolbar_actions = ::halogen::macro_support::BulkActionsSpec::from(#toolbar_actions);
        let header_actions = #header_actions;
        // A manager's rows run actions on their records, and its header runs its own.
        for name in record_actions.record_less_names() {
            problems.push(::std::format!(
                "{}'s `record_actions` shows `{name}`, which runs on no record: a relation manager's rows \
                 run actions on their records",
                ::core::stringify!(#resource),
            ));
        }
        for (action, builtin, method, configured) in [
            (
                ::halogen::relation_manager::ManagerAction::Export,
                ::halogen::schema::BuiltinActionName::Export,
                "export",
                #exports,
            ),
            (
                ::halogen::relation_manager::ManagerAction::Import,
                ::halogen::schema::BuiltinActionName::Import,
                "import",
                #imports,
            ),
        ] {
            match (header_actions.contains(action), configured) {
                (true, false) => problems.push(::std::format!(
                    "{} shows the {method}, which it doesn't configure: add `fn {method}`",
                    ::core::stringify!(#resource),
                )),
                (false, true) if !toolbar_actions.has_builtin(builtin) => problems.push(::std::format!(
                    "{}'s `fn {method}` configures the {method}, which neither its header nor its toolbar shows: add \
                     `add_{method}()` to `header_actions`",
                    ::core::stringify!(#resource),
                )),
                _ => {}
            }
        }
        problems.extend(::halogen::macro_support::link_problems(
            ::core::stringify!(#resource),
            &header_actions,
            &record_actions,
            &toolbar_actions,
            &[#(::halogen::schema::BuiltinActionName::#compiled),*],
        ));
    })
}
