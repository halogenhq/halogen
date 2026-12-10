use proc_macro2::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Fields, ItemStruct, Path};

/// The columns of the OAuth clients' table, as `halogen:install --ai` writes its model.
const COLUMNS: [&str; 8] = [
    "id",
    "client_id",
    "name",
    "client_uri",
    "logo_uri",
    "redirect_uris",
    "is_registered",
    "created_at",
];

/// The arguments: the panel's user and the models of the other four tables, each with the name that
/// `halogen:install --ai` gives it in `crate::models` unless named.
struct Args {
    user: Path,
    consents: Path,
    codes: Path,
    tokens: Path,
    identities: Path,
}

const USAGE: &str = "#[halogen::oauth_store(user = User)]";

fn parse_args(args: TokenStream) -> syn::Result<Args> {
    let (mut user, mut consents, mut codes, mut tokens, mut identities) = (None, None, None, None, None);
    syn::meta::parser(|meta: ParseNestedMeta| {
        let slot = match meta.path.get_ident().map(ToString::to_string).as_deref() {
            Some("user") => &mut user,
            Some("consents") => &mut consents,
            Some("codes") => &mut codes,
            Some("tokens") => &mut tokens,
            Some("identities") => &mut identities,
            _ => {
                return Err(meta.error(format!(
                    "expected `{USAGE}`, with `consents`, `codes`, `tokens` and `identities` to name other models"
                )));
            }
        };
        if slot.is_some() {
            return Err(meta.error("duplicate argument"));
        }
        *slot = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(args)?;
    Ok(Args {
        user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
        consents: consents.unwrap_or_else(|| syn::parse_quote!(crate::models::OAuthConsent)),
        codes: codes.unwrap_or_else(|| syn::parse_quote!(crate::models::OAuthAuthorizationCode)),
        tokens: tokens.unwrap_or_else(|| syn::parse_quote!(crate::models::OAuthToken)),
        identities: identities.unwrap_or_else(|| syn::parse_quote!(crate::models::OAuthIdentity)),
    })
}

/// `#[halogen::oauth_store(user = User)]` on the model of the OAuth clients' table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let Args {
        user,
        consents,
        codes,
        tokens,
        identities,
    } = parse_args(args)?;
    let model: ItemStruct = syn::parse2(item)?;
    check_columns(&model)?;
    let clients = &model.ident;
    let oauth = quote!(::halogen::ai::oauth);
    let ok = quote!(::core::result::Result::Ok);
    let some = quote!(::core::option::Option::Some);
    let none = quote!(::core::option::Option::None);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);
    let user_key = quote!(::core::clone::Clone::clone(#user_meta.key.get(user)));
    let client_key = quote!(::halogen::macro_support::parse_key::<<#clients as ::laravel::model::Model>::Key>(client)?);
    let find_user = |user_id| {
        quote! {
            #user::query()
                .filter(#user_meta.key.eq(::core::clone::Clone::clone(#user_id)))
                .first()
                .await?
        }
    };
    let token_user = find_user(quote!(&row.user_id));
    let enterprise = quote!(::halogen::ai::oauth::enterprise);
    let identity_of = quote! {
        {
            let query = #identities::query()
                .filter(#identities::issuer.eq(identity.issuer.as_str()))
                .filter(#identities::subject.eq(identity.subject.as_str()));
            match &identity.tenant {
                #some(tenant) => query.filter(#identities::tenant.eq(tenant.as_str())),
                #none => query.filter(#identities::tenant.is_null()),
            }
        }
    };

    let to_client = quote! {
        |row: #clients| #oauth::OAuthClient {
            id: ::std::string::ToString::to_string(&row.id),
            client_id: row.client_id,
            name: row.name,
            client_uri: row.client_uri,
            logo_uri: row.logo_uri,
            redirect_uris: row.redirect_uris.0,
            is_registered: row.is_registered,
        }
    };
    let to_token = quote! {
        |row: #tokens| #oauth::OAuthToken {
            id: ::std::string::ToString::to_string(&row.id),
            client: ::std::string::ToString::to_string(&row.oauth_client_id),
            grant: row.scopes.0,
            resource: row.resource,
            expires_at: row.expires_at,
            refresh_expires_at: row.refresh_expires_at,
            revoked_at: row.revoked_at,
        }
    };
    // A token's row with its user, or none when the user no longer exists.
    let credential = quote! {
        match row {
            #some(row) => {
                let user = #token_user;
                let token = #to_token;
                #ok(user.map(|user| #oauth::OAuthCredential { user, token: token(row) }))
            }
            #none => #ok(#none),
        }
    };
    let consent_of = quote! {
        #consents::query()
            .filter(#consents::user_id.eq(#user_key))
            .filter(#consents::oauth_client_id.eq(#client_key))
    };

    Ok(quote! {
        #model

        impl #oauth::OAuthStore<#user> for #clients {
            async fn client(client_id: &str) -> ::laravel::Result<::core::option::Option<#oauth::OAuthClient>> {
                let row = #clients::query().filter(#clients::client_id.eq(client_id)).first().await?;
                #ok(row.map(#to_client))
            }

            async fn save_client(row: #oauth::OAuthClientRow) -> ::laravel::Result<#oauth::OAuthClient> {
                let #oauth::OAuthClientRow { client_id, name, client_uri, logo_uri, redirect_uris, is_registered } = row;
                let redirect_uris = ::laravel::db::Json(redirect_uris);
                let existing = #clients::query().filter(#clients::client_id.eq(client_id.as_str())).first().await?;
                let saved = match existing {
                    #some(existing) => {
                        ::laravel::model::update!(#clients::query().filter(#clients::id.eq(::core::clone::Clone::clone(&existing.id))) {
                            name: ::core::clone::Clone::clone(&name),
                            client_uri: ::core::clone::Clone::clone(&client_uri),
                            logo_uri: ::core::clone::Clone::clone(&logo_uri),
                            redirect_uris: ::core::clone::Clone::clone(&redirect_uris),
                            is_registered: is_registered,
                        })
                        .await?;
                        #clients { name, client_uri, logo_uri, redirect_uris, is_registered, ..existing }
                    }
                    #none => {
                        ::laravel::model::create!(#clients { client_id, name, client_uri, logo_uri, redirect_uris, is_registered })
                            .await?
                    }
                };
                let client = #to_client;
                #ok(client(saved))
            }

            async fn consent(
                user: &#user,
                client: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::Consent>> {
                let consent = #consent_of.first().await?;
                #ok(consent.map(|consent| #oauth::Consent { grant: consent.scopes.0, issuer: consent.issuer }))
            }

            async fn save_consent(user: &#user, client: &str, consent: #oauth::Consent) -> ::laravel::Result<()> {
                let scopes = ::laravel::db::Json(consent.grant);
                let issuer = consent.issuer;
                if #consent_of.first().await?.is_some() {
                    ::laravel::model::update!(#consent_of { scopes: scopes, issuer: issuer }).await?;
                } else {
                    let user_id = #user_key;
                    let oauth_client_id = #client_key;
                    ::laravel::model::create!(#consents { user_id, oauth_client_id, scopes, issuer }).await?;
                }
                #ok(())
            }

            async fn consents(user: &#user) -> ::laravel::Result<::std::vec::Vec<#oauth::ConnectedClient>> {
                let rows = #consents::query()
                    .filter(#consents::user_id.eq(#user_key))
                    .order_by(#consents::created_at.desc())
                    .get()
                    .await?;
                let mut connected = ::std::vec::Vec::with_capacity(rows.len());
                for row in rows {
                    let client = #clients::query()
                        .filter(#clients::id.eq(::core::clone::Clone::clone(&row.oauth_client_id)))
                        .first()
                        .await?;
                    if let #some(client) = client {
                        let to_client = #to_client;
                        connected.push(#oauth::ConnectedClient {
                            client: to_client(client),
                            grant: row.scopes.0,
                            issuer: row.issuer,
                            connected_at: row.created_at,
                        });
                    }
                }
                #ok(connected)
            }

            async fn revoke_consent(user: &#user, client: &str) -> ::laravel::Result<()> {
                if #consent_of.delete().await? == 0 {
                    return ::core::result::Result::Err(::laravel::abort(404));
                }
                ::laravel::model::update!(
                    #tokens::query()
                        .filter(#tokens::user_id.eq(#user_key))
                        .filter(#tokens::oauth_client_id.eq(#client_key))
                        .filter(#tokens::revoked_at.is_null()) {
                        revoked_at: ::laravel::now()
                    }
                )
                .await?;
                #codes::query()
                    .filter(#codes::user_id.eq(#user_key))
                    .filter(#codes::oauth_client_id.eq(#client_key))
                    .delete()
                    .await?;
                #ok(())
            }

            async fn create_code(user: &#user, row: #oauth::AuthorizationCodeRow) -> ::laravel::Result<()> {
                let #oauth::AuthorizationCodeRow {
                    code_hash, client, redirect_uri, code_challenge, grant, resource, expires_at,
                } = row;
                let user_id = #user_key;
                let oauth_client_id = ::halogen::macro_support::parse_key::<<#clients as ::laravel::model::Model>::Key>(&client)?;
                let scopes = ::laravel::db::Json(grant);
                ::laravel::model::create!(#codes {
                    user_id, oauth_client_id, code_hash, redirect_uri, code_challenge, scopes, resource, expires_at,
                })
                .await?;
                #ok(())
            }

            async fn take_code(
                code_hash: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::AuthorizationCode<#user>>> {
                let #some(row) = #codes::query().filter(#codes::code_hash.eq(code_hash)).first().await? else {
                    return #ok(#none);
                };
                // Of two requests with one code, the one whose delete removed it gets it.
                let taken = #codes::query()
                    .filter(#codes::id.eq(::core::clone::Clone::clone(&row.id)))
                    .delete()
                    .await?;
                if taken == 0 {
                    return #ok(#none);
                }
                let user = #token_user;
                #ok(user.map(|user| #oauth::AuthorizationCode {
                    user,
                    row: #oauth::AuthorizationCodeRow {
                        code_hash: row.code_hash,
                        client: ::std::string::ToString::to_string(&row.oauth_client_id),
                        redirect_uri: row.redirect_uri,
                        code_challenge: row.code_challenge,
                        grant: row.scopes.0,
                        resource: row.resource,
                        expires_at: row.expires_at,
                    },
                }))
            }

            async fn create_token(user: &#user, row: #oauth::OAuthTokenRow) -> ::laravel::Result<#oauth::OAuthToken> {
                let #oauth::OAuthTokenRow {
                    client, token_hash, refresh_token_hash, grant, resource, expires_at, refresh_expires_at,
                } = row;
                let user_id = #user_key;
                let oauth_client_id = ::halogen::macro_support::parse_key::<<#clients as ::laravel::model::Model>::Key>(&client)?;
                let scopes = ::laravel::db::Json(grant);
                let created = ::laravel::model::create!(#tokens {
                    user_id, oauth_client_id, token_hash, refresh_token_hash, scopes, resource, expires_at,
                    refresh_expires_at,
                })
                .await?;
                let token = #to_token;
                #ok(token(created))
            }

            async fn find_token(
                token_hash: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::OAuthCredential<#user>>> {
                let row = #tokens::query().filter(#tokens::token_hash.eq(token_hash)).first().await?;
                #credential
            }

            async fn find_refresh_token(
                refresh_token_hash: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::OAuthCredential<#user>>> {
                let row = #tokens::query()
                    .filter(#tokens::refresh_token_hash.eq(refresh_token_hash))
                    .first()
                    .await?;
                #credential
            }

            async fn revoke_token(id: &str) -> ::laravel::Result<bool> {
                let key = ::halogen::macro_support::parse_key::<<#tokens as ::laravel::model::Model>::Key>(id)?;
                let revoked = ::laravel::model::update!(
                    #tokens::query().filter(#tokens::id.eq(key)).filter(#tokens::revoked_at.is_null()) {
                        revoked_at: ::laravel::now()
                    }
                )
                .await?;
                #ok(revoked > 0)
            }

            async fn rotate_token(
                id: &str,
                user: &#user,
                row: #oauth::OAuthTokenRow,
            ) -> ::laravel::Result<::core::option::Option<#oauth::OAuthToken>> {
                let key = ::halogen::macro_support::parse_key::<<#tokens as ::laravel::model::Model>::Key>(id)?;
                let meta = <#tokens as ::laravel::model::Model>::META;
                let connection = match meta.connection {
                    #some(name) => ::laravel::db::connection(name)?,
                    #none => ::laravel::db::default_connection()?,
                };
                // The revocation's row lock holds a concurrent rotation until the replacement is
                // committed, which then finds the token revoked.
                connection
                    .transaction(async |_| {
                        let revoked = ::laravel::model::update!(
                            #tokens::query().filter(#tokens::id.eq(key)).filter(#tokens::revoked_at.is_null()) {
                                revoked_at: ::laravel::now()
                            }
                        )
                        .await?;
                        if revoked == 0 {
                            return #ok(#none);
                        }
                        let created = <Self as #oauth::OAuthStore<#user>>::create_token(user, row).await?;
                        #ok(#some(created))
                    })
                    .await
            }

            async fn revoke_tokens(user: &#user, client: &str) -> ::laravel::Result<()> {
                ::laravel::model::update!(
                    #tokens::query()
                        .filter(#tokens::user_id.eq(#user_key))
                        .filter(#tokens::oauth_client_id.eq(#client_key))
                        .filter(#tokens::revoked_at.is_null()) {
                        revoked_at: ::laravel::now()
                    }
                )
                .await?;
                #ok(())
            }

            async fn prune(before: ::laravel::time::Timestamp) -> ::laravel::Result<u64> {
                let codes = #codes::query().filter(#codes::expires_at.lt(before)).delete().await?;
                let tokens = #tokens::query()
                    .filter(
                        (#tokens::expires_at.lt(before)
                            & (#tokens::refresh_expires_at.is_null() | #tokens::refresh_expires_at.lt(before)))
                            | #tokens::revoked_at.lt(before),
                    )
                    .delete()
                    .await?;
                #ok(codes + tokens)
            }
        }

        impl #enterprise::EnterpriseIdentityStore<#user> for #clients {
            async fn find(
                identity: &#enterprise::EnterpriseIdentity,
            ) -> ::laravel::Result<::core::option::Option<#user>> {
                let #some(row) = #identity_of.first().await? else {
                    return #ok(#none);
                };
                #user::query()
                    .filter(#user_meta.key.eq(::core::clone::Clone::clone(&row.user_id)))
                    .first()
                    .await
            }

            async fn find_verified(email: &str) -> ::laravel::Result<::core::option::Option<#user>> {
                let user = #user::query().filter(#user::email.eq(email)).first().await?;
                #ok(user.filter(|user| ::laravel::auth::MustVerifyEmail::has_verified_email(user)))
            }

            async fn link(identity: &#enterprise::EnterpriseIdentity, user: &#user) -> ::laravel::Result<()> {
                if #identity_of.first().await?.is_none() {
                    let user_id = #user_key;
                    let issuer = ::core::clone::Clone::clone(&identity.issuer);
                    let tenant = ::core::clone::Clone::clone(&identity.tenant);
                    let subject = ::core::clone::Clone::clone(&identity.subject);
                    ::laravel::model::create!(#identities { user_id, issuer, tenant, subject }).await?;
                }
                #ok(())
            }
        }
    })
}

