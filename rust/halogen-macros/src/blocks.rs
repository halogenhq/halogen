use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::{Attribute, Data, DeriveInput, Fields, Ident, LitStr};

use crate::options::label;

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
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            ident,
            "`halogen::Blocks` derives on an enum whose variants each hold a block, such as `enum ContentBlock { Heading(HeadingBlock) }`",
        ));
    };
    let serde = Serde::of(&input.attrs)?;
    if serde.tag.as_deref() != Some("type") || serde.content.as_deref() != Some("data") {
        return Err(syn::Error::new_spanned(ident, TAGGING));
    }

    let mut keys = Vec::new();
    let mut decodes = Vec::new();
    let mut encodes = Vec::new();
    for variant in &data.variants {
        let Fields::Unnamed(fields) = &variant.fields else {
            return Err(variant_error(variant));
        };
        let [field] = fields.unnamed.iter().collect::<Vec<_>>()[..] else {
            return Err(variant_error(variant));
        };
        let (variant_ident, ty) = (&variant.ident, &field.ty);
        let name = match Serde::of(&variant.attrs)?.rename {
            Some(rename) => rename,
            None => serde.rename_all.apply(&variant_ident.unraw().to_string()),
        };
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
    let name = RenameAll::SnakeCase.apply(&variant.unraw().to_string());
    syn::parse_str::<Ident>(&name).unwrap_or_else(|_| format_ident!("r#{name}"))
}

/// What serde's attributes on the enum, or on a variant, say about its tags.
#[derive(Default)]
struct Serde {
    tag: Option<String>,
    content: Option<String>,
    rename: Option<String>,
    rename_all: RenameAll,
}

impl Serde {
    fn of(attrs: &[Attribute]) -> syn::Result<Self> {
        let mut serde = Self::default();
        for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
            attr.parse_nested_meta(|meta| {
                let string = |meta: &syn::meta::ParseNestedMeta| -> syn::Result<String> {
                    let value: LitStr = meta.value()?.parse().map_err(|_| {
                        meta.error("`halogen::Blocks` reads a variant's tag from a plain `rename` or `rename_all`")
                    })?;
                    Ok(value.value())
                };
                if meta.path.is_ident("tag") {
                    serde.tag = Some(string(&meta)?);
                } else if meta.path.is_ident("content") {
                    serde.content = Some(string(&meta)?);
                } else if meta.path.is_ident("rename") {
                    serde.rename = Some(string(&meta)?);
                } else if meta.path.is_ident("rename_all") {
                    let rule = string(&meta)?;
                    serde.rename_all = RenameAll::parse(&rule)
                        .ok_or_else(|| meta.error(format!("unknown rename rule `rename_all = \"{rule}\"`")))?;
                } else if meta.input.peek(syn::Token![=]) {
                    meta.value()?.parse::<syn::Expr>()?;
                } else if meta.input.peek(syn::token::Paren) {
                    meta.input.parse::<proc_macro2::Group>()?;
                }
                Ok(())
            })?;
        }
        Ok(serde)
    }
}

/// serde's `rename_all` rules for variants, which name a variant's tag.
#[derive(Clone, Copy, Default)]
pub(crate) enum RenameAll {
    #[default]
    None,
    LowerCase,
    UpperCase,
    CamelCase,
    SnakeCase,
    ScreamingSnakeCase,
    KebabCase,
    ScreamingKebabCase,
}

impl RenameAll {
    fn parse(rule: &str) -> Option<Self> {
        Some(match rule {
            "lowercase" => Self::LowerCase,
            "UPPERCASE" => Self::UpperCase,
            "PascalCase" => Self::None,
            "camelCase" => Self::CamelCase,
            "snake_case" => Self::SnakeCase,
            "SCREAMING_SNAKE_CASE" => Self::ScreamingSnakeCase,
            "kebab-case" => Self::KebabCase,
            "SCREAMING-KEBAB-CASE" => Self::ScreamingKebabCase,
            _ => return None,
        })
    }

    pub(crate) fn apply(self, variant: &str) -> String {
        match self {
            Self::None => variant.to_owned(),
            Self::LowerCase => variant.to_ascii_lowercase(),
            Self::UpperCase => variant.to_ascii_uppercase(),
            Self::CamelCase => variant[..1].to_ascii_lowercase() + &variant[1..],
            Self::SnakeCase => {
                let mut snake = String::new();
                for (index, character) in variant.char_indices() {
                    if index > 0 && character.is_uppercase() {
                        snake.push('_');
                    }
                    snake.push(character.to_ascii_lowercase());
                }
                snake
            }
            Self::ScreamingSnakeCase => Self::SnakeCase.apply(variant).to_ascii_uppercase(),
            Self::KebabCase => Self::SnakeCase.apply(variant).replace('_', "-"),
            Self::ScreamingKebabCase => Self::ScreamingSnakeCase.apply(variant).replace('_', "-"),
        }
    }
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
        let names = |rule: &str| RenameAll::parse(rule).unwrap().apply("TwoColumns");
        assert_eq!(names("PascalCase"), "TwoColumns");
        assert_eq!(names("lowercase"), "twocolumns");
        assert_eq!(names("camelCase"), "twoColumns");
        assert_eq!(names("snake_case"), "two_columns");
        assert_eq!(names("SCREAMING-KEBAB-CASE"), "TWO-COLUMNS");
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
