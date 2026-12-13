//! The lists of actions that a resource shows in its rows, its toolbar and its pages' headers, and
//! a relation manager in its rows, its toolbar and its header, with the checks of where each action
//! shows at boot.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::Declaration;
use super::export::Exchange;

/// The constructor's code that builds the action lists, from the resource's hooks or else the
/// defaults. Without its own lists, a resource shows Edit and Delete in each row's menu, offers
/// Delete on the selected records, View and Delete in the edit page's header, which a simple
/// resource hasn't, Edit in the View page's, and its import and export in the list's. A relation
/// manager shows Edit and Delete in each row, nothing to select, and Create in its header.
pub(super) fn action_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    match declaration.manager {
        None => resource_lists(declaration, exchange),
        Some(_) => manager_lists(declaration),
    }
}

/// The list that the hook `name` returns, a `kind` of the module `module`, or else `default`.
fn list(
    declaration: &Declaration,
    name: &str,
    kind: &str,
    module: &str,
    generic: &str,
    default: TokenStream,
) -> syn::Result<TokenStream> {
    match declaration.function(name) {
        Some(actions) if declaration.manager.is_some() && name.ends_with("_header_actions") => {
            Err(syn::Error::new_spanned(
                &actions.sig.ident,
                format!(
                    "a relation manager has no pages of its own, so it has no `{name}`: declare it in the related model's \
                 resource, or list the manager's header actions in `header_actions`"
                ),
            ))
        }
        Some(actions) if declaration.args.simple && matches!(name, "create_header_actions" | "edit_header_actions") => {
            Err(syn::Error::new_spanned(
                &actions.sig.ident,
                format!(
                    "a simple resource creates and edits its records in its list's modals, which have no header, so it \
                     has no `{name}`: remove it, or remove `simple` to give the records their own pages"
                ),
            ))
        }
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
    }
}

fn resource_lists(declaration: &Declaration, exchange: &Exchange) -> syn::Result<TokenStream> {
    let Declaration {
        resource,
        user,
        user_name,
        ..
    } = *declaration;
    let function = |name: &str| declaration.function(name);
    let lists = |name: &str, kind: &str, module: &str, generic: &str, default: TokenStream| {
        list(declaration, name, kind, module, generic, default)
    };
    let (import, export) = (&exchange.import, &exchange.export);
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

fn manager_lists(declaration: &Declaration) -> syn::Result<TokenStream> {
    super::exposure::check_manager(declaration)?;
    let resource = declaration.resource;
    let lists = |name: &str, kind: &str, module: &str, generic: &str, default: TokenStream| {
        list(declaration, name, kind, module, generic, default)
    };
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
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_without_its_own_lists_shows_the_defaults() {
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let exchange = Exchange::of(declaration).unwrap();
                let code = action_lists(declaration, &exchange).unwrap().to_string();
                assert!(code.contains(":: halogen :: action :: DeleteBulkAction"), "{code}");
                assert!(code.contains("let view_actions = :: halogen :: action :: Actions :: new () . add :: < :: halogen :: action :: EditAction > ()"), "{code}");
            },
        );
    }

    #[test]
    fn a_resources_lists_come_from_its_hooks_which_list_rather_than_run() {
        let hooks = quote!(
            impl PostResource {
                fn record_actions(actions: Actions<Self>) -> Actions<Self> {
                    actions
                }

                async fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
                    actions
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let exchange = Exchange::of(declaration).unwrap();
            let error = action_lists(declaration, &exchange).err().unwrap().to_string();
            assert!(
                error.starts_with("`toolbar_actions` lists the actions rather than running them"),
                "{error}"
            );
            let record_actions = list(declaration, "record_actions", "Actions", "action", "<Self>", quote!());
            assert_eq!(
                record_actions.unwrap().to_string(),
                "Self :: record_actions (:: halogen :: action :: Actions :: new ())"
            );
        });
    }
}
