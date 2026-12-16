use proc_macro2::TokenStream;
use quote::quote;
use syn::{ImplItemFn, LitStr, parse_quote};

use super::Declaration;

/// The resource's `lenses`, whose tables show the model's columns beside its own.
pub(super) struct Lenses<'a> {
    function: Option<&'a ImplItemFn>,
}

impl<'a> Lenses<'a> {
    pub(super) fn of(declaration: &Declaration<'a>) -> syn::Result<Self> {
        let function = declaration.function("lenses").filter(|_| declaration.manager.is_none());
        match (function, &declaration.args.parent) {
            (Some(function), Some(_)) => Err(syn::Error::new_spanned(
                &function.sig.ident,
                "a nested resource has no `lenses`, since its list is a page of its parent record: give its table a \
                 tab instead",
            )),
            _ => Ok(Self { function }),
        }
    }

    /// `table`, the resource's own, followed by the lenses', for what reads every column that a list shows.
    pub(super) fn with_table(&self, table: &ImplItemFn) -> ImplItemFn {
        let mut tables = table.clone();
        if let Some(lenses) = self.function {
            let (own, lenses) = (&table.block, &lenses.block);
            tables.block = parse_quote!({ #own #lenses });
        }
        tables
    }

    /// The lenses that the constructor builds, with their problems among its own.
    pub(super) fn build(
        &self,
        declaration: &Declaration,
        relation_keys: &[TokenStream],
        relation_filters: &[LitStr],
    ) -> TokenStream {
        let Declaration {
            resource, model, user, ..
        } = *declaration;
        let Some(function) = self.function else {
            return quote!(::std::vec::Vec::<::halogen::macro_support::LensSpec>::new());
        };
        let call = declaration.call(function);
        quote! {
            ::halogen::macro_support::build_lenses::<#model, #user>(
                ::core::stringify!(#resource),
                #call(),
                &[#(#relation_keys),*],
                model_facts(),
                &[#(#relation_filters),*],
                &mut problems,
            )
        }
    }
}
