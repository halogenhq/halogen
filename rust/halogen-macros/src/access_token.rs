use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Type};

const COLUMNS: [&str; 10] = [
    "id",
    "user_id",
    "panel",
    "name",
    "token_hash",
    "scopes",
    "expires_at",
    "last_used_at",
    "revoked_at",
    "created_at",
];

#[derive(FromDeriveInput)]
#[darling(attributes(access_token), supports(struct_named))]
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
    let ai = quote!(::halogen::ai);
    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);

    // Each query of the user's tokens is filtered by the user's key and the panel's path.
    let mine = quote! {
        #ident::query()
            .filter(#ident::user_id.eq(::core::clone::Clone::clone(#user_meta.key.get(user))))
            .filter(#ident::panel.eq(panel))
    };
    let to_token = quote! {
        |row: #ident| {
            let mut token = #ai::PersonalAccessToken::new(
                ::std::string::ToString::to_string(&row.id),
                row.panel,
                row.name,
                row.scopes.0,
                row.created_at,
                row.expires_at,
            );
            token.last_used_at = row.last_used_at;
            token.revoked_at = row.revoked_at;
            token
        }
    };

    let forget_user = crate::forget::forget_user(&user, &[crate::forget::delete(ident)]);

    Ok(quote! {
        impl ::halogen::store::AccessTokenStore<#user> for #ident {
            async fn create(user: &#user, row: #ai::AccessTokenRow) -> ::laravel::Result<#ai::PersonalAccessToken> {
                let #ai::AccessTokenRow { panel, name, token_hash, grant, expires_at, .. } = row;
                let user_id: #user_key = ::core::clone::Clone::clone(#user_meta.key.get(user));
                let scopes = ::laravel::db::Json(grant);
                let created =
                    ::laravel::model::create!(#ident { user_id, panel, name, token_hash, scopes, expires_at }).await?;
                let token = #to_token;
                ::core::result::Result::Ok(token(created))
            }

            async fn tokens(
                user: &#user,
                panel: &str,
            ) -> ::laravel::Result<::std::vec::Vec<#ai::PersonalAccessToken>> {
                let tokens = #mine
                    .filter(#ident::revoked_at.is_null())
                    .order_by(#ident::created_at.desc())
                    .order_by(#ident::id.desc())
                    .get()
                    .await?;
                ::core::result::Result::Ok(tokens.into_iter().map(#to_token).collect())
            }

            async fn find(
                id: &str,
            ) -> ::laravel::Result<::core::option::Option<#ai::TokenCredential<#user>>> {
                let ::core::result::Result::Ok(key) = ::halogen::macro_support::parse_key::<#model_key>(id) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let ::core::option::Option::Some(row) = #ident::query().filter(#ident::id.eq(key)).first().await? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let user = #user::query()
                    .filter(#user_meta.key.eq(::core::clone::Clone::clone(&row.user_id)))
                    .first()
                    .await?;
                let token = #to_token;
                ::core::result::Result::Ok(user.map(|user| {
                    let token_hash = ::core::clone::Clone::clone(&row.token_hash);
                    #ai::TokenCredential::new(user, token(row), token_hash)
                }))
            }

            async fn touch(id: &str) -> ::laravel::Result<()> {
                let key = ::halogen::macro_support::parse_key::<#model_key>(id)?;
                ::laravel::model::update!(#ident::query().filter(#ident::id.eq(key)) {
                    last_used_at: ::laravel::now()
                })
                .await?;
                ::core::result::Result::Ok(())
            }

            async fn revoke(user: &#user, panel: &str, id: &str) -> ::laravel::Result<()> {
                let key = ::halogen::macro_support::parse_key::<#model_key>(id)?;
                let rows = ::laravel::model::update!(
                    #mine.filter(#ident::id.eq(key)).filter(#ident::revoked_at.is_null()) {
                        revoked_at: ::laravel::now()
                    }
                )
                .await?;
                match rows {
                    0 => ::core::result::Result::Err(::laravel::abort(404)),
                    _ => ::core::result::Result::Ok(()),
                }
            }

            #forget_user

            async fn prune(before: ::laravel::time::Timestamp) -> ::laravel::Result<u64> {
                #ident::query()
                    .filter(#ident::expires_at.lt(before) | #ident::revoked_at.lt(before))
                    .delete()
                    .await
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
    if let Some(missing) = COLUMNS.into_iter().find(|name| field(name).is_none()) {
        return Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the access tokens' model has no `{missing}`: it needs `id: Ulid`, `user_id` of the user's key type, \
                 `panel: String`, `name: String`, `token_hash: String`, `scopes: Json<halogen::ai::Grant>`, \
                 `expires_at: Timestamp`, `last_used_at: Option<Timestamp>`, `revoked_at: Option<Timestamp>` and \
                 `created_at: Timestamp`, as `halogen:install --ai` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("checked above").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[access_token(#args)] #model))
    }

    fn model() -> TokenStream {
        quote!(
            pub struct AccessToken {
                pub id: Ulid,
                pub user_id: i64,
                pub panel: String,
                pub name: String,
                pub token_hash: String,
                pub scopes: Json<halogen::ai::Grant>,
                pub expires_at: Timestamp,
                pub last_used_at: Option<Timestamp>,
                pub revoked_at: Option<Timestamp>,
                pub created_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_over_the_user_s_key() {
        let tokens = expand(quote!(user = User), model()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: store :: AccessTokenStore < User > for AccessToken"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 ="), "{tokens}");
        assert!(
            tokens.contains("filter (AccessToken :: revoked_at . is_null ())"),
            "{tokens}"
        );
    }

    #[test]
    fn the_user_defaults_to_the_application_s() {
        let tokens = expand(TokenStream::new(), model()).unwrap().to_string();
        assert!(
            tokens.contains("AccessTokenStore < crate :: models :: User > for AccessToken"),
            "{tokens}"
        );
    }

    #[test]
    fn a_missing_column_or_argument_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct AccessToken {
                    pub id: Ulid,
                    pub user_id: i64,
                    pub name: String,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the access tokens' model has no `panel`"), "{error}");
        let error = expand(quote!(model = User), model()).unwrap_err().to_string();
        assert_eq!(error, "Unknown field: `model`. Available values: `user`");
    }
}
