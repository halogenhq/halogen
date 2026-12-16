use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

pub(super) fn narrow(declaration: &Declaration) -> syn::Result<TokenStream> {
    Ok(
        match declaration.function("query").filter(|_| declaration.manager.is_none()) {
            Some(function) => {
                let call = declaration.call(function);
                let configuration = match &declaration.args.configuration {
                    Some(_) => quote!(configuration),
                    None => quote!(&()),
                };
                quote!(#call(query, user, #configuration))
            }
            None => quote!({
                let _ = user;
                query
            }),
        },
    )
}
