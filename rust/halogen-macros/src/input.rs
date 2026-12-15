use proc_macro2::TokenStream;
use quote::quote;
use serde_derive_internals::ast::Data;
use syn::{DeriveInput, Fields, Type};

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
    let syn::Data::Struct(data) = &input.data else {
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

    let container = crate::serde_names::container(&input)?;
    let Data::Struct(_, serde_fields) = &container.data else {
        unreachable!("the input is a struct with named fields");
    };
    let container_default = !container.attrs.default().is_none();
    let (mut keys, mut normalizers, mut schemas, mut query_readers, mut flattened) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for field in serde_fields {
        let ty = field.ty;
        if field.attrs.flatten() {
            flattened.push(ty);
            continue;
        }
        if field.attrs.skip_deserializing() {
            continue;
        }
        let vis = &field.original.vis;
        let ident = field.original.ident.as_ref().expect("named fields have names");
        let name = &field.attrs.name().deserialize_name().value;
        let doc = format!("The `{name}` field, for the fields of an action's modal or a repeater's items.");
        keys.push(quote! {
            #[doc = #doc]
            #vis const #ident: ::halogen::action::InputField<Self, #ty> = ::halogen::action::InputField::new(#name);
        });
        normalizers.push(quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).normalizer())));
        let required = !container_default && field.attrs.default().is_none() && !is_option(ty);
        schemas.push(quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).json_schema(), #required)));
        query_readers.push(quote!((#name, (&Field::<#ty>(::core::marker::PhantomData)).from_query())));
    }
    // A flattened input's keys are this input's too, and its values normalize as it decodes them.
    let flattened_items = flattened.iter().map(|inner| {
        quote! {
            impl ::halogen::macro_support::InputOf<#ident> for #inner {
                const IS_EXTRA_INPUT: bool = false;
            }
        }
    });
    let flattened_decodes = flattened.iter().map(|inner| {
        quote! {
            let inner = <#inner as ::halogen::action::Input>::decode(::core::clone::Clone::clone(&values))?;
            if let Value::Object(normalized) = ::halogen::json::to_value(inner)
                .map_err(|_| ::laravel::abort_with(400, "The action's input is invalid."))?
            {
                values.extend(normalized);
            }
        }
    });
    let flattened_queries = flattened
        .iter()
        .map(|inner| quote!(let mut values = <#inner as ::halogen::action::Input>::from_query(values);));
    let flattened_schemas = flattened.iter().map(|inner| {
        quote! {
            let inner = <#inner as ::halogen::action::Input>::json_schema();
            if let (::core::option::Option::Some(outer), ::core::option::Option::Some(inner)) =
                (schema.as_object_mut(), inner.as_object())
            {
                for key in ["properties", "required"] {
                    let ::core::option::Option::Some(added) = inner.get(key) else {
                        continue;
                    };
                    if !outer.contains_key(key) {
                        outer.insert(::std::string::String::from(key), ::core::clone::Clone::clone(added));
                        continue;
                    }
                    match (outer.get_mut(key), added) {
                        (::core::option::Option::Some(Value::Object(outer)), Value::Object(added)) => {
                            outer.extend(::core::clone::Clone::clone(added));
                        }
                        (::core::option::Option::Some(Value::Array(outer)), Value::Array(added)) => {
                            outer.extend(added.iter().cloned());
                        }
                        _ => {}
                    }
                }
            }
        }
    });
    let mutable_values = (!flattened.is_empty()).then(|| quote!(mut));
    Ok(quote! {
        #[allow(non_upper_case_globals)]
        impl #ident {
            #(#keys)*
        }

        #(#flattened_items)*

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
                fn decode(#mutable_values values: ::halogen::json::Map<::std::string::String, Value>) -> ::laravel::Result<Self> {
                    #(#flattened_decodes)*
                    ::halogen::macro_support::decode_input(values, &[#(#normalizers),*])
                }

                fn from_query(
                    mut values: ::halogen::json::Map<::std::string::String, Value>,
                ) -> ::halogen::json::Map<::std::string::String, Value> {
                    #(#flattened_queries)*
                    let readers: &[(&str, fn(Value) -> Value)] = &[#(#query_readers),*];
                    for &(name, read) in readers {
                        if let ::core::option::Option::Some(value) = values.get_mut(name) {
                            *value = read(value.take());
                        }
                    }
                    values
                }

                fn json_schema() -> ::halogen::json::Schema {
                    #[allow(unused_mut)]
                    let mut schema = ::halogen::macro_support::input_json_schema(::std::vec![#(#schemas),*]);
                    #(#flattened_schemas)*
                    schema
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
        assert_eq!(required, ["true", "false", "false"]);
        assert!(!tokens.contains("const seen"), "{tokens}");
    }

    #[test]
    fn each_key_is_named_as_serde_names_it() {
        let tokens = expand(quote!(
            #[derive(Deserialize)]
            #[serde(rename_all = "camelCase")]
            pub struct Publish {
                pub published_at: Option<String>,
                #[serde(rename = "note_text")]
                pub note: String,
                #[serde(flatten)]
                pub author: Byline,
            }
        ))
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("pub const published_at : :: halogen :: action :: InputField < Self , Option < String > > = :: halogen :: action :: InputField :: new (\"publishedAt\")"),
            "{tokens}"
        );
        assert!(tokens.contains("InputField :: new (\"note_text\")"), "{tokens}");
        assert!(!tokens.contains("const author"), "{tokens}");
        assert!(
            tokens.contains("impl :: halogen :: macro_support :: InputOf < Publish > for Byline"),
            "{tokens}"
        );
        assert!(
            tokens.contains("< Byline as :: halogen :: action :: Input > :: decode"),
            "{tokens}"
        );
        assert!(
            tokens.contains("< Byline as :: halogen :: action :: Input > :: json_schema ()"),
            "{tokens}"
        );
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
