use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Ident, LitStr};

use super::Declaration;
use super::relations::relation_name;
use crate::columns::{Relationship, is_relationship_constraint};

pub(super) struct RelationFilters {
    pub(super) offer_related: TokenStream,
    pub(super) names: Vec<LitStr>,
    pub(super) types: Vec<TokenStream>,
    /// The relations that a query builder's constraints name.
    pub(super) constrained: Vec<Ident>,
}

// A filter is keyed by its relation's name, which no public laravel-rust item gives, so it comes from the relation's
// path, and a select by its foreign key column.
pub(super) fn relation_filters(
    declaration: &Declaration,
    table: &syn::ImplItemFn,
    relation_filters: &[Relationship],
    relationships: &[Relationship],
) -> RelationFilters {
    let Declaration { model, user, .. } = *declaration;
    let names: Vec<LitStr> = relation_filters
        .iter()
        .map(|filter| relation_name(&filter.key))
        .collect();
    let offer_related = (!names.is_empty()).then(|| {
        quote! {
            fn offer_related<'a>(
                &'a self,
                user: ::core::option::Option<&'a #user>,
                related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
                schema: &'a mut ::halogen::schema::Table,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::halogen::macro_support::offer_related(&self.table, &[#(#names),*], user, related, schema)
            }
        }
    });
    let selects = relationships.iter().map(|Relationship { key, related }| {
        quote_spanned!(related.span()=>
            (::laravel::model::Column::name(&ResourceModel::#key), ::core::any::TypeId::of::<#related>())
        )
    });
    let filters = relation_filters.iter().zip(&names).map(|(Relationship { related, .. }, name)| {
        quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>()))
    });
    RelationFilters {
        offer_related: offer_related.unwrap_or_default(),
        types: selects.chain(filters).collect(),
        constrained: constraint_relations(model, table),
        names,
    }
}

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
