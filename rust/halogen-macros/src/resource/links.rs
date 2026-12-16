use proc_macro2::TokenStream;
use quote::quote_spanned;
use syn::LitStr;
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use crate::columns::ManyRelationship;

pub(super) struct Links {
    pub(super) names: Vec<LitStr>,
    pub(super) facts: Vec<TokenStream>,
    pub(super) types: Vec<TokenStream>,
}

pub(super) fn links(many: &[ManyRelationship]) -> Links {
    let names: Vec<LitStr> = many
        .iter()
        .map(|many| LitStr::new(&many.relation.unraw().to_string(), many.relation.span()))
        .collect();
    let facts = names
        .iter()
        .zip(many)
        .map(|(name, ManyRelationship { relation, related, .. })| {
            // The relation's method, as a function that returns a `ManyToMany`, which only a `#[belongs_to_many]`
            // relation's does: any other is one type error, at the relation.
            let many_to_many = quote_spanned!(relation.span()=>
                let relation: fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, #related, _> =
                    ResourceModel::#relation;
            );
            quote_spanned!(related.span()=> {
                #many_to_many
                ::halogen::macro_support::LinkFact::new(#name, relation, #related::query)
            })
        })
        .collect();
    let types = names
        .iter()
        .zip(many)
        .map(|(name, ManyRelationship { related, .. })| {
            quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>()))
        })
        .collect();
    Links { names, facts, types }
}
