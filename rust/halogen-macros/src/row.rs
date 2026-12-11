use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields};

const SHAPE: &str = "`halogen::Row` derives on a struct with named fields, one of them `#[row(key)]`, such as \
                     `struct CrawlError { #[row(key)] url: String, clicks: i64 }`";

/// `#[derive(halogen::Row)]`: a typed key per field, which a table of the rows takes as its columns,
/// and the field marked `#[row(key)]`, which tells the rows apart.
pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item)?;
    let ident = &input.ident;
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &input.generics,
            "a table's row can't have generic parameters",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(syn::Error::new_spanned(ident, SHAPE));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(syn::Error::new_spanned(&data.fields, SHAPE));
    };

    let mut keys = Vec::new();
    for field in &fields.named {
        for attr in field.attrs.iter().filter(|attr| attr.path().is_ident("row")) {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("key") {
                    keys.push(field);
                    Ok(())
                } else {
                    Err(meta.error("expected `#[row(key)]`"))
                }
            })?;
        }
    }
    let key = match keys.as_slice() {
        [key] => key.ident.as_ref().expect("named fields have names").unraw().to_string(),
        [] => return Err(syn::Error::new_spanned(ident, SHAPE)),
        [_, second, ..] => {
            return Err(syn::Error::new_spanned(second, "a row has one `#[row(key)]` field"));
        }
    };

    let columns = fields.named.iter().map(|field| {
        let (vis, ty) = (&field.vis, &field.ty);
        let field = field.ident.as_ref().expect("named fields have names");
        let name = field.unraw().to_string();
        let doc = format!("The `{name}` field, for the columns of a table of the rows.");
        quote! {
            #[doc = #doc]
            #vis const #field: ::halogen::table::RowField<Self, #ty> = ::halogen::table::RowField::new(#name);
        }
    });
    let declared = ident.unraw().to_string();
    Ok(quote! {
        #[allow(non_upper_case_globals)]
        impl #ident {
            #(#columns)*
        }

        impl ::halogen::table::Row for #ident {
            const NAME: &'static str = #declared;
            const KEY: &'static str = #key;
        }
    })
}
