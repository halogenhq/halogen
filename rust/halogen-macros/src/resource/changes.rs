use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

pub(super) fn change_items(resource: &Ident) -> TokenStream {
    quote! {
        /// The record's key, as the write events carry it.
        fn key_value(record: &ResourceModel) -> ::laravel::Result<Value> {
            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
            ::halogen::macro_support::attribute_of(record, key)
        }

        /// What a write changed in the columns of the form's fields, from the record `before` to
        /// the record `after`.
        fn changes(
            before: ::core::option::Option<&ResourceModel>,
            after: ::core::option::Option<&ResourceModel>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let before = before.map(|record| ::halogen::ErasedRecord::new(::core::stringify!(#resource), record));
            let after = after.map(|record| ::halogen::ErasedRecord::new(::core::stringify!(#resource), record));
            ::halogen::macro_support::changes(model_facts(), write_facts(), before.as_ref(), after.as_ref())
        }
    }
}
