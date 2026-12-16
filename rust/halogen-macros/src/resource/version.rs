use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::Declaration;

pub(super) struct Version {
    pub(super) is_checked: bool,
    pub(super) increment: TokenStream,
    pub(super) increment_saved: Option<TokenStream>,
    pub(super) add: Option<TokenStream>,
    pub(super) take: Option<TokenStream>,
    pub(super) fns: Option<TokenStream>,
    pub(super) current: TokenStream,
    pub(super) check_field: Option<TokenStream>,
}

impl Version {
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
                /// The value of the record's version column or `updated_at`, as a token (D24).
                fn version_column(model: &ResourceModel) -> ::core::option::Option<Value> {
                    let name: ::core::option::Option<&str> = #version_column;
                    name.and_then(|name| {
                        <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                    })
                    .and_then(|column| token((column.value)(model)))
                }

                /// The record's version token (D24), from its version column or `updated_at`, or else
                /// from `projected`, its edit record with the items of its has-many repeaters.
                fn version_of(model: &ResourceModel, projected: &Value) -> Value {
                    let column = version_column(model);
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
        // `updated_at`, or else from its edit record, which the row's state and the run read alike, and which
        // only a token made of it encodes.
        let column_alone = (!has_children).then(|| {
            quote! {
                if let ::core::option::Option::Some(version) = version_column(model) {
                    return ::core::result::Result::Ok(::core::option::Option::Some(version));
                }
            }
        });
        let current_version = if version_check {
            quote! {
                /// The record's version token (D24), which an action that requires one compares.
                fn current_version(resource: &#resource, model: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                    #column_alone
                    ::core::result::Result::Ok(::core::option::Option::Some(version_of(model, &edit_record(resource, model)?)))
                }
            }
        } else {
            quote! {
                /// A resource without its version check has no version token for an action to compare.
                fn current_version(_: &#resource, _: &ResourceModel) -> ::laravel::Result<::core::option::Option<Value>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            }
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
                        let theirs = ::halogen::macro_support::record_object::<ResourceModel>(theirs)?;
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