/// Checks that the clients' model has every column of its table.
fn check_columns(model: &ItemStruct) -> syn::Result<()> {
    let Fields::Named(fields) = &model.fields else {
        return Err(syn::Error::new_spanned(
            model,
            "expected a `#[model]` struct with named fields",
        ));
    };
    let has = |name: &str| {
        fields
            .named
            .iter()
            .any(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    };
    match COLUMNS.into_iter().find(|name| !has(name)) {
        Some(missing) => Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the OAuth clients' model has no `{missing}`: it needs `id: Ulid`, `client_id: String`, `name: \
                 String`, `client_uri: Option<String>`, `logo_uri: Option<String>`, `redirect_uris: \
                 Json<Vec<String>>`, `is_registered: bool` and `created_at: Timestamp`, as `halogen:install --ai` \
                 writes them"
            ),
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> TokenStream {
        quote!(
            pub struct OAuthClient {
                pub id: Ulid,
                pub client_id: String,
                pub name: String,
                pub client_uri: Option<String>,
                pub logo_uri: Option<String>,
                pub redirect_uris: Json<Vec<String>>,
                pub is_registered: bool,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_over_the_default_models() {
        let tokens = expand(quote!(user = User), model()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: ai :: oauth :: OAuthStore < User > for OAuthClient"),
            "{tokens}"
        );
        assert!(
            tokens.contains("crate :: models :: OAuthConsent :: query ()"),
            "{tokens}"
        );
        assert!(tokens.contains("crate :: models :: OAuthToken :: query ()"), "{tokens}");
        assert!(
            tokens.contains("enterprise :: EnterpriseIdentityStore < User > for OAuthClient"),
            "{tokens}"
        );
        assert!(
            tokens.contains("crate :: models :: OAuthIdentity :: query ()"),
            "{tokens}"
        );
    }

    #[test]
    fn the_other_models_may_be_named() {
        let tokens = expand(quote!(user = Member, tokens = AiToken), model())
            .unwrap()
            .to_string();
        assert!(tokens.contains("OAuthStore < Member >"), "{tokens}");
        assert!(tokens.contains("AiToken :: query ()"), "{tokens}");
    }

    #[test]
    fn a_missing_column_or_unknown_argument_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct OAuthClient {
                    pub id: Ulid,
                    pub client_id: String,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the OAuth clients' model has no `name`"), "{error}");
        let error = expand(quote!(model = User), model()).unwrap_err().to_string();
        assert!(
            error.contains("expected `#[halogen::oauth_store(user = User)]`"),
            "{error}"
        );
    }
}
