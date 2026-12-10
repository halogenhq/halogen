//! The writes of a form's columns through a model's builder.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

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

/// The decoding of a field's input into its column's type, for the typed writes.
pub(super) fn write_helpers(columns: &[impl ToTokens]) -> TokenStream {
    quote! {
        /// Decodes a field's input into the column's type, which the column tells, so that the
        /// macro never writes a type.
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

        fn take<T: ::halogen::form::FormValue>(
            form: &mut ::halogen::macro_support::FormInput,
            column: ::laravel::model::Column<ResourceModel, T>,
        ) -> ::core::option::Option<T::Input> {
            form.take::<T>(column.name())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_sets_each_column_that_the_form_holds() {
        let columns = [quote::format_ident!("title")];
        let code = write(quote!(create), quote!(Post::create()), &columns).to_string();
        assert!(code.contains("take (& mut form , ResourceModel :: title)"), "{code}");
        assert!(
            code.contains("create = through (& ResourceModel :: title , create) . title (value)"),
            "{code}"
        );
        assert!(
            !write(quote!(create), quote!(Post::create()), &[])
                .to_string()
                .contains("mut create")
        );
    }

    #[test]
    fn a_fill_value_decodes_through_each_column() {
        let code = write_helpers(&[quote!(title)]).to_string();
        assert!(code.contains("fn fill_value"), "{code}");
        assert!(code.contains("ResourceModel :: title"), "{code}");
    }
}
