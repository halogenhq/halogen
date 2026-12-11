use proc_macro2::TokenStream;
use quote::quote;
use syn::{Fields, ItemStruct, Path, Type};

use crate::args;

/// The columns of the personal access tokens' table, as `halogen:install --ai` writes its model.
const COLUMNS: [&str; 9] = [
    "id",
    "user_id",
    "name",
    "token_hash",
    "scopes",
    "expires_at",
    "last_used_at",
    "revoked_at",
    "created_at",
];

/// `#[halogen::access_token(user = User)]` on the model of the personal access tokens' table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let user = args::user(args, "#[halogen::access_token(user = User)]")?;
    let model: ItemStruct = syn::parse2(item)?;
    let user_key = user_key_type(&model)?;
    let ident = &model.ident;
    let ai = quote!(::halogen::ai);
    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);

    // Each query of the user's tokens is filtered by the user's key.
    let mine = quote! {
        #ident::query().filter(#ident::user_id.eq(::core::clone::Clone::clone(#user_meta.key.get(user))))
    };
    let to_token = quote! {
        |row: #ident| #ai::PersonalAccessToken {
            id: ::std::string::ToString::to_string(&row.id),
            name: row.name,
            grant: row.scopes.0,
            last_used_at: row.last_used_at,
            expires_at: row.expires_at,
            revoked_at: row.revoked_at,
            created_at: row.created_at,
        }
    };

    Ok(quote! {
        #model

        impl #ai::AccessTokenStore<#user> for #ident {
            async fn create(user: &#user, row: #ai::AccessTokenRow) -> ::laravel::Result<#ai::PersonalAccessToken> {
                let #ai::AccessTokenRow { name, token_hash, grant, expires_at } = row;
                let user_id: #user_key = ::core::clone::Clone::clone(#user_meta.key.get(user));
                let scopes = ::laravel::db::Json(grant);
                let created =
                    ::laravel::model::create!(#ident { user_id, name, token_hash, scopes, expires_at }).await?;
                let token = #to_token;
                ::core::result::Result::Ok(token(created))
            }

            async fn tokens(user: &#user) -> ::laravel::Result<::std::vec::Vec<#ai::PersonalAccessToken>> {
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
                ::core::result::Result::Ok(user.map(|user| #ai::TokenCredential {
                    user,
                    token_hash: ::core::clone::Clone::clone(&row.token_hash),
                    token: token(row),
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

            async fn revoke(user: &#user, id: &str) -> ::laravel::Result<()> {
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

            async fn prune(before: ::laravel::time::Timestamp) -> ::laravel::Result<u64> {
                #ident::query()
                    .filter(#ident::expires_at.lt(before) | #ident::revoked_at.lt(before))
                    .delete()
                    .await
            }

            async fn has_table() -> ::laravel::Result<bool> {
                let meta = <#ident as ::laravel::model::Model>::META;
                let connection = match meta.connection {
                    ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
                    ::core::option::Option::None => ::laravel::db::default_connection()?,
                };
                connection.schema().has_table(meta.table).await
            }
        }
    })
}

/// The items of a resource's expansion that ask its policy's optional `revoke_ai_access` method
/// whether a user may see and revoke another user's AI access: denied without the method. A method
/// of the policy's own comes first, and without one, the path names the constant of
/// `RevokeAiAccessDefault`, which stands for the denial, as `share_views` is picked.
pub(crate) fn revoke_ai_access_items(policy: &Path, user: &Path) -> TokenStream {
    quote! {
        mod revoke_ai_access_policy {
            #[derive(Clone, Copy)]
            pub struct Denied;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait RevokeAiAccessDefault {
                const revoke_ai_access: Denied = Denied;
            }
        }

        impl revoke_ai_access_policy::RevokeAiAccessDefault for #policy {}

        /// The policy's `revoke_ai_access`, or the denial that stands for a missing one.
        trait PickRevokeAiAccess<M> {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A, M: 'static> PickRevokeAiAccess<(M,)> for A
        where
            A: for<'r> ::laravel::auth::Ability<#user, &'r ResourceModel, M> + 'static,
        {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                check_record(self, user, record)
            }
        }

        impl PickRevokeAiAccess<revoke_ai_access_policy::ByDefault> for revoke_ai_access_policy::Denied {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = (user, record);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(::laravel::auth::Access::from(false)) })
            }
        }

        /// What the policy says of `user` seeing and revoking the AI access of `record`.
        async fn revoke_ai_access_access(
            user: &#user,
            record: &ResourceModel,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            use revoke_ai_access_policy::RevokeAiAccessDefault as _;
            PickRevokeAiAccess::pick(#policy::revoke_ai_access, user, record).await
        }
    }
}

/// `ResourceAuthorization::revoke_ai_access`, which [`revoke_ai_access_items`] answers.
pub(crate) fn revoke_ai_access_method(user: &Path) -> TokenStream {
    quote! {
        fn revoke_ai_access<'a>(
            &'a self,
            user: &'a #user,
            record: &'a (dyn ::core::any::Any + ::core::marker::Send + ::core::marker::Sync),
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
            ::std::boxed::Box::pin(async move {
                let ::core::option::Option::Some(record) = record.downcast_ref::<ResourceModel>() else {
                    return ::core::result::Result::Err(::laravel::abort(500));
                };
                revoke_ai_access_access(user, record).await
            })
        }
    }
}

/// The type of the model's `user_id`, after checking that it has every column of the table.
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
                 `name: String`, `token_hash: String`, `scopes: Json<halogen::ai::Grant>`, `expires_at: Timestamp`, \
                 `last_used_at: Option<Timestamp>`, `revoked_at: Option<Timestamp>` and `created_at: Timestamp`, as \
                 `halogen:install --ai` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("checked above").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> TokenStream {
        quote!(
            pub struct AccessToken {
                pub id: Ulid,
                pub user_id: i64,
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
            tokens.contains(":: halogen :: ai :: AccessTokenStore < User > for AccessToken"),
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
        assert!(
            error.contains("the access tokens' model has no `token_hash`"),
            "{error}"
        );
        let error = expand(quote!(model = User), model()).unwrap_err().to_string();
        assert!(
            error.contains("expected `#[halogen::access_token(user = User)]`"),
            "{error}"
        );
    }
}
