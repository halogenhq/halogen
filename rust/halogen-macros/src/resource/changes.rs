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

        /// The passwords of the resource's form, which a write's event leaves out. Its constructor reads them at
        /// boot, since a large form's builder needs more stack than a write leaves.
        fn passwords() -> &'static ::halogen::macro_support::Passwords {
            ::halogen::macro_support::facts_of::<#resource, ResourceModel, _>(|| {
                let form = <#resource as #hooks>::form(::halogen::form::Form::new());
                ::halogen::macro_support::Passwords::of_form(&::halogen::macro_support::FormSpec::from(form))
            })
        }
    }
}
