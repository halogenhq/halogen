//! The table's search: the columns and relations that it looks in.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

/// `search_condition`, which matches a term of the search in a searchable column, `is_text_column`,
/// which tells the text columns that a full-text search looks in, and `can_search`, which tells the
/// columns it knows. A relationship's column matches through its relation, a text column with
/// `text_matches`, and any other column when the term decodes as its type and equals its value, an
/// exact match that an index finds. Each of the model's `columns` is told apart by its type, as
/// `Lookup` does, so the macro never writes a type.
pub(super) fn search(relation_searches: &[TokenStream], relation_keys: &[LitStr], columns: &[Ident]) -> TokenStream {
    let helpers = (!columns.is_empty()).then(|| {
        quote! {
            struct Searched<T>(::laravel::model::Column<ResourceModel, T>);

            trait MatchesText {
                fn is_text(&self) -> bool {
                    true
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl MatchesText for &&Searched<::std::string::String> {
                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let column = qualified(::laravel::model::Column::name(&self.0));
                    ::core::result::Result::Ok(::core::option::Option::Some(text_matches(&column, term, folded, mode)?))
                }
            }

            impl MatchesText for &&Searched<::core::option::Option<::std::string::String>> {
                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let column = qualified(::laravel::model::Column::name(&self.0));
                    ::core::result::Result::Ok(::core::option::Option::Some(text_matches(&column, term, folded, mode)?))
                }
            }

            trait MatchesValue {
                fn is_text(&self) -> bool {
                    false
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            // A number or a key decodes from the term as JSON, and an enum or a UUID as a string.
            // A term that decodes as `null` matches nothing, rather than the rows without a value.
            impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>>
                MatchesValue for &Searched<T>
            {
                fn condition(
                    &self,
                    term: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    let decoded = ::halogen::json::from_value::<T>(Value::String(::std::string::String::from(term)))
                        .or_else(|_| ::halogen::json::from_str(term));
                    let ::core::result::Result::Ok(value) = decoded else {
                        return ::core::result::Result::Ok(::core::option::Option::None);
                    };
                    let value: ::laravel::db::Value<'static> = value.into();
                    let condition = (!is_null(&value)).then(|| column(::laravel::model::Column::name(&self.0)).eq(value));
                    ::core::result::Result::Ok(condition)
                }
            }

            trait MatchesNothing {
                fn is_text(&self) -> bool {
                    false
                }

                fn condition(
                    &self,
                    term: &str,
                    folded: bool,
                    mode: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>>;
            }

            impl<T> MatchesNothing for Searched<T> {
                fn condition(
                    &self,
                    _: &str,
                    _: bool,
                    _: ::halogen::table::SearchMode,
                ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
                    ::core::result::Result::Ok(::core::option::Option::None)
                }
            }
        }
    });
    quote! {
        /// The condition that the term `term` of a search puts on the searchable column `name`, or
        /// `None` when no value of the column can match it. A text column's ignores case and accents
        /// when `folded`, and matches through a trigram index in `mode`'s `Trigram`.
        async fn search_condition(
            name: &str,
            term: &str,
            folded: bool,
            mode: ::halogen::table::SearchMode,
        ) -> ::laravel::Result<::core::option::Option<::laravel::db::Condition>> {
            let _ = (name, term, folded, mode);
            #(#relation_searches)*
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return (&&&Searched(ResourceModel::#columns)).condition(term, folded, mode);
                }
            )*
            ::core::result::Result::Ok(::core::option::Option::None)
        }

        /// Whether the searchable column `name` is one of the model's text columns, which a
        /// full-text search looks in.
        fn is_text_column(name: &str) -> bool {
            let _ = name;
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return (&&&Searched(ResourceModel::#columns)).is_text();
                }
            )*
            false
        }

        /// Whether `search_condition` knows the column `name`: a column that `table()` names as
        /// `Model::field`, or a relationship's column.
        fn can_search(name: &str) -> bool {
            [#(#relation_keys,)* #(::laravel::model::Column::name(&ResourceModel::#columns)),*].contains(&name)
        }

        #helpers
    }
}
