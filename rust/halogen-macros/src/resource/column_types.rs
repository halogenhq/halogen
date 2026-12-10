use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// What the type of each of the model's columns makes of it: a lookup, a nullable or a text column.
pub(super) fn column_types(
    nullable_relations: &impl ToTokens,
    sort_columns: &[impl ToTokens],
    text_relations: &impl ToTokens,
) -> TokenStream {
    quote! {
        // `Rule::unique` decodes the input as the column's type, which only some types allow.
        // A column of any other type gets no rule, and `new` rejects a unique field on it.
        struct Lookup<T>(::laravel::model::Column<ResourceModel, T>);

        trait Typed {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
        }

        impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>> Typed
            for Lookup<T>
        {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                ::core::option::Option::Some(
                    <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::unique(self.0),
                )
            }
        }

        trait Untyped {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
        }

        impl<T> Untyped for &Lookup<T> {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                ::core::option::Option::None
            }
        }

        // Whether a column's type is an `Option`, told apart the same way.
        struct Nullable<M, T>(::laravel::model::Column<M, T>);

        trait IsOption {
            fn is_nullable(&self) -> bool;
        }

        impl<M, T> IsOption for Nullable<M, ::core::option::Option<T>> {
            fn is_nullable(&self) -> bool {
                true
            }
        }

        trait NotOption {
            fn is_nullable(&self) -> bool;
        }

        impl<M, T> NotOption for &Nullable<M, T> {
            fn is_nullable(&self) -> bool {
                false
            }
        }

        /// Whether a table column can hold NULL.
        fn is_nullable(column: &str) -> bool {
            let _ = column;
            #(
                if column == ::laravel::model::Column::name(&ResourceModel::#sort_columns) {
                    return (&Nullable(ResourceModel::#sort_columns)).is_nullable();
                }
            )*
            #nullable_relations
            false
        }

        // Whether a column's type is text, which a sort's collation orders, told apart the same way.
        struct Texts<M, T>(::laravel::model::Column<M, T>);

        trait IsText {
            fn is_text(&self) -> bool;
        }

        impl<M> IsText for Texts<M, ::std::string::String> {
            fn is_text(&self) -> bool {
                true
            }
        }

        impl<M> IsText for Texts<M, ::core::option::Option<::std::string::String>> {
            fn is_text(&self) -> bool {
                true
            }
        }

        trait NotText {
            fn is_text(&self) -> bool;
        }

        impl<M, T> NotText for &Texts<M, T> {
            fn is_text(&self) -> bool {
                false
            }
        }

        /// Whether a table column holds text.
        fn is_text(column: &str) -> bool {
            let _ = column;
            #(
                if column == ::laravel::model::Column::name(&ResourceModel::#sort_columns) {
                    return (&Texts(ResourceModel::#sort_columns)).is_text();
                }
            )*
            #text_relations
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sort_columns_tell_their_types_by_name() {
        let code = column_types(&quote!(), &[quote!(published_at)], &quote!()).to_string();
        assert!(code.contains("fn is_nullable"), "{code}");
        assert!(code.contains("ResourceModel :: published_at"), "{code}");
    }
}
