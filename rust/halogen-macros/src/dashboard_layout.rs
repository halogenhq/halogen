use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Type};

const COLUMNS: [&str; 7] = [
    "id",
    "user_id",
    "panel",
    "dashboard",
    "widgets",
    "created_at",
    "updated_at",
];

#[derive(FromDeriveInput)]
#[darling(attributes(dashboard_layout), supports(struct_named))]
struct Args {
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let user = Args::from_derive_input(&input)?.user.user();
    let model: ItemStruct = syn::parse2(item)?;
    let user_key = user_key_type(&model)?;
    let ident = &model.ident;

    let key = quote! {
        ::core::clone::Clone::clone(<#user as ::laravel::model::Model>::META.key.get(user))
    };
    // The user's own layout of the dashboard.
    let mine = quote! {
        #ident::query()
            .filter(#ident::user_id.eq(#key))
            .filter(#ident::panel.eq(panel))
            .filter(#ident::dashboard.eq(dashboard))
    };

    let forget_user = crate::forget::forget_user(&user, &[crate::forget::delete(ident)]);

    Ok(quote! {
        impl ::halogen::store::DashboardLayoutStore<#user> for #ident {
            async fn layout(
                user: &#user,
                panel: &str,
                dashboard: &str,
            ) -> ::laravel::Result<::core::option::Option<::std::vec::Vec<::halogen::PlacedWidget>>> {
                let layout = #mine.first().await?;
                ::core::result::Result::Ok(
                    layout.map(|layout: #ident| ::halogen::macro_support::placed_widgets(&layout.widgets)),
                )
            }

            async fn put(
                user: &#user,
                panel: &str,
                dashboard: &str,
                widgets: ::std::vec::Vec<::halogen::PlacedWidget>,
            ) -> ::laravel::Result<()> {
                let user_id: #user_key = #key;
                let widgets = ::halogen::json::to_value(widgets)?;
                let layout = ::laravel::model::row!(#ident {
                    user_id,
                    panel: ::std::borrow::ToOwned::to_owned(panel),
                    dashboard: ::std::borrow::ToOwned::to_owned(dashboard),
                    widgets,
                });
                #ident::upsert(
                    [layout],
                    (#ident::user_id, #ident::panel, #ident::dashboard),
                    [#ident::widgets],
                )
                .await?;
                ::core::result::Result::Ok(())
            }

            #forget_user

            async fn delete(user: &#user, panel: &str, dashboard: &str) -> ::laravel::Result<()> {
                #mine.delete().await?;
                ::core::result::Result::Ok(())
            }
        }
    })
}

fn user_key_type(model: &ItemStruct) -> syn::Result<&Type> {
    let Fields::Named(fields) = &model.fields else {
        return Err(syn::Error::new_spanned(
            model,
            "expected a `#[model]` struct with named fields",
        ));
    };
    let field = |name: &str| {
        fields
            .named
            .iter()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    };
    if let Some(missing) = COLUMNS.iter().find(|name| field(name).is_none()) {
        return Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the dashboard layouts' model has no `{missing}`: it needs `id: Ulid`, `user_id` of the user's key \
                 type, `panel: String`, `dashboard: String`, `widgets: serde_json::Value`, `created_at: Timestamp` \
                 and `updated_at: Timestamp`, as `halogen:install --dashboard-layouts` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("every column was found").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[dashboard_layout(#args)] #model))
    }

    #[test]
    fn implements_the_store_filtered_by_the_users_key() {
        let model = quote!(
            pub struct DashboardLayout {
                pub id: Ulid,
                pub user_id: i64,
                pub panel: String,
                pub dashboard: String,
                pub widgets: serde_json::Value,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        );
        let tokens = expand(quote!(user = User), model.clone()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: store :: DashboardLayoutStore < User > for DashboardLayout"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 ="), "{tokens}");
        assert_eq!(
            tokens.matches("DashboardLayout :: user_id . eq (").count(),
            2,
            "{tokens}"
        );
        let error = expand(quote!(model = User), model).unwrap_err();
        assert_eq!(error.to_string(), "Unknown field: `model`. Available values: `user`");
    }

    #[test]
    fn a_missing_column_is_an_error() {
        let model = quote!(
            pub struct DashboardLayout {
                pub id: Ulid,
                pub user_id: i64,
            }
        );
        let error = expand(quote!(user = User), model).unwrap_err().to_string();
        assert!(error.contains("the dashboard layouts' model has no `panel`"), "{error}");
    }
}
