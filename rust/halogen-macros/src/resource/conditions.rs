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

        // A table without columns reads no literal of a column's type.
        #[allow(unused_imports)]
        use ::halogen::macro_support::{TypedLiteral as _, UntypedLiteral as _};
        use ::halogen::macro_support::untyped;

        /// The table's columns and relations, which a filter's constraint puts its condition on.
        struct TableColumns;

        impl ::halogen::macro_support::FilterColumns for TableColumns {
            fn column(&self, name: &str) -> ::laravel::db::Expr {
                column(name)
            }

            fn literal(&self, name: &str, value: Value) -> ::core::option::Option<::laravel::db::Expr> {
                literal(name, value)
            }

            fn related(&self, name: &str, keys: &[Value]) -> ::core::option::Option<::laravel::db::Condition> {
                related_condition(name, keys)
            }

            fn unrelated(&self, name: &str) -> ::core::option::Option<::laravel::db::Condition> {
                unrelated_condition(name)
            }
        }

        fn condition(constraint: ::halogen::table::Constraint) -> ::core::option::Option<::laravel::db::Condition> {
            ::halogen::macro_support::condition(&TableColumns, constraint)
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
                    return (&&::halogen::macro_support::Filtered(ResourceModel::#table_columns)).literal(value);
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
                    return (&&::halogen::macro_support::Filtered(ResourceModel::#lookup_columns)).literal(value);
                }
            )*
            let _ = name;
            untyped(value)
        }
    }
}
