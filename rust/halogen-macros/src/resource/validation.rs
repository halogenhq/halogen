use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Ident;
use syn::spanned::Spanned;

use super::Declaration;
use super::columns::ruled_columns;
use crate::columns::Relationship;

pub(super) fn rules(declaration: &Declaration) -> (TokenStream, Vec<Ident>) {
    match declaration.function("rules") {
        Some(rules) => {
            let call = declaration.call(rules);
            (
                quote!(::laravel::validation::Rules::from(#call(user, record))),
                ruled_columns(declaration.model, rules),
            )
        }
        None => (
            quote!({
                let _ = (user, record);
                ::laravel::validation::Rules::new()
            }),
            Vec::new(),
        ),
    }
}

pub(super) struct Validation<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) columns: &'a [Ident],
    pub(super) relationships: &'a [Relationship],
    pub(super) rules: &'a TokenStream,
}

pub(super) fn validation(parts: Validation) -> TokenStream {
    let Validation {
        user,
        columns,
        relationships,
        rules,
    } = parts;
    // The record a relationship chooses must exist, so that a bad key is a field error rather than
    // a foreign key violation or an orphan row.
    let exists: Vec<TokenStream> = relationships
        .iter()
        .map(|Relationship { key, related, .. }| {
            quote_spanned!(related.span()=>
                .field(
                    ::laravel::model::Column::name(&ResourceModel::#key),
                    [<::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::exists(
                        <#related as ::laravel::model::Model>::META.key,
                    )],
                )
            )
        })
        .collect();
    let rules = if exists.is_empty() {
        rules.clone()
    } else {
        quote! {
            let rules = #rules;
            rules #(#exists)*
        }
    };
    let decoded = if columns.is_empty() {
        quote!(let _ = form;)
    } else {
        quote!(#(let _ = take(form, ResourceModel::#columns);)*)
    };
    quote! {
        /// The `unique` rule of a form column, on the model's table and connection.
        fn unique_rule(column: &str) -> ::core::option::Option<::laravel::validation::Unique> {
            let _ = column;
            #(
                if column == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return (&Lookup(ResourceModel::#columns)).rule();
                }
            )*
            ::core::option::Option::None
        }

        /// The rules of a save of `record`, or of a create, by `user`.
        fn rules(user: &#user, record: ::core::option::Option<&ResourceModel>) -> ::laravel::validation::Rules {
            #rules
        }

        /// Takes the values of the form's columns from `form`, decoded as a save takes them.
        fn decode(form: &mut ::halogen::macro_support::FormInput) {
            #decoded
        }
    }
}
