use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Fields, Type};

/// `#[derive(halogen::Input)]`: a typed key per field, which the fields of an action's modal or of a
/// repeater's items take as their column, the decoding of their values, and their JSON Schema.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "an action's input can't have generic parameters",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            ident,
            "`halogen::Input` derives on a struct with named fields, such as `struct PublishInput { note: String }`",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(
            &data.fields,
            "`halogen::Input` derives on a struct with named fields, such as `struct PublishInput { note: String }`",
        ));
    };

    let keys = fields.named.iter().map(|field| {
        let (vis, ty) = (&field.vis, &field.ty);
        let field = field.ident.as_ref().expect("named fields have names");
        let name = field.unraw().to_string();
        let doc = format!("The `{name}` field, for the fields of an action's modal or a repeater's items.");
        quote! {
            #[doc = #doc]
            #vis const #field: ::halogen::action::InputField<Self, #ty> = ::halogen::action::InputField::new(#name);
        }
    });
    let normalizers = fields.named.iter().map(|field| {
        let ty = &field.ty;
        let name = field
            .ident
            .as_ref()
            .expect("named fields have names")
            .unraw()
            .to_string();
        quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).normalizer()))
    });
    let defaulted = has_serde_default(&input.attrs);
    let schemas = fields.named.iter().map(|field| {
        let ty = &field.ty;
        let name = field
            .ident
            .as_ref()
            .expect("named fields have names")
            .unraw()
            .to_string();
        let required = !defaulted && !has_serde_default(&field.attrs) && !is_option(ty);
        quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).json_schema(), #required))
    });
    let query_readers = fields.named.iter().map(|field| {
        let ty = &field.ty;
        let name = field
            .ident
            .as_ref()
            .expect("named fields have names")
            .unraw()
            .to_string();
        quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).from_query()))
    });
    Ok(quote! {
        #[allow(non_upper_case_globals)]
        impl #ident {
            #(#keys)*
        }

        const _: () = {
            use ::halogen::json::Value;

            // A field whose type a form field writes, such as a number or a date, is decoded as the
            // resource's writes decode it, so that a select's numeric string becomes a number. Any
            // other type, such as an enum, is left to serde.
            struct Field<T>(::core::marker::PhantomData<T>);

            trait Written {
                fn normalizer(&self) -> ::halogen::macro_support::Normalize;
                fn from_query(&self) -> fn(Value) -> Value;
                fn json_schema(&self) -> ::halogen::json::Schema;
            }

            impl<T: ::halogen::form::FormValue<Input = T> + ::halogen::json::Serialize> Written for Field<T> {
                fn normalizer(&self) -> ::halogen::macro_support::Normalize {
                    |value: Value| ::halogen::json::to_value(<T as ::halogen::form::FormValue>::decode(value)?).ok()
                }

                fn from_query(&self) -> fn(Value) -> Value {
                    <T as ::halogen::form::FormValue>::from_query
                }

                fn json_schema(&self) -> ::halogen::json::Schema {
                    <T as ::halogen::form::FormValue>::json_schema()
                }
            }

            trait Deserialized {
                fn normalizer(&self) -> ::halogen::macro_support::Normalize;
                fn from_query(&self) -> fn(Value) -> Value;
                fn json_schema(&self) -> ::halogen::json::Schema;
            }

            impl<T> Deserialized for &Field<T> {
                fn normalizer(&self) -> ::halogen::macro_support::Normalize {
                    ::core::option::Option::Some
                }

                fn from_query(&self) -> fn(Value) -> Value {
                    ::core::convert::identity
                }

                fn json_schema(&self) -> ::halogen::json::Schema {
                    ::halogen::json::Schema::from(true)
                }
            }

            impl ::halogen::action::Input for #ident {
                fn decode(values: ::halogen::json::Map<::std::string::String, Value>) -> ::laravel::Result<Self> {
                    ::halogen::macro_support::decode_input(values, &[#(#normalizers),*])
                }

                fn from_query(
                    mut values: ::halogen::json::Map<::std::string::String, Value>,
                ) -> ::halogen::json::Map<::std::string::String, Value> {
                    let readers: &[(&str, fn(Value) -> Value)] = &[#(#query_readers),*];
                    for &(name, read) in readers {
                        if let ::core::option::Option::Some(value) = values.get_mut(name) {
                            *value = read(value.take());
                        }
                    }
                    values
                }

                fn json_schema() -> ::halogen::json::Schema {
                    ::halogen::macro_support::input_json_schema(::std::vec![#(#schemas),*])
                }
            }

            // A repeater's item, which the column's list decodes one item at a time.
            impl ::halogen::form::FormValue for #ident {
                type Input = Self;

                fn decode(value: Value) -> ::core::option::Option<Self> {
                    match value {
                        Value::Object(values) => <Self as ::halogen::action::Input>::decode(values).ok(),
                        _ => ::core::option::Option::None,
                    }
                }

                fn encode(input: Self) -> Value {
                    ::halogen::json::to_value(input).unwrap_or(Value::Null)
                }

                fn json_schema() -> ::halogen::json::Schema {
                    <Self as ::halogen::action::Input>::json_schema()
                }
            }
        };
    })
}

/// Whether `attributes` hold serde's `default`, or a `skip` that leaves the field to its default,
/// so that the input may leave the field out.
fn has_serde_default(attributes: &[Attribute]) -> bool {
    let mut defaulted = false;
    for attribute in attributes.iter().filter(|attribute| attribute.path().is_ident("serde")) {
        let _ = attribute.parse_nested_meta(|meta| {
            if ["default", "skip", "skip_deserializing"]
                .iter()
                .any(|name| meta.path.is_ident(name))
            {
                defaulted = true;
            }
            if meta.input.peek(syn::Token![=]) {
                meta.value()?.parse::<syn::Expr>()?;
            } else if meta.input.peek(syn::token::Paren) {
                meta.input.parse::<proc_macro2::Group>()?;
            }
            Ok(())
        });
    }
    defaulted
}

/// Whether `ty` is an `Option`, which serde leaves `None` when the input leaves it out.
fn is_option(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == "Option"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_field_gets_a_typed_key() {
        let tokens = expand(quote!(
            pub struct PublishInput {
                pub r#type: String,
                note: Option<String>,
            }
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("pub const r#type"), "{tokens}");
        assert!(tokens.contains("InputField :: new (\"type\")"), "{tokens}");
        assert!(tokens.contains("const note"), "{tokens}");
        assert!(tokens.contains("fn from_query"), "{tokens}");
    }

    #[test]
    fn a_field_that_serde_defaults_is_not_required() {
        let tokens = expand(quote!(
            #[derive(Deserialize)]
            pub struct ReviewInput {
                note: String,
                rating: Option<i64>,
                #[serde(default = "five")]
                stars: i64,
                #[serde(skip)]
                seen: bool,
            }
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("(\"note\" , (& Field :: < String >"), "{tokens}");
        let required: Vec<&str> = tokens
            .split("json_schema () , ")
            .skip(1)
            .map(|rest| rest.split(')').next().unwrap().trim())
            .collect();
        assert_eq!(required, ["true", "false", "false", "false"]);
    }

    #[test]
    fn only_structs_with_named_fields_derive_it() {
        for item in [
            quote!(
                struct Pair(String, i64);
            ),
            quote!(
                enum Choice {
                    A,
                }
            ),
            quote!(
                struct Wrapped<T> {
                    value: T,
                }
            ),
        ] {
            assert!(expand(item).is_err());
        }
    }
}
