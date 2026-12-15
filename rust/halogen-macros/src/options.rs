use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Expr, ExprLit, Fields, Ident, Lit, LitStr, Variant};

/// `#[derive(HasLabel)]`: each variant's label is its `#[label("..")]`, or its name in sentence case,
/// and each value turns into that `halogen::i18n::Label`, which a setter of shown words takes.
pub(crate) fn expand_label(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, "HasLabel")?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let mut texts = Vec::new();
    let mut labels = Vec::new();
    for variant in &variants {
        let ident = &variant.ident;
        let (text, label) = label_of(variant)?;
        texts.push(quote!(Self::#ident => #text,));
        labels.push(quote!(#name::#ident => #label,));
    }
    Ok(quote! {
        impl #impl_generics ::halogen::HasLabel for #name #type_generics #where_clause {
            fn label(&self) -> ::std::string::String {
                match self {
                    #(#texts)*
                }
            }
        }

        impl #impl_generics ::core::convert::From<#name #type_generics> for ::halogen::i18n::Label #where_clause {
            fn from(value: #name #type_generics) -> Self {
                match value {
                    #(#labels)*
                }
            }
        }
    })
}

/// The variant's label as words in the request's locale, and as a `halogen::i18n::Label`: its
/// `#[label("..")]` or its name in sentence case, or its `#[label(Portal::Draft)]`, a catalog's key,
/// whose message the words are.
fn label_of(variant: &Variant) -> syn::Result<(TokenStream, TokenStream)> {
    let label = variant
        .attrs
        .iter()
        .find(|attribute| attribute.path().is_ident("label"));
    let words = match label.map(|attribute| attribute.parse_args::<Expr>()).transpose()? {
        Some(Expr::Lit(ExprLit {
            lit: Lit::Str(words), ..
        })) => words,
        Some(key) => {
            return Ok((
                quote!(::halogen::i18n::Catalog::message(#key)),
                quote!(::halogen::i18n::Label::from(#key)),
            ));
        }
        None => LitStr::new(&sentence(&variant.ident), variant.ident.span()),
    };
    Ok((
        quote!(::std::string::String::from(#words)),
        quote!(::halogen::i18n::Label::from(#words)),
    ))
}

/// `#[derive(HasOptions)]`: every variant, in their order.
pub(crate) fn expand_options(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, "HasOptions")?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let idents = variants.iter().map(|variant| &variant.ident);
    Ok(quote! {
        impl #impl_generics ::halogen::HasOptions for #name #type_generics #where_clause {
            const VALUES: &'static [Self] = &[#(Self::#idents),*];
        }
    })
}

/// `#[derive(HasColor)]`: each variant's `#[color(..)]`, a `halogen::Color` variant.
pub(crate) fn expand_color(item: TokenStream) -> syn::Result<TokenStream> {
    expand_each(item, &COLOR)
}

/// `#[derive(HasIcon)]`: each variant's `#[icon(..)]`, a `halogen::Icon` variant.
pub(crate) fn expand_icon(item: TokenStream) -> syn::Result<TokenStream> {
    expand_each(item, &ICON)
}

/// A derive that gives each variant of a unit-only enum a variant of one of Halogen's enums.
struct Each {
    /// The derive, and the trait it implements: `HasColor`.
    derive: &'static str,
    /// The trait's method, and the attribute that names each variant's value: `color`.
    method: &'static str,
    /// Halogen's enum of the values: `Color`.
    value: &'static str,
    /// A value, for the error of a variant without one.
    example: &'static str,
}

const COLOR: Each = Each {
    derive: "HasColor",
    method: "color",
    value: "Color",
    example: "Success",
};

const ICON: Each = Each {
    derive: "HasIcon",
    method: "icon",
    value: "Icon",
    example: "CircleCheck",
};

/// Implements `each.derive`, whose method gives each variant the value that its attribute names, such
/// as `#[color(Success)]` for `::halogen::Color::Success`. Every variant has one.
fn expand_each(item: TokenStream, each: &Each) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, each.derive)?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let derive = format_ident!("{}", each.derive);
    let method = format_ident!("{}", each.method);
    let value = format_ident!("{}", each.value);
    let arms = variants
        .iter()
        .map(|variant| {
            let ident = &variant.ident;
            let attribute = variant
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident(each.method))
                .ok_or_else(|| {
                    syn::Error::new_spanned(
                        ident,
                        format!(
                            "`{}` needs a `#[{method}(..)]` on each variant, such as `#[{method}({})]`",
                            each.derive, each.example
                        ),
                    )
                })?;
            let named: Ident = attribute.parse_args()?;
            Ok(quote!(Self::#ident => ::halogen::#value::#named,))
        })
        .collect::<syn::Result<Vec<_>>>()?;
    Ok(quote! {
        impl #impl_generics ::halogen::#derive for #name #type_generics #where_clause {
            fn #method(&self) -> ::halogen::#value {
                match self {
                    #(#arms)*
                }
            }
        }
    })
}

/// `#[derive(HasDescription)]`: each variant's `#[description("..")]`, or none.
pub(crate) fn expand_description(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, "HasDescription")?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let arms = variants
        .iter()
        .map(|variant| {
            let ident = &variant.ident;
            let description = variant
                .attrs
                .iter()
                .find(|attribute| attribute.path().is_ident("description"))
                .map(|attribute| attribute.parse_args::<LitStr>())
                .transpose()?;
            Ok(match description {
                Some(text) => quote!(Self::#ident => ::core::option::Option::Some(::std::string::String::from(#text)),),
                None => quote!(Self::#ident => ::core::option::Option::None,),
            })
        })
        .collect::<syn::Result<Vec<_>>>()?;
    Ok(quote! {
        impl #impl_generics ::halogen::HasDescription for #name #type_generics #where_clause {
            fn description(&self) -> ::core::option::Option<::std::string::String> {
                match self {
                    #(#arms)*
                }
            }
        }
    })
}

/// The variants of a unit-only enum, which the derive named `derive` takes.
pub(crate) fn unit_variants<'a>(input: &'a DeriveInput, derive: &str) -> syn::Result<Vec<&'a Variant>> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            format!(
                "`{derive}` derives on an enum whose variants hold no data, such as `enum Status {{ Draft, Published }}`"
            ),
        ));
    };
    data.variants
        .iter()
        .map(|variant| match variant.fields {
            Fields::Unit => Ok(variant),
            _ => Err(syn::Error::new_spanned(
                variant,
                format!("`{derive}` takes variants that hold no data, as each is one option"),
            )),
        })
        .collect()
}

