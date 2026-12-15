//! The lists of actions that a resource shows in its rows, its toolbar and its pages' headers, and
//! a relation manager in its rows, its toolbar and its header, with the checks of where each action
//! shows at boot.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::Declaration;
use super::export::Exchange;
use crate::relation_manager::Uses;

/// The constructor's code that builds the action lists, from the resource's hooks or else the
/// defaults. Without its own lists, a resource shows Edit and Delete in each row's menu, offers
/// Delete on the selected records, View and Delete in the edit page's header, which a simple
/// resource hasn't, Edit in the View page's, and its import and export in the list's. A relation
/// manager shows Edit and Delete in each row, nothing to select, and Create in its header.
pub(super) fn action_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    match declaration.manager {
        None => resource_lists(declaration, exchange),
        Some(manager) => manager_lists(declaration, &manager.uses),
    }
}

/// The list that the hook `name` returns, built on a new `kind` of the module `module`, or else
/// `default`.
fn list(
    declaration: &Declaration,
    name: &str,
    kind: &str,
    module: &str,
    default: TokenStream,
) -> syn::Result<TokenStream> {
    match declaration.function(name) {
        Some(actions) if declaration.args.simple && matches!(name, "create_header_actions" | "edit_header_actions") => {
            Err(syn::Error::new_spanned(
                &actions.sig.ident,
                format!(
                    "a simple resource creates and edits its records in its list's modals, which have no header, so it \
                     has no `{name}`: remove it, or remove `simple` to give the records their own pages"
                ),
            ))
        }
        Some(actions) => {
            let call = declaration.call(actions);
            let (kind, module) = (format_ident!("{kind}"), format_ident!("{module}"));
            Ok(quote!(#call(::halogen::#module::#kind::new())))
        }
        None => Ok(default),
    }
}

fn resource_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    let Declaration { resource, user, .. } = *declaration;
    let function = |name: &str| declaration.function(name);
    let lists =
        |name: &str, kind: &str, module: &str, default: TokenStream| list(declaration, name, kind, module, default);
    let (import, export) = (&exchange.import, &exchange.export);
    let record_actions = lists(
        "record_actions",
        "Actions",
        "action",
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
        quote!(::halogen::action::Actions::new()),
    )?;
    let edit_header_actions = lists(
        "edit_header_actions",
        "Actions",
        "action",
        match declaration.args.simple {
            true => quote!(::halogen::action::Actions::new()),
            false => quote!(
                ::halogen::action::Actions::new()
                    .add::<::halogen::action::ViewAction>()
                    .add::<::halogen::action::DeleteAction>()
            ),
        },
    )?;
    let view_header_actions = lists(
        "view_header_actions",
        "Actions",
        "action",
        quote!(::halogen::action::Actions::new().add::<::halogen::action::EditAction>()),
    )?;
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
    Ok(quote! {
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
        #exposures
    })
}

fn manager_lists(declaration: &Declaration, uses: &Uses) -> syn::Result<TokenStream> {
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
            ::halogen::action::Actions::new()
                .add::<::halogen::action::EditAction>()
                .add::<::halogen::action::DeleteAction>()
        ),
    )?;
    let toolbar_actions = lists(
        "toolbar_actions",
        "BulkActions",
        "action",
        quote!(::halogen::action::BulkActions::new()),
    )?;
    let header_actions = lists(
        "header_actions",
        "HeaderActions",
        "relation_manager",
        quote!(::halogen::relation_manager::HeaderActions::new().add::<::halogen::action::CreateAction>()),
    )?;
    Ok(quote! {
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
        problems.extend(::halogen::relation_manager::link_problems(
            ::core::stringify!(#resource),
            &header_actions,
            &record_actions,
            &toolbar_actions,
            &[#(::halogen::schema::BuiltinActionName::#compiled),*],
        ));
    })
}
