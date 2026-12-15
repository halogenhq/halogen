use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use serde_derive_internals::ast as serde;
use serde_derive_internals::attr::TagType;
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields, Ident};

use crate::options::label;
use crate::serde_names::snake_case;

const TAGGING: &str = "`halogen::Blocks` needs `#[serde(tag = \"type\", content = \"data\")]`, as a builder reads and writes `{ \"type\": .., \"data\": .. }` blocks";

/// `#[derive(halogen::Blocks)]`: a typed `Block` per variant, which a builder's `block` takes, and the
/// decoding of a block through the `FormValue` of the struct its variant holds.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    let vis = &input.vis;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "an enum of blocks can't have generic parameters",
        ));
    }
    if !matches!(input.data, Data::Enum(_)) {
        return Err(syn::Error::new_spanned(
            ident,
            "`halogen::Blocks` derives on an enum whose variants each hold a block, such as `enum ContentBlock { Heading(HeadingBlock) }`",
        ));
    }
    let container = crate::serde_names::container(&input)?;
    match container.attrs.tag() {
        TagType::Adjacent { tag, content } if tag == "type" && content == "data" => {}
        _ => return Err(syn::Error::new_spanned(ident, TAGGING)),
    }
    let serde::Data::Enum(serde_variants) = &container.data else {
        unreachable!("the blocks are an enum");
    };

    let mut keys = Vec::new();
    let mut decodes = Vec::new();
    let mut encodes = Vec::new();
    for serde_variant in serde_variants {
        let variant = serde_variant.original;
        let Fields::Unnamed(fields) = &variant.fields else {
            return Err(variant_error(variant));
        };
        let [field] = fields.unnamed.iter().collect::<Vec<_>>()[..] else {
            return Err(variant_error(variant));
        };
        let (variant_ident, ty) = (&variant.ident, &field.ty);
        if serde_variant.attrs.skip_deserializing() {
            encodes.push(quote! {
                Self::#variant_ident(data) => {
                    let _ = data;
                    return Value::Null;
                }
            });
            continue;
        }
        let name = &serde_variant.attrs.name().deserialize_name().value;
        let label = label(variant)?;
        let key = key_ident(variant_ident);
        let doc = format!("The `{name}` block, which a builder's `block` takes.");
        keys.push(quote! {
            #[doc = #doc]
            #vis const #key: ::halogen::form::Block<Self, #ty> = ::halogen::form::Block::new(#name, #label);
        });
        decodes.push(quote! {
            #name => <#ty as ::halogen::form::FormValue>::decode(data).map(Self::#variant_ident),
        });
        encodes.push(quote! {
            Self::#variant_ident(data) => (#name, <#ty as ::halogen::form::FormValue>::encode(data)),
        });
    }
    let encode = if encodes.is_empty() {
        quote!(match input {})
    } else {
        quote! {
            let (name, data) = match input {
                #(#encodes)*
            };
            let mut block = Map::new();
            block.insert("type".into(), Value::from(name));
            block.insert("data".into(), data);
            Value::Object(block)
        }
    };
    Ok(quote! {
        #[allow(non_upper_case_globals)]
        impl #ident {
            #(#keys)*
        }

        const _: () = {
            use ::halogen::json::{Map, Value};

            impl ::halogen::form::Blocks for #ident {}

            // A block decodes through its struct's `FormValue`, as a repeater's item does, so that its
            // values are decoded as the resource's writes decode them.
            impl ::halogen::form::FormValue for #ident {
                type Input = Self;

                fn decode(value: Value) -> ::core::option::Option<Self> {
                    let Value::Object(mut block) = value else {
                        return ::core::option::Option::None;
                    };
                    let data = block.remove("data")?;
                    match block.get("type")?.as_str()? {
                        #(#decodes)*
                        _ => ::core::option::Option::None,
                    }
                }

                fn encode(input: Self) -> Value {
                    #encode
                }
            }
        };
    })
}

fn variant_error(variant: &syn::Variant) -> syn::Error {
    syn::Error::new_spanned(
        variant,
        "each variant of an enum of blocks holds the struct its block's form fills, as `Heading(HeadingBlock)`",
    )
}

/// The variant's name in snake case, as `two_columns` for `TwoColumns`, raw when it is a keyword.
fn key_ident(variant: &Ident) -> Ident {
    let name = snake_case(&variant.unraw().to_string());
    syn::parse_str::<Ident>(&name).unwrap_or_else(|_| format_ident!("r#{name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_variant_gets_a_typed_block_named_as_serde_tags_it() {
        let tokens = expand(quote!(
            #[derive(Serialize, Deserialize)]
            #[serde(tag = "type", content = "data", rename_all = "kebab-case")]
            pub enum ContentBlock {
                TwoColumns(Columns),
                #[serde(rename = "pause")]
                #[label("Pause")]
                Break(Spacer),
            }
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("pub const two_columns"), "{tokens}");
        assert!(
            tokens.contains("Block :: new (\"two-columns\" , \"Two columns\")"),
            "{tokens}"
        );
        assert!(tokens.contains("pub const r#break"), "{tokens}");
        assert!(tokens.contains("Block :: new (\"pause\" , \"Pause\")"), "{tokens}");
    }

    #[test]
    fn serde_rules_name_variants_as_serde_does() {
        let tokens = expand(quote!(
            #[derive(Serialize, Deserialize)]
            #[serde(tag = "type", content = "data", rename_all = "SCREAMING-KEBAB-CASE")]
            pub enum ContentBlock {
                TwoColumns(Columns),
                #[serde(skip)]
                Draft(Draft),
            }
        ))
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("Block :: new (\"TWO-COLUMNS\" , \"Two columns\")"),
            "{tokens}"
        );
        assert!(!tokens.contains("const draft"), "{tokens}");
        assert!(tokens.contains("Self :: Draft (data)"), "{tokens}");
    }

    #[test]
    fn only_adjacently_tagged_enums_of_one_struct_per_variant_derive_it() {
        for item in [
            quote!(
                #[serde(tag = "type", content = "data")]
                struct Heading {
                    content: String,
                }
            ),
            quote!(
                enum ContentBlock {
                    Heading(Heading),
                }
            ),
            quote!(
                #[serde(tag = "kind", content = "data")]
                enum ContentBlock {
                    Heading(Heading),
                }
            ),
            quote!(
                #[serde(tag = "type", content = "data")]
                enum ContentBlock {
                    Divider,
                }
            ),
            quote!(
                #[serde(tag = "type", content = "data")]
                enum ContentBlock {
                    Heading { content: String },
                }
            ),
        ] {
            assert!(expand(item).is_err());
        }
    }
}
