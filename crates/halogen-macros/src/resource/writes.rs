//! The writes of a form's columns through a model's builder.

use proc_macro2::TokenStream;
use quote::quote;

/// The typed write of a create or an update: one setter call per form column on the builder,
/// which is then named `kind`.
pub(super) fn write(kind: TokenStream, builder: TokenStream, columns: &[syn::Ident]) -> TokenStream {
    let mutable = (!columns.is_empty()).then(|| quote!(mut));
    quote! {
        let #mutable form = form;
        let #mutable #kind = #builder;
        #(
            if let ::core::option::Option::Some(value) = take(&mut form, ResourceModel::#columns) {
                #kind = through(&ResourceModel::#columns, #kind).#columns(value);
            }
        )*
        form.finish()?;
    }
}
