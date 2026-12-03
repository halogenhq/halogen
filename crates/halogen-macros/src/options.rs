use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, LitStr, Variant};

/// `#[derive(HasLabel)]`: each variant's label is its `#[label("..")]`, or its name in sentence case.
pub fn expand_label(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let variants = unit_variants(&input, "HasLabel")?;
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    let arms = variants
        .iter()
        .map(|variant| {
            let ident = &variant.ident;
            let label = label(variant)?;
            Ok(quote!(Self::#ident => #label,))
        })
        .collect::<syn::Result<Vec<_>>>()?;
    Ok(quote! {
        impl #impl_generics ::halogen::HasLabel for #name #type_generics #where_clause {
            fn label(&self) -> ::std::string::String {
                ::std::string::String::from(match self {
                    #(#arms)*
                })
            }
        }
    })
}

/// `#[derive(HasOptions)]`: every variant, in their order.
pub fn expand_options(item: TokenStream) -> syn::Result<TokenStream> {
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

/// The variants of a unit-only enum, which the derive named `derive` takes.
fn unit_variants<'a>(input: &'a DeriveInput, derive: &str) -> syn::Result<Vec<&'a Variant>> {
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
}
