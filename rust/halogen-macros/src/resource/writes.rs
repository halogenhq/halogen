use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::LitStr;
use syn::ext::IdentExt;

// `related` are the `#[belongs_to]` relations whose records the form's layouts create first, whose keys the builder's
// setters take. `fill` fills the builder from the input of a resource without pages.
pub(super) fn write(
    kind: TokenStream,
    builder: TokenStream,
    columns: &[syn::Ident],
    related: &[syn::Ident],
    fill: &TokenStream,
) -> TokenStream {
    let mutable = (!columns.is_empty() || !related.is_empty()).then(|| quote!(mut));
    let names = related
        .iter()
        .map(|relation| LitStr::new(&relation.unraw().to_string(), relation.span()));
    quote! {
        let #mutable form = form;
        let #mutable #kind = #builder;
        #fill
        #(
            if let ::core::option::Option::Some(value) = take(&mut form, ResourceModel::#columns) {
                #kind = through(&ResourceModel::#columns, #kind).#columns(value);
            }
        )*
        #(
            if let ::core::option::Option::Some(record) = take_related(&mut form, #names, ResourceModel::#related)? {
                #kind = #kind.#related(record);
            }
        )*
        form.finish()?;
    }
}

pub(super) fn write_helpers(columns: &[impl ToTokens]) -> TokenStream {
    quote! {
        /// The JSON of `value`, as the create page's URL sends it for the form's field `name`, when
        /// it is a value of the field's column.
        fn fill_value(name: &str, value: Value) -> ::core::option::Option<Value> {
            #(
                if name == ::laravel::model::Column::name(&ResourceModel::#columns) {
                    return ::halogen::macro_support::query_value(ResourceModel::#columns, value);
                }
            )*
            let _ = (name, value);
            ::core::option::Option::None
        }

        /// Decodes a field's input into the column's type, which the column tells, so that the
        /// macro never writes a type.
        fn take<T: ::halogen::form::FormValue>(
            form: &mut ::halogen::macro_support::FormInput,
            column: ::laravel::model::Column<ResourceModel, T>,
        ) -> ::core::option::Option<T::Input> {
            form.take::<T>(column.name())
        }

        fn leave_out_held<T: ::halogen::form::FormValue>(
            form: &mut ::halogen::macro_support::FormInput,
            column: ::laravel::model::Column<ResourceModel, T>,
            held: &Value,
        ) {
            form.leave_out_held::<T>(column.name(), held);
        }

        /// Hands `builder` back typed through `column`, whose setter is called on it next. A
        /// column that doesn't resolve, such as `Post::titel`, leaves the type unknown, so that
        /// the setter named after it is no error of its own beside the column's.
        fn through<C: Through<B>, B>(column: &C, builder: B) -> C::Builder {
            let _ = column;
            C::through(builder)
        }

        trait Through<B> {
            type Builder;

            fn through(builder: B) -> Self::Builder;
        }

        impl<N, T, B> Through<B> for ::laravel::model::Column<N, T> {
            type Builder = B;

            fn through(builder: B) -> B {
                builder
            }
        }
    }
}
