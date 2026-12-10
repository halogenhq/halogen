use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// The model's columns in SQL, and the conditions that a table's filters and constraints put on them.
pub(super) fn conditions(
    related_conditions: impl Iterator<Item = impl ToTokens>,
    unrelated_conditions: impl Iterator<Item = impl ToTokens>,
    table_columns: &[impl ToTokens],
    lookup_columns: &[impl ToTokens],
) -> TokenStream {
    quote! {
        fn column(name: &str) -> ::laravel::db::Expr {
            ::laravel::db::col(qualified(name))
        }

        use ::halogen::macro_support::quote_column;

        /// The model's column `name`, named with its table, as the list's joins need.
        fn qualified(name: &str) -> ::std::string::String {
            ::std::format!("{}.{name}", <ResourceModel as ::laravel::model::Model>::META.table)
        }

        fn text_matches(
            column: &str,
            term: &str,
            folded: bool,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::laravel::db::Condition> {
            ::halogen::macro_support::text_matches::<ResourceModel>(column, term, folded, mode)
        }

        /// The condition of a filter's constraint, or `None` for a value that its column can't
        /// take, and for a `QueryFilter`'s, which its method applies. A query builder's group of
        /// rules is `None` when one of its rules is.
        fn condition(constraint: ::halogen::table::Constraint) -> ::core::option::Option<::laravel::db::Condition> {
            use ::halogen::table::Constraint;
            ::core::option::Option::Some(match constraint {
                Constraint::IsNull(name) => column(name).is_null(),
                Constraint::IsNotNull(name) => column(name).is_not_null(),
                Constraint::Equals(name, value) => column(name).eq(literal(name, value)?),
                Constraint::In(name, values) => column(name).is_in(
                    values
                        .into_iter()
                        .map(|value| literal(name, value))
                        .collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                ),
                Constraint::Gt(name, value) => column(name).gt(literal(name, value)?),
                Constraint::Gte(name, value) => column(name).ge(literal(name, value)?),
                Constraint::Lt(name, value) => column(name).lt(literal(name, value)?),
                Constraint::Lte(name, value) => column(name).le(literal(name, value)?),
                Constraint::Between(name, low, high) => {
                    column(name).between(literal(name, low)?, literal(name, high)?)
                }
                Constraint::Contains(name, text) => column(name).contains(text),
                Constraint::StartsWith(name, text) => column(name).starts_with(text),
                Constraint::EndsWith(name, text) => column(name).ends_with(text),
                Constraint::Related(name, keys) => related_condition(name, &keys)?,
                Constraint::Unrelated(name) => unrelated_condition(name)?,
                Constraint::All(constraints) => ::laravel::db::all(
                    constraints.into_iter().map(condition).collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                ),
                Constraint::Any(constraints) => ::laravel::db::any(
                    constraints.into_iter().map(condition).collect::<::core::option::Option<::std::vec::Vec<_>>>()?,
                ),
                Constraint::Not(constraint) => !condition(*constraint)?,
                Constraint::Query(..) | Constraint::TabQuery(..) | Constraint::TernaryQuery(..) | Constraint::Trashed(..) => {
                    return ::core::option::Option::None;
                }
            })
        }

        /// The condition that the relation `name` of a relationship filter relates a record whose
        /// key is one of `keys`. `None` when no key decodes as the related model's.
        fn related_condition(name: &str, keys: &[Value]) -> ::core::option::Option<::laravel::db::Condition> {
            let _ = (name, keys);
            #(#related_conditions)*
            ::core::option::Option::None
        }

        /// The condition that the relation `name` of a relationship filter relates no record.
        fn unrelated_condition(name: &str) -> ::core::option::Option<::laravel::db::Condition> {
            let _ = name;
            #(#unrelated_conditions)*
            ::core::option::Option::None
        }

        /// A filter's value bound as the type of the table's column `name`, so that a date or a
        /// timestamp compares as one rather than as text. `None` for a value that doesn't decode
        /// as the column's type, or that is `null`. A column of a type that doesn't decode from
        /// JSON binds the value as `untyped` does.
        fn literal(name: &str, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#table_columns) {
                    return (&&Filtered(ResourceModel::#table_columns)).literal(value);
                }
            )*
            let _ = name;
            untyped(value)
        }

        /// A value that an import looks a record up by, bound as the type of the model's column
        /// `name`, as `literal` binds a filter's.
        fn lookup_literal(name: &str, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#lookup_columns) {
                    return (&&Filtered(ResourceModel::#lookup_columns)).literal(value);
                }
            )*
            let _ = name;
            untyped(value)
        }

        // A column's type that decodes from JSON and binds, or any other, told apart as
        // `Nullable` is. The column is the model's, or a related model's.
        struct Filtered<N, T>(::laravel::model::Column<N, T>);

        trait TypedLiteral {
            fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr>;
        }

        impl<N, T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>>
            TypedLiteral for &Filtered<N, T>
        {
            fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                let value: ::laravel::db::Value<'static> = ::halogen::json::from_value::<T>(value).ok()?.into();
                (!is_null(&value)).then(|| ::laravel::db::expr(value))
            }
        }

        trait UntypedLiteral {
            fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr>;
        }

        impl<N, T> UntypedLiteral for Filtered<N, T> {
            fn literal(&self, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                untyped(value)
            }
        }

        /// A filter's value as a bound value: a boolean, a string, or a whole or decimal number.
        fn untyped(value: Value) -> ::core::option::Option<::laravel::db::Expr> {
            ::core::option::Option::Some(match value {
                Value::Bool(value) => ::laravel::db::expr(value),
                Value::String(value) => ::laravel::db::expr(value),
                Value::Number(value) => match value.as_i64() {
                    ::core::option::Option::Some(value) => ::laravel::db::expr(value),
                    ::core::option::Option::None => ::laravel::db::expr(value.as_f64()?),
                },
                _ => return ::core::option::Option::None,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_conditions_run_on_the_models_connection_with_the_filters_relations() {
        let code = conditions(
            [quote!(related_by_author)].into_iter(),
            [quote!(unrelated_by_author)].into_iter(),
            &[quote!(status)],
            &[quote!(slug)],
        )
        .to_string();
        assert!(
            code.contains("text_matches :: < ResourceModel > (column , term , folded , mode)"),
            "{code}"
        );
        assert!(
            code.contains("related_by_author") && code.contains("unrelated_by_author"),
            "{code}"
        );
        assert!(code.contains("Filtered (ResourceModel :: status)"), "{code}");
        assert!(code.contains("Filtered (ResourceModel :: slug)"), "{code}");
    }
}
