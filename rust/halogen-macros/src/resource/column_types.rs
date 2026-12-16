use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn column_types() -> TokenStream {
    quote! {
        // `Rule::unique` decodes the input as the column's type, which only some types allow.
        // A column of any other type gets no rule, and `new` rejects a unique field on it.
        struct Lookup<T>(::laravel::model::Column<ResourceModel, T>);

        trait Decoded {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
        }

        impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>> Decoded
            for Lookup<T>
        {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                ::core::option::Option::Some(
                    <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::unique(self.0),
                )
            }
        }

        trait Undecoded {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
        }

        impl<T> Undecoded for &Lookup<T> {
            fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                ::core::option::Option::None
            }
        }
    }
}
