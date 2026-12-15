//! The table's relationship filters and constraints: the options that a relationship filter offers,
//! and the conditions that keep the records whose relation relates the chosen records, or none.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Ident, LitStr};

use super::Declaration;
use crate::columns::{Relationship, is_relationship_constraint};

/// The relationship filters' code.
pub(super) struct RelationFilters {
    /// Fills each relationship filter's options into the list's schema.
    pub(super) options: TokenStream,
    /// The names of the relations that the filters go through.
    pub(super) names: Vec<LitStr>,
    /// The model that each relationship select and filter relates, keyed by its column or relation.
    pub(super) types: Vec<TokenStream>,
    /// The arms of `related_condition`.
    pub(super) related_conditions: Vec<TokenStream>,
    /// The arms of `unrelated_condition`.
    pub(super) unrelated_conditions: Vec<TokenStream>,
    /// `offered_condition`, which keeps the chosen keys among the records that a filter offers.
    pub(super) offered_condition: TokenStream,
}

/// The code of `relation_filters`, the relationship filters of `table`, beside `relationships`,
/// the relationship selects of the form.
pub(super) fn relation_filters(
    declaration: &Declaration,
    table: &syn::ImplItemFn,
    relation_filters: &[Relationship],
    relationships: &[Relationship],
) -> RelationFilters {
    let Declaration { model, user, .. } = *declaration;
    // Each relationship filter offers the records of the related model's resource that the user may
    // see, as its `query_with` narrows them, labelled by the title column or its `option_label_with`,
    // and no options to the users who may see none. It reads one record more than the page carries,
    // which tells that the filter searches the rest, and none when it searches them all. A filter is
    // keyed by its relation's name, which no public laravel-rust item gives, so it comes from the
    // relation's path.
    let relation_name = |relation: &Ident| LitStr::new(&relation.unraw().to_string(), relation.span());
    let filter_relationship_options = relation_filters.iter().map(|Relationship { key, related, .. }| {
        let name = relation_name(key);
        quote_spanned!(related.span()=>
            {
                let key = #name;
                let mut options = ::std::vec::Vec::new();
                // A guest's list offers no related records.
                if let ::core::option::Option::Some(user) = user
                    && table.loads_relationship_options(key)
                    && let ::core::option::Option::Some((_, resource)) = related.iter().find(|(name, _)| *name == key)
                    && let ::core::option::Option::Some(record_options) =
                        table.relationship_options(key, ::halogen::form::OPTIONS_LIMIT + 1)
                {
                    options = ::halogen::Resource::<#user>::reads(*resource)
                        .record_options(user, &record_options)
                        .await?
                        .into_items();
                }
                table.fill_relationship_options(&mut schema.table, key, options);
            }
        )
    });

    let relation_filter_names: Vec<LitStr> = relation_filters
        .iter()
        .map(|Relationship { key, .. }| relation_name(key))
        .collect();
    let filter_relationship_options = if relation_filters.is_empty() {
        quote!(let _ = related;)
    } else {
        quote!(#(#filter_relationship_options)*)
    };

    // A select is keyed by its foreign key column, and a filter by its relation.
    let relationship_types = relationships
        .iter()
        .map(|Relationship { key, related, .. }| {
            quote_spanned!(related.span()=>
                (::laravel::model::Column::name(&ResourceModel::#key), ::core::any::TypeId::of::<#related>())
            )
        })
        .chain(relation_filters.iter().map(|Relationship { key, related, .. }| {
            let name = relation_name(key);
            quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>()))
        }))
        .collect::<Vec<_>>();
    // A relationship filter keeps the records whose relation relates one of the chosen keys, read as
    // the related model's key, or with its empty option, relates none.
    let related_conditions = relation_filters.iter().map(|Relationship { key, related, .. }| {
        let name = relation_name(key);
        quote_spanned!(related.span()=>
            if name == #name {
                let keys: ::std::vec::Vec<<#related as ::laravel::model::Model>::Key> =
                    keys.iter().filter_map(::halogen::macro_support::decode_key).collect();
                return (!keys.is_empty()).then(|| {
                    ::laravel::model::Relation::exists_where(
                        ResourceModel::#key,
                        <#related as ::laravel::model::Model>::META.key.is_in(keys),
                    )
                });
            }
        )
    });
    // A relationship filter whose `query_with` narrows the records that it offers keeps the records
    // related to one of the chosen keys among those, in the same query, and a guest, who is offered
    // none, no record.
    let offered_conditions = relation_filters.iter().map(|Relationship { key, related, .. }| {
        let name = relation_name(key);
        quote_spanned!(related.span()=>
            if name == #name {
                let ::core::option::Option::Some(user) = user else {
                    return ::core::result::Result::Ok(::core::option::Option::Some(::laravel::db::any(
                        ::std::vec::Vec::<::laravel::db::Condition>::new(),
                    )));
                };
                let keys: ::std::vec::Vec<<#related as ::laravel::model::Model>::Key> =
                    keys.iter().filter_map(::halogen::macro_support::decode_key).collect();
                if keys.is_empty() {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                }
                let offered = table
                    .relationship_query(name, #related::query(), user)?
                    .select_column(<#related as ::laravel::model::Model>::META.key);
                return ::core::result::Result::Ok(::core::option::Option::Some(::laravel::model::Relation::exists_where(
                    ResourceModel::#key,
                    <#related as ::laravel::model::Model>::META.key.is_in(keys)
                        & <#related as ::laravel::model::Model>::META.key.is_in(offered),
                )));
            }
        )
    });
    let offered_condition = quote! {
        /// The condition that the relation `name` of a relationship filter relates the record of one
        /// of `keys` among those that the filter offers `user`, as `related_condition` gives it when
        /// the filter narrows none.
        fn offered_condition(
            table: &::halogen::table::Table<ResourceModel>,
            name: &str,
            keys: &[Value],
            user: ::core::option::Option<&#user>,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            if !table.narrows_relationship(name) {
                return ::core::result::Result::Ok(related_condition(name, keys));
            }
            let _ = user;
            #(#offered_conditions)*
            ::core::result::Result::Ok(related_condition(name, keys))
        }
    };
    // A relationship filter's empty option, and a query builder's relationship constraint, keep the
    // records whose relation relates none.
    let mut unrelated: Vec<&Ident> = relation_filters.iter().map(|Relationship { key, .. }| key).collect();
    let constrained = constraint_relations(model, table);
    for relation in &constrained {
        if !unrelated.contains(&relation) {
            unrelated.push(relation);
        }
    }
    let unrelated_conditions = unrelated.iter().map(|key| {
        let name = relation_name(key);
        quote_spanned!(key.span()=>
            if name == #name {
                return ::core::option::Option::Some(!::laravel::model::Relation::exists(ResourceModel::#key));
            }
        )
    });
    RelationFilters {
        options: filter_relationship_options,
        names: relation_filter_names,
        types: relationship_types,
        related_conditions: related_conditions.collect(),
        unrelated_conditions: unrelated_conditions.collect(),
        offered_condition,
    }
}

/// The relations of the model `model` that `RelationshipConstraint::new(Model::relation)` calls in
/// `table()` constrain.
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
