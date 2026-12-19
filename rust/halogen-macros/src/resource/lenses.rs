use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{Expr, ImplItemFn, LitStr, Token, parse_quote};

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

    /// `table`, the resource's own, followed by `configured_table`, a registration's, and the lenses',
    /// for what reads every column that a list shows.
    pub(super) fn with_table(&self, table: &ImplItemFn, configured: Option<&ImplItemFn>) -> ImplItemFn {
        let mut tables = table.clone();
        let others: Vec<&ImplItemFn> = [configured, self.function].into_iter().flatten().collect();
        if !others.is_empty() {
            let blocks = std::iter::once(table).chain(others).map(|function| &function.block);
            tables.block = parse_quote!({ #(#blocks)* });
        }
        Vecs.visit_block_mut(&mut tables.block);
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

// A macro call holds tokens, which hide the columns in a `vec![..]` from what reads their paths, so it becomes an array.
struct Vecs;

impl VisitMut for Vecs {
    fn visit_expr_mut(&mut self, expression: &mut Expr) {
        if let Expr::Macro(call) = expression
            && call
                .mac
                .path
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "vec")
            && let Ok(items) = call
                .mac
                .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
        {
            *expression = parse_quote!([#items]);
        }
        visit_mut::visit_expr_mut(self, expression);
    }
}

#[cfg(test)]
mod tests {
    use quote::ToTokens;

    use super::*;

    #[test]
    fn the_columns_in_a_vec_are_read_beside_the_tables_own() {
        let lenses: ImplItemFn = parse_quote! {
            fn lenses() -> Vec<Lens<Post>> {
                vec![Lens::new("busy").table(|table| table.columns(vec![TextColumn::count(Post::comments)]))]
            }
        };
        let table: ImplItemFn = parse_quote! {
            fn table(table: Table<Post>) -> Table<Post> {
                table.columns((TextColumn::new(Post::title),)).default_group(std::vec![0; 2])
            }
        };
        let tables = Lenses {
            function: Some(&lenses),
        }
        .with_table(&table, None);
        let expected: ImplItemFn = parse_quote! {
            fn table(table: Table<Post>) -> Table<Post> {
                { table.columns((TextColumn::new(Post::title),)).default_group(std::vec![0; 2]) }
                { [Lens::new("busy").table(|table| table.columns([TextColumn::count(Post::comments)]))] }
            }
        };
        assert_eq!(
            tables.to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
    }
}
