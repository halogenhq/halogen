use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

pub(super) fn change_items(declaration: &Declaration) -> TokenStream {
    let (resource, hooks) = (declaration.resource, declaration.hooks());
    quote! {
        /// The record's key, as the write events carry it.
        fn key_value(record: &ResourceModel) -> ::laravel::Result<Value> {
            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
            ::halogen::macro_support::attribute_of(record, key)
        }

        /// The resource's form, whose passwords a write's event leaves out.
        fn form_spec() -> ::halogen::macro_support::FormSpec {
            ::halogen::macro_support::FormSpec::from(<#resource as #hooks>::form(::halogen::form::Form::new()))
        }
    }
}
