//! What a resource opens to the panel's MCP server and its HTTP API: its `fn mcp`, its reads unless
//! it declares one, and its `fn api`, nothing unless it declares one, each read once by the
//! constructor, with the boot check that every action, bulk action and relation manager that they
//! open is one that the resource has.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

/// The interfaces, each by its hook, which is also its module of `halogen`, and the type it returns.
const INTERFACES: [(&str, &str); 2] = [("mcp", "McpAccess"), ("api", "ApiAccess")];

/// The constructor's code that reads the hooks into `mcp` and `api` and checks them against the
/// action lists and the relation managers, which it runs after.
pub(super) fn exposures(declaration: &Declaration) -> syn::Result<TokenStream> {
    let resource = declaration.resource;
    let mut code = TokenStream::new();
    for (hook, kind) in INTERFACES {
        let module = syn::Ident::new(hook, proc_macro2::Span::call_site());
        let kind = syn::Ident::new(kind, proc_macro2::Span::call_site());
        let access = match declaration.function(hook) {
            Some(function) if function.sig.asyncness.is_some() || !function.sig.inputs.is_empty() => {
                return Err(syn::Error::new_spanned(
                    &function.sig,
                    format!(
                        "`{hook}` declares what the resource opens rather than computing it, so it takes nothing and \
                         isn't `async`: `fn {hook}() -> {kind}<Self>`"
                    ),
                ));
            }
            Some(function) => {
                let name = &function.sig.ident;
                quote!(Self::#name())
            }
            None if hook == "mcp" => quote!(::halogen::#module::#kind::read()),
            None => quote!(::halogen::#module::#kind::none()),
        };
        code.extend(quote! {
            let #module = <::halogen::Exposure as ::core::convert::From<::halogen::#module::#kind<Self>>>::from(#access);
        });
    }
    code.extend(quote! {
        for (hook, exposure) in [("mcp", &mcp), ("api", &api)] {
            for name in exposure.actions() {
                let runs = [&record_actions, &index_actions, &create_actions, &edit_actions, &view_actions]
                    .into_iter()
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

/// Rejects `fn mcp` and `fn api` on a relation manager, whose records the related model's resource
/// opens, through its own.
pub(super) fn check_manager(declaration: &Declaration) -> syn::Result<()> {
    for (hook, _) in INTERFACES {
        if let Some(function) = declaration.function(hook) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!(
                    "a relation manager opens nothing to the panel's clients on its own, so it has no `{hook}`: declare \
                     it in the related model's resource"
                ),
            ));
        }
    }
    Ok(())
}

/// The `ResourceSchema` methods that hand out what the resource opens.
pub(super) fn methods() -> TokenStream {
    quote! {
        fn mcp_access(&self) -> &::halogen::Exposure {
            &self.mcp
        }

        fn api_access(&self) -> &::halogen::Exposure {
            &self.api
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_opens_its_reads_to_mcp_and_nothing_to_the_api_by_default() {
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let code = exposures(declaration).unwrap().to_string();
                assert!(code.contains(":: halogen :: mcp :: McpAccess :: read ()"), "{code}");
                assert!(code.contains(":: halogen :: api :: ApiAccess :: none ()"), "{code}");
            },
        );
    }

    #[test]
    fn a_resource_declares_what_it_opens_rather_than_computing_it() {
        let hooks = quote!(
            impl PostResource {
                fn mcp() -> McpAccess<Self> {
                    McpAccess::none()
                }

                async fn api() -> ApiAccess<Self> {
                    ApiAccess::read()
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let error = exposures(declaration).err().unwrap().to_string();
            assert!(
                error.starts_with("`api` declares what the resource opens rather than computing it"),
                "{error}"
            );
        });
    }

    #[test]
    fn a_relation_manager_opens_nothing_of_its_own() {
        let hooks = quote!(
            impl CommentsRelationManager {
                fn mcp() -> McpAccess<Self> {
                    McpAccess::read()
                }
            }
        );
        declared(quote!(model = Comment, policy = CommentPolicy), hooks, |declaration| {
            let error = check_manager(declaration).err().unwrap().to_string();
            assert!(error.starts_with("a relation manager opens nothing"), "{error}");
        });
    }
}
