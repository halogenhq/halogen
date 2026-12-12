//! The validation of a form's input: the resource's `rules`, the unique rule of each column, and
//! the checks that the records which its relationships choose exist.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Ident;
use syn::spanned::Spanned;

use super::Declaration;
use super::columns::ruled_columns;
use super::links::Links;
use crate::columns::Relationship;

/// The resource's `rules`, which return `halogen::form::Rules`, typed by its model's columns, and
/// the columns that they check, which the panel checks at boot against the form's fields.
pub(super) fn rules(declaration: &Declaration) -> (TokenStream, Vec<Ident>) {
    let Declaration { resource, model, .. } = *declaration;
    match declaration.function("rules") {
        Some(rules) => {
            let name = &rules.sig.ident;
            (
                quote!(::laravel::validation::Rules::from(#resource::#name(user, record))),
                ruled_columns(model, rules),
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

/// What a form's validation reads: its rules, its columns, and the relationships and links that it
/// checks and decodes.
pub(super) struct Validation<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) columns: &'a [Ident],
    /// The relationship selects, whose chosen records must exist.
    pub(super) relationships: &'a [Relationship],
    pub(super) links: &'a Links,
    /// Whether the form links records through a `#[belongs_to_many]` field.
    pub(super) has_links: bool,
    pub(super) rules: &'a TokenStream,
}

/// The validation of a form's input against its rules, with the unique rule of each column.
pub(super) fn validation(parts: Validation) -> TokenStream {
    let Validation {
        user,
        columns,
        relationships,
        links,
        has_links,
        rules,
    } = parts;
    let Links {
        check_exists,
        link_stored,
        ..
    } = links;
    // The record a relationship chooses must exist, so that a bad key is a field error rather than
    // a foreign key violation or an orphan row.
    let exists = relationships.iter().map(|Relationship { key, related, .. }| {
        quote_spanned!(related.span()=>
            .field(
                ::laravel::model::Column::name(&ResourceModel::#key),
                [<::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::exists(
                    <#related as ::laravel::model::Model>::META.key,
                )],
            )
        )
    });
    // A save takes the keys of the `#[belongs_to_many]` fields from its input before it writes.
    let links_mut = has_links.then(|| quote!(mut));
    // A Precognition request decodes the values as the write takes them, and stops before it.
    let decode_links = has_links.then(|| quote!(let _ = take_links(form);));
    let decoded = match columns.is_empty() && !has_links {
        true => quote!(_),
        false => quote!(form),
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

        async fn validate(
            form: &::halogen::form::Form<ResourceModel>,
            operation: ::halogen::form::Operation,
            user: &#user,
            record: ::core::option::Option<&ResourceModel>,
            input: Map<String, Value>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
            imported: &[&str],
        ) -> ::laravel::Result<::halogen::macro_support::FormInput> {
            let rules = #rules #(#exists)*;
            // The rule ignores the edited record, then the field's `unique_where` changes it. A field's
            // `unique_in` names another column, whose rule ignores the record when the column is its model's.
            let unique = |column: &'static str| -> ::laravel::validation::Rule {
                let field = form.fields().find(|field| field.name() == column);
                let edited = record.map(|record| record as &(dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync));
                if let ::core::option::Option::Some(rule) = field.and_then(|field| field.unique_in_rule(edited)) {
                    return rule;
                }
                let rule = tenant_unique(unique_rule(column).expect("`new` checks that every unique field has a rule"));
                let rule = match record {
                    ::core::option::Option::Some(record) => rule
                        .ignore(key_of(record))
                        .ignore_column(<ResourceModel as ::laravel::model::Model>::META.key.name()),
                    ::core::option::Option::None => rule,
                };
                match field {
                    ::core::option::Option::Some(field) => field.modify_unique(rule).into(),
                    ::core::option::Option::None => rule.into(),
                }
            };
            // An edit's conditions read the record's values for the fields its input leaves out,
            // and the keys that its relations link for its `#[belongs_to_many]` fields.
            let #links_mut stored = match record {
                ::core::option::Option::Some(record) => match to_json(record)? {
                    Value::Object(stored) => ::core::option::Option::Some(stored),
                    _ => return ::core::result::Result::Err(::laravel::abort(500)),
                },
                ::core::option::Option::None => ::core::option::Option::None,
            };
            #link_stored
            // A relationship that ignores the record being edited may not choose it.
            let except = match record {
                ::core::option::Option::Some(record) => ::core::option::Option::Some(route_key(&to_json(record)?)?),
                ::core::option::Option::None => ::core::option::Option::None,
            };
            let input = ::halogen::macro_support::FormInput::validate(
                form,
                operation,
                user,
                input,
                stored.as_ref(),
                rules,
                &required(),
                imported,
                unique,
            )
            .await?;
            #check_exists
            input
                .check_relationships(form, user, related, stored.as_ref(), except.as_deref())
                .await?;
            input
                .stop_precognition(form, operation, user, |#decoded| {
                    #(let _ = take(form, ResourceModel::#columns);)*
                    #decode_links
                })
                .await?;
            ::core::result::Result::Ok(input)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;
    use crate::resource::links::links;

    #[test]
    fn the_validation_checks_each_relationship_that_exists() {
        let columns = [Ident::new("title", proc_macro2::Span::call_site())];
        let author = Relationship {
            key: quote::format_ident!("user_id"),
            related: syn::parse_quote!(User),
        };
        let code = validation(Validation {
            user: &syn::parse_quote!(User),
            columns: &columns,
            relationships: &[author],
            links: &links(&quote::format_ident!("PostResource"), &[]),
            has_links: false,
            rules: &quote!(PostResource::rules(form)),
        })
        .to_string();
        assert!(code.contains("async fn validate"), "{code}");
        assert!(
            code.contains("DatabaseRules > :: exists (< User as :: laravel :: model :: Model > :: META . key"),
            "{code}"
        );
        assert!(code.contains("ResourceModel :: title"), "{code}");
        assert!(
            code.contains("stop_precognition (form , operation , user , | form |"),
            "{code}"
        );
    }

    #[test]
    fn the_rules_are_the_resources_or_none() {
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let (rules, columns) = rules(declaration);
                assert!(rules.to_string().contains("Rules :: new ()") && columns.is_empty());
            },
        );
    }
}
