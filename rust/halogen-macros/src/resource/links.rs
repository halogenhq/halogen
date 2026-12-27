use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprMethodCall, Ident, LitStr, Path};

use crate::columns::{ManyRelationship, chain_root};

pub(super) struct Links {
    pub(super) names: Vec<LitStr>,
    pub(super) facts: Vec<TokenStream>,
    pub(super) types: Vec<TokenStream>,
}

pub(super) fn links(many: &[ManyRelationship], form: &syn::ImplItemFn) -> Links {
    let mut repeaters = JoinRowRepeaters::default();
    repeaters.visit_block(&form.block);
    let names: Vec<LitStr> = many
        .iter()
        .map(|many| LitStr::new(&many.relation.unraw().to_string(), many.relation.span()))
        .collect();
    let facts = names
        .iter()
        .zip(many)
        .map(|(name, ManyRelationship { relation, related, .. })| {
            let rows = repeaters.found.iter().find(|rows| rows.relation == *relation);
            if rows.is_none() && repeaters.roots.contains(relation) {
                return quote_spanned!(relation.span()=> ::core::compile_error!(
                    "a repeater over join rows lays the join row's columns out in its `schema`: without any, choose the \
                     records with `Select::belongs_to_many`"
                ));
            }
            // The relation's method, as a function that returns a `ManyToMany`, which only a `#[belongs_to_many]`
            // relation's does: any other is one type error, at the relation.
            let row = rows.map_or_else(|| quote!(_), |rows| rows.row_type());
            let many_to_many = quote_spanned!(relation.span()=>
                let relation: fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, #related, #row> =
                    ResourceModel::#relation;
            );
            match rows {
                Some(rows) => {
                    let values = rows.values();
                    let columns = &rows.columns;
                    let row = &rows.row;
                    quote_spanned!(related.span()=> {
                        #many_to_many
                        #values
                        ::halogen::macro_support::LinkFact::rows(
                            #name,
                            relation,
                            #related::query,
                            ::std::vec![#(<#row>::#columns.name()),*],
                            values,
                        )
                    })
                }
                None => quote_spanned!(related.span()=> {
                    #many_to_many
                    ::halogen::macro_support::LinkFact::new(#name, relation, #related::query)
                }),
            }
        })
        .collect();
    let types = names
        .iter()
        .zip(many)
        .map(|(name, ManyRelationship { related, .. })| {
            quote_spanned!(related.span()=> (#name, ::halogen::macro_support::ModelType::of::<#related>()))
        })
        .collect();
    Links { names, facts, types }
}

// A repeater over a `#[belongs_to_many]` relation's join rows, `Repeater::belongs_to_many(User::categories, ..)`,
// whose item form lays out the join row's columns, as `Beat::lead_editor`.
struct JoinRowRepeater {
    relation: Ident,
    row: Path,
    columns: Vec<Ident>,
}

impl JoinRowRepeater {
    fn row_type(&self) -> TokenStream {
        let row = &self.row;
        quote!(#row)
    }

    // The join row's values of one item, taken column by column as the item form validated them.
    fn values(&self) -> TokenStream {
        let Self { row, columns, .. } = self;
        quote! {
            fn values(
                item: &mut ::halogen::json::Map<::std::string::String, ::halogen::json::Value>,
            ) -> ::laravel::Result<::laravel::model::JoinValues<#row>> {
                fn decode<T: ::halogen::form::FormValue>(
                    column: ::laravel::model::Column<#row, T>,
                    value: ::halogen::json::Value,
                ) -> ::laravel::Result<T::Input> {
                    T::decode(value).ok_or_else(|| {
                        ::laravel::Error::msg(::std::format!("the join row's `{}` doesn't take its value", column.name()))
                    })
                }
                #[allow(unused_mut)]
                let mut row = <#row>::values();
                #(
                    if let ::core::option::Option::Some(value) = item.remove(<#row>::#columns.name()) {
                        row = row.#columns(decode(<#row>::#columns, value)?);
                    }
                )*
                ::core::result::Result::Ok(::core::convert::From::from(row))
            }
        }
    }
}

#[derive(Default)]
struct JoinRowRepeaters {
    found: Vec<JoinRowRepeater>,
    // The relation of each, laid out or not.
    roots: Vec<Ident>,
}

impl<'ast> Visit<'ast> for JoinRowRepeaters {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if is_join_row_repeater(call)
            && let Some(Expr::Path(relation)) = call.args.first()
            && let Some(relation) = relation.path.segments.last()
        {
            self.roots.push(relation.ident.clone());
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method == "schema"
            && let Some(root) = chain_root(call)
            && is_join_row_repeater(root)
            && let Some(Expr::Path(relation)) = root.args.first()
            && let Some(relation) = relation.path.segments.last()
        {
            let mut columns = RowColumns::default();
            for argument in &call.args {
                columns.visit_expr(argument);
            }
            if let Some(row) = columns.row {
                self.found.push(JoinRowRepeater {
                    relation: relation.ident.clone(),
                    row,
                    columns: columns.columns,
                });
            }
            self.roots.push(relation.ident.clone());
            return;
        }
        visit::visit_expr_method_call(self, call);
    }
}

fn is_join_row_repeater(call: &syn::ExprCall) -> bool {
    matches!(
        &*call.func,
        Expr::Path(function) if function.path.segments.len() == 2
            && function.path.segments[0].ident == "Repeater"
            && function.path.segments[1].ident == "belongs_to_many"
    )
}

// The columns of the join row that the item form's fields bind, as `Beat::lead_editor`: the first argument of each
// constructor in the `schema` closure.
#[derive(Default)]
struct RowColumns {
    row: Option<Path>,
    columns: Vec<Ident>,
}

impl<'ast> Visit<'ast> for RowColumns {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Some(Expr::Path(column)) = call.args.first()
            && column.path.segments.len() == 2
            && column.path.segments[1]
                .ident
                .to_string()
                .starts_with(char::is_lowercase)
        {
            let ident = column.path.segments[1].ident.clone();
            let row = Path::from(column.path.segments[0].clone());
            if self.row.as_ref().is_none_or(|found| *found == row) && !self.columns.contains(&ident) {
                self.row = Some(row);
                self.columns.push(ident);
            }
        }
        visit::visit_expr_call(self, call);
    }
}
