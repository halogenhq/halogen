use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

use crate::action::declared_id;

/// `#[derive(halogen::widgets::Widget)]`: the widget's name, its type's name in the contract's kebab
/// case unless `#[widget(name = "..")]` declares it.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    let name = declared_id(&input, "widget", "name")?;
    let (impl_generics, type_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics ::halogen::widgets::WidgetName for #ident #type_generics #where_clause {
            const NAME: &'static str = #name;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_derive_names_the_widget_by_its_type_or_its_declaration() {
        let tokens = expand(quote!(
            pub struct PostsOverview;
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("WidgetName for PostsOverview"), "{tokens}");
        assert!(tokens.contains("\"posts-overview\""), "{tokens}");
        let tokens = expand(quote!(
            #[widget(name = "overview")]
            pub struct PostsOverview;
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains("\"overview\""), "{tokens}");
    }
}