/// The variant's `#[label("..")]`, or its name in sentence case, as `In review` for `InReview`.
pub(crate) fn label(variant: &Variant) -> syn::Result<LitStr> {
    for attribute in &variant.attrs {
        if attribute.path().is_ident("label") {
            return attribute.parse_args();
        }
    }
    Ok(LitStr::new(&sentence(&variant.ident), variant.ident.span()))
}

fn sentence(ident: &Ident) -> String {
    let mut words = String::new();
    for (index, character) in ident.to_string().trim_start_matches("r#").chars().enumerate() {
        if index == 0 {
            words.extend(character.to_uppercase());
        } else if character.is_uppercase() {
            words.push(' ');
            words.extend(character.to_lowercase());
        } else {
            words.push(character);
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use proc_macro2::Span;

    use super::*;

    #[test]
    fn a_variant_is_labelled_by_its_name_in_sentence_case() {
        let label = |name: &str| sentence(&Ident::new(name, Span::call_site()));
        assert_eq!(label("Draft"), "Draft");
        assert_eq!(label("InReview"), "In review");
        assert_eq!(label("NotYetPublished"), "Not yet published");
    }

    #[test]
    fn a_variant_takes_its_label_from_words_or_a_catalogs_key() {
        let labels = expand_label(quote!(
            enum Stage {
                Pitch,
                #[label("In review")]
                InReview,
                #[label(Portal::Published)]
                Published,
            }
        ))
        .unwrap()
        .to_string();
        assert!(
            labels.contains("Self :: Pitch => :: std :: string :: String :: from (\"Pitch\")"),
            "{labels}"
        );
        assert!(
            labels.contains("Self :: InReview => :: std :: string :: String :: from (\"In review\")"),
            "{labels}"
        );
        assert!(
            labels.contains("Self :: Published => :: halogen :: i18n :: Catalog :: message (Portal :: Published)"),
            "{labels}"
        );
        assert!(
            labels.contains("impl :: core :: convert :: From < Stage > for :: halogen :: i18n :: Label"),
            "{labels}"
        );
        assert!(
            labels.contains("Stage :: InReview => :: halogen :: i18n :: Label :: from (\"In review\")"),
            "{labels}"
        );
        assert!(
            labels.contains("Stage :: Published => :: halogen :: i18n :: Label :: from (Portal :: Published)"),
            "{labels}"
        );
    }

    #[test]
    fn each_variant_names_its_color_and_may_have_a_description() {
        let colors = expand_color(quote!(
            enum Stage {
                #[color(Gray)]
                Draft,
                #[color(Success)]
                Ready,
            }
        ))
        .unwrap()
        .to_string();
        assert!(
            colors.contains("Self :: Ready => :: halogen :: Color :: Success"),
            "{colors}"
        );

        let missing = expand_icon(quote!(
            enum Stage {
                #[icon(Pencil)]
                Draft,
                Ready,
            }
        ))
        .unwrap_err();
        assert_eq!(
            missing.to_string(),
            "`HasIcon` needs a `#[icon(..)]` on each variant, such as `#[icon(CircleCheck)]`"
        );

        let descriptions = expand_description(quote!(
            enum Visibility {
                #[description("Anyone on the website.")]
                Public,
                Private,
            }
        ))
        .unwrap()
        .to_string();
        assert!(descriptions.contains("\"Anyone on the website.\""), "{descriptions}");
        assert!(
            descriptions.contains("Self :: Private => :: core :: option :: Option :: None"),
            "{descriptions}"
        );
    }
}
