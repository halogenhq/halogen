//! The record's version token (D24): its column, its value in the edit record, and the check of
//! the version that a save sends back, which answers a save from a stale version with a conflict.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::Declaration;

/// The version's code, each part `None` or empty with `without_version_check`.
pub(super) struct Version {
    /// Whether the resource checks the version a save sends back.
    pub(super) is_checked: bool,
    /// Increments the version column in an update's builder, since the column counts the saves.
    pub(super) increment: TokenStream,
    /// Increments the version column of a record that a replaced save wrote.
    pub(super) increment_saved: Option<TokenStream>,
    /// Adds the version to the edit record.
    pub(super) add: Option<TokenStream>,
    /// Takes the version from a save's input.
    pub(super) take: Option<TokenStream>,
    /// `version_of` and `token`, which read a record's token.
    pub(super) fns: Option<TokenStream>,
    /// `current_version`, the token that an action which requires one compares.
    pub(super) current: TokenStream,
    /// The constructor's check that no field takes the edit record's `version`.
    pub(super) check_field: Option<TokenStream>,
}

impl Version {
    /// The version of `declaration`'s records, which hold the items of their has-many repeaters when
    /// `has_children`.
    pub(super) fn of(declaration: &Declaration, has_children: bool) -> Self {
        let Declaration {
            args,
            resource,
            attribute,
            ..
        } = *declaration;
        // D24: the version token's column, its value, and the check of the version a save sends back.
        let version_check = !args.without_version_check;
        let version_column = match &args.version {
            Some(column) => quote_spanned!(column.span()=> {
                let column: ::laravel::model::Column<ResourceModel, _> = #column;
                ::core::option::Option::Some(::laravel::model::Column::name(&column))
            }),
            None => quote!(
                <ResourceModel as ::laravel::model::Model>::META
                    .updated_at
                    .map(|stamp| stamp.name)
            ),
        };
        // A version column counts the saves, so each one increments it, a replaced save's too.
        let increment_version = match &args.version {
            Some(column) => quote_spanned!(column.span()=> let update = update.increment(#column, 1);),
            None => TokenStream::new(),
        };
        let increment_saved = args.version.as_ref().map(|column| {
            quote_spanned!(column.span()=>
                record.update().increment(#column, 1).await?;
            )
        });
        let add_version = version_check.then(|| {
            quote! {
                let version = version_of(model, &record);
                if let Value::Object(record) = &mut record {
                    record.insert(::std::string::String::from("version"), version);
                }
            }
        });
        let take_version = version_check.then(|| {
            quote! {
                let mut input = input;
                let version = input.remove("version");
            }
        });
        // A has-many repeater's related records change without the record, whose version column
        // stays as it was, so the token is a hash of the column's value and of the edit record, which
        // holds the related records.
        let children_in_token = has_children.then(|| {
            quote! {
                let column = column.map(|column| {
                    ::halogen::macro_support::version_token(::core::option::Option::None, &Value::Array(::std::vec![column, projected.clone()]))
                });
            }
        });
        let version_fns = version_check.then(|| {
            quote! {
                /// The record's version token (D24), from its version column or `updated_at`, or else
                /// from `projected`, its edit record with the items of its has-many repeaters.
                fn version_of(model: &ResourceModel, projected: &Value) -> Value {
                    let name: ::core::option::Option<&str> = #version_column;
                    let column = name
                        .and_then(|name| {
                            <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                        })
                        .and_then(|column| token((column.value)(model)));
                    #children_in_token
                    ::halogen::macro_support::version_token(column, projected)
                }

                /// A version column's value as a token: an integer, or a time as text.
                fn token(value: ::laravel::db::Value<'_>) -> ::core::option::Option<Value> {
                    use ::laravel::db::Value as Db;
                    ::core::option::Option::Some(match value {
                        Db::SmallInteger(::core::option::Option::Some(value)) => value.into(),
                        Db::Integer(::core::option::Option::Some(value)) => value.into(),
                        Db::BigInteger(::core::option::Option::Some(value)) => value.into(),
                        Db::UnsignedInteger(::core::option::Option::Some(value)) => value.into(),
                        Db::Timestamp(::core::option::Option::Some(value)) => Value::String(value.to_string()),
                        Db::DateTime(::core::option::Option::Some(value)) => Value::String(value.to_string()),
                        _ => return ::core::option::Option::None,
                    })
                }
            }
        });
        // An action that requires a version compares the record's own token, from its version column or
        // `updated_at`, or else from its edit record, which the row's state and the run read alike.
        let current_version = match version_check {
            true => quote! {
                /// The record's version token (D24), which an action that requires one compares.
                fn current_version(resource: &#resource, model: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                    ::core::result::Result::Ok(::core::option::Option::Some(version_of(model, &edit_record(resource, model)?)))
                }
            },
            false => quote! {
                /// A resource without its version check has no version token for an action to compare.
                fn current_version(_: &#resource, _: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            },
        };
        let check_version_field = version_check.then(|| {
            quote! {
                if form.fields().any(|field| field.name() == "version") {
                    problems.push(::std::format!(
                        "{} can't show a field named `version`: the edit page's record holds the record's version there. \
                         Add `without_version_check` to `{}`",
                        ::core::stringify!(#resource),
                        #attribute,
                    ));
                }
            }
        });
        Self {
            is_checked: version_check,
            increment: increment_version,
            increment_saved,
            add: add_version,
            take: take_version,
            fns: version_fns,
            current: current_version,
            check_field: check_version_field,
        }
    }

    /// The check of the version that an update sends back, inside its transaction: on the record
    /// that `lock` locks, the token of `theirs`, the record as it is now with its related records,
    /// which `child_theirs` and `link_theirs` add, against the save's.
    pub(super) fn check(
        &self,
        lock: &Option<TokenStream>,
        extended_mut: &Option<TokenStream>,
        child_theirs: &TokenStream,
        link_theirs: &TokenStream,
    ) -> Option<TokenStream> {
        let lock_versioned = lock;
        self.is_checked.then(|| {
            quote! {
                if let ::core::option::Option::Some(version) = &version {
                    #lock_versioned
                    let #extended_mut theirs = edit_record(self, &record)?;
                    #child_theirs
                    let current = version_of(&record, &theirs);
                    if current != *version {
                        #link_theirs
                        let Value::Object(theirs) = theirs else {
                            return ::core::result::Result::Err(::laravel::abort(500));
                        };
                        return ::core::result::Result::Ok(::halogen::macro_support::Update::Conflict(::halogen::schema::Conflict {
                            theirs,
                            version: current,
                        }));
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn the_version_comes_from_updated_at_unless_a_column_counts_the_saves() {
        let block = quote!(impl PostResource {});
        declared(
            quote!(model = Post, policy = PostPolicy),
            block.clone(),
            |declaration| {
                let version = Version::of(declaration, false);
                let fns = version.fns.unwrap().to_string();
                assert!(fns.contains(". updated_at"), "{fns}");
                assert!(version.increment.is_empty() && version.check_field.is_some());
            },
        );
        declared(
            quote!(model = Post, policy = PostPolicy, version = Post::revision),
            block.clone(),
            |declaration| {
                let version = Version::of(declaration, true);
                assert_eq!(
                    version.increment.to_string(),
                    "let update = update . increment (Post :: revision , 1) ;"
                );
                assert!(version.fns.unwrap().to_string().contains("projected . clone ()"));
            },
        );
        declared(
            quote!(model = Post, policy = PostPolicy, without_version_check),
            block,
            |declaration| {
                let version = Version::of(declaration, false);
                assert!(version.fns.is_none() && version.take.is_none());
                assert!(version.check(&None, &None, &quote!(), &quote!()).is_none());
                assert!(version.current.to_string().contains("Option :: None"));
            },
        );
    }
}
