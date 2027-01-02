use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

const INTERFACES: [(&str, &str); 2] = [("ai", "AiAccess"), ("api", "ApiAccess")];

pub(super) fn exposures(declaration: &Declaration) -> syn::Result<TokenStream> {
    let resource = declaration.resource;
    let mut code = TokenStream::new();
    for (hook, kind) in INTERFACES {
        let module = syn::Ident::new(hook, proc_macro2::Span::call_site());
        let kind = syn::Ident::new(kind, proc_macro2::Span::call_site());
        code.extend(quote! {
            let #module = <::halogen::macro_support::Exposure as ::core::convert::From<::halogen::#module::#kind<Self>>>::from(
                <Self as ::halogen::ResourceHooks>::#module(),
            );
        });
    }
    code.extend(quote!(let program = ::halogen::macro_support::program_exposure();));
    code.extend(super::pageless::represented(declaration));
    code.extend(quote! {
        for (hook, exposure) in [("ai", &ai), ("api", &api)] {
            for name in exposure.actions() {
                let runs = [&record_actions, &index_actions, &create_actions, &edit_actions, &view_actions]
                    .into_iter()
                    .chain(sub_navigation.iter().filter_map(::halogen::SubNavigationPage::header_actions))
                    .chain(relation_managers.iter().filter_map(|registered| registered.manager().owner_actions()))
                    .any(|actions| actions.find(name).is_ok() || actions.find_record_less(name).is_ok())
                    || toolbar_actions.find_record_less(name).is_ok();
                if !runs {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the action `{name}`, which the resource doesn't run: show it in \
                         `record_actions`, a page's header actions or `toolbar_actions`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
            let deletes = exposure.allows(&::halogen::ai::Operation::Delete);
            let delete = <::halogen::action::DeleteAction as ::halogen::action::ActionName>::NAME;
            let run = [&record_actions, &edit_actions, &view_actions]
                .into_iter()
                .chain(sub_navigation.iter().filter_map(::halogen::SubNavigationPage::header_actions))
                .any(|actions| actions.find(delete).is_ok());
            if deletes && !run {
                problems.push(::std::format!(
                    "{}'s `{hook}` opens deleting a record, which the resource doesn't run: show `DeleteAction` in \
                     `record_actions` or a record page's header actions",
                    ::core::stringify!(#resource),
                ));
            }
            for name in exposure.bulk_actions() {
                if toolbar_actions.find(name).is_err() {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the bulk action `{name}`, which the resource doesn't run: show it in \
                         `toolbar_actions`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
            for relation in exposure.relation_managers() {
                if !relation_managers.iter().any(|manager| manager.manager().relationship() == *relation) {
                    problems.push(::std::format!(
                        "{}'s `{hook}` opens the relation manager of `{relation}`, which the resource doesn't have: \
                         list it in `relation_managers` or `record_sub_navigation`",
                        ::core::stringify!(#resource),
                    ));
                }
            }
        }
    });
    Ok(code)
}
