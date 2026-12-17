use darling::FromField;
use darling::util::Flag;
use proc_macro2::TokenStream;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

#[derive(FromField)]
#[darling(attributes(row))]
struct RowFieldArgs {
    key: Flag,
}

const SHAPE: &str = "`halogen::Row` derives on a struct with named fields, one of them `#[row(key)]`, such as \
                     `struct CrawlError { #[row(key)] url: String, clicks: i64 }`";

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
        if RowFieldArgs::from_field(field)?.key.is_present() {
            keys.push(field);
        }
        if holds_secret(&field.ty) {
            return Err(syn::Error::new_spanned(
                &field.ty,
                "a row is what the lists, the API and MCP read, so it holds no `Secret`: keep the secret in the \
                 store, out of its rows",
            ));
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

// A `Secret`, or an `Option` of one, by the type's last segment: the derive sees no more than the tokens.
fn holds_secret(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(segment) = path.path.segments.last() else {
        return false;
    };
    match &segment.arguments {
        PathArguments::None => segment.ident == "Secret",
        PathArguments::AngleBracketed(arguments) if segment.ident == "Option" => matches!(
            arguments.args.first(),
            Some(GenericArgument::Type(inner)) if holds_secret(inner)
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_holds_no_secret() {
        for field in [quote!(key: Secret), quote!(key: Option<halogen::form::Secret>)] {
            let error = expand(quote!(
                struct Gateway {
                    #[row(key)]
                    name: String,
                    #field,
                }
            ))
            .unwrap_err()
            .to_string();
            assert_eq!(
                error,
                "a row is what the lists, the API and MCP read, so it holds no `Secret`: keep the secret in the \
                 store, out of its rows"
            );
        }
    }
}
