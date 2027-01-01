use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Path};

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

#[derive(FromDeriveInput)]
#[darling(attributes(oauth), supports(struct_named))]
struct Args {
    consents: Option<Path>,
    codes: Option<Path>,
    tokens: Option<Path>,
    identities: Option<Path>,
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let args = Args::from_derive_input(&input)?;
    let user = args.user.user();
    let named = |model: Option<Path>, default: Path| model.unwrap_or(default);
    let consents = named(args.consents, syn::parse_quote!(crate::models::OauthConsent));
    let codes = named(args.codes, syn::parse_quote!(crate::models::OauthAuthorizationCode));
    let tokens = named(args.tokens, syn::parse_quote!(crate::models::OauthToken));
    let identities = named(args.identities, syn::parse_quote!(crate::models::OauthIdentity));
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
        |row: #clients| {
            let mut client = #oauth::OauthClient::new(
                ::std::string::ToString::to_string(&row.id),
                row.client_id,
                row.name,
                row.redirect_uris.0,
            );
            client.client_uri = row.client_uri;
            client.logo_uri = row.logo_uri;
            client.is_registered = row.is_registered;
            client
        }
    };
    let to_token = quote! {
        |row: #tokens| {
            let mut token = #oauth::OauthToken::new(
                ::std::string::ToString::to_string(&row.id),
                ::std::string::ToString::to_string(&row.oauth_client_id),
                row.scopes.0,
                row.resource,
                row.expires_at,
            );
            token.refresh_expires_at = row.refresh_expires_at;
            token.revoked_at = row.revoked_at;
            token
        }
    };
    // A token's row with its user, or none when the user no longer exists.
    let credential = quote! {
        match row {
            #some(row) => {
                let user = #token_user;
                let token = #to_token;
                #ok(user.map(|user| #oauth::OauthCredential::new(user, token(row))))
            }
            #none => #ok(#none),
        }
    };
    let consents_of = quote! {
        #consents::query()
            .filter(#consents::user_id.eq(#user_key))
            .filter(#consents::oauth_client_id.eq(#client_key))
    };
    let consent_at = quote! { #consents_of.filter(#consents::resource.eq(resource)) };

    let forget_user = crate::forget::forget_user(
        &user,
        &[&codes, &tokens, &consents, &identities].map(crate::forget::delete),
    );

    Ok(quote! {
        impl ::halogen::store::OauthStore<#user> for #clients {
            async fn client(client_id: &str) -> ::laravel::Result<::core::option::Option<#oauth::OauthClient>> {
                let row = #clients::query().filter(#clients::client_id.eq(client_id)).first().await?;
                #ok(row.map(#to_client))
            }

            async fn save_client(row: #oauth::OauthClientRow) -> ::laravel::Result<#oauth::OauthClient> {
                let #oauth::OauthClientRow { client_id, name, client_uri, logo_uri, redirect_uris, is_registered, .. } = row;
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
                resource: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::Consent>> {
                let consent = #consent_at.first().await?;
                #ok(consent.map(|row| {
                    let mut consent = #oauth::Consent::new(row.resource, row.scopes.0);
                    consent.issuer = row.issuer;
                    consent
                }))
            }

            async fn save_consent(user: &#user, client: &str, consent: #oauth::Consent) -> ::laravel::Result<()> {
                let #oauth::Consent { resource: server, grant, issuer, .. } = consent;
                let scopes = ::laravel::db::Json(grant);
                let resource = server.as_str();
                if #consent_at.first().await?.is_some() {
                    ::laravel::model::update!(#consent_at { scopes: scopes, issuer: issuer }).await?;
                } else {
                    let user_id = #user_key;
                    let oauth_client_id = #client_key;
                    let resource = server;
                    ::laravel::model::create!(#consents { user_id, oauth_client_id, resource, scopes, issuer }).await?;
                }
                #ok(())
            }

            async fn consents(user: &#user) -> ::laravel::Result<::std::vec::Vec<#oauth::ConnectedClient>> {
                let rows = #consents::query()
                    .filter(#consents::user_id.eq(#user_key))
                    .order_by(#consents::created_at.desc())
                    .get()
                    .await?;
                if rows.is_empty() {
                    return #ok(::std::vec::Vec::new());
                }
                let keys: ::std::vec::Vec<_> =
                    rows.iter().map(|row| ::core::clone::Clone::clone(&row.oauth_client_id)).collect();
                let clients: ::std::vec::Vec<#oauth::OauthClient> =
                    #clients::query().filter(#clients::id.is_in(keys)).get().await?.into_iter().map(#to_client).collect();
                #ok(rows
                    .into_iter()
                    .filter_map(|row| {
                        let id = ::std::string::ToString::to_string(&row.oauth_client_id);
                        let client = clients.iter().find(|client| client.id == id)?;
                        let mut connected = #oauth::ConnectedClient::new(
                            ::core::clone::Clone::clone(client),
                            row.resource,
                            row.scopes.0,
                            row.created_at,
                        );
                        connected.issuer = row.issuer;
                        #some(connected)
                    })
                    .collect())
            }

            async fn revoke_consent(user: &#user, client: &str) -> ::laravel::Result<()> {
                if #consents_of.delete().await? == 0 {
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

            async fn revoke_consent_at(
                user: &#user,
                client: &str,
                is_own: &(dyn ::core::ops::Fn(&str) -> bool + ::core::marker::Sync),
            ) -> ::laravel::Result<()> {
                let kept: ::std::vec::Vec<_> = #consents_of
                    .get()
                    .await?
                    .into_iter()
                    .filter(|row| is_own(&row.resource))
                    .map(|row| row.id)
                    .collect();
                if kept.is_empty() || #consents::query().filter(#consents::id.is_in(kept)).delete().await? == 0 {
                    return ::core::result::Result::Err(::laravel::abort(404));
                }
                <Self as ::halogen::store::OauthStore<#user>>::revoke_tokens_at(user, client, is_own).await?;
                let codes: ::std::vec::Vec<_> = #codes::query()
                    .filter(#codes::user_id.eq(#user_key))
                    .filter(#codes::oauth_client_id.eq(#client_key))
                    .get()
                    .await?
                    .into_iter()
                    .filter(|row| is_own(&row.resource))
                    .map(|row| row.id)
                    .collect();
                if !codes.is_empty() {
                    #codes::query().filter(#codes::id.is_in(codes)).delete().await?;
                }
                #ok(())
            }

            async fn create_code(user: &#user, row: #oauth::AuthorizationCodeRow) -> ::laravel::Result<()> {
                let #oauth::AuthorizationCodeRow {
                    code_hash, client, redirect_uri, code_challenge, grant, resource, expires_at, ..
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
                #ok(user.map(|user| {
                    let row = #oauth::AuthorizationCodeRow::new(
                        row.code_hash,
                        ::std::string::ToString::to_string(&row.oauth_client_id),
                        row.redirect_uri,
                        row.code_challenge,
                        row.scopes.0,
                        row.resource,
                        row.expires_at,
                    );
                    #oauth::AuthorizationCode::new(user, row)
                }))
            }

            async fn create_token(user: &#user, row: #oauth::OauthTokenRow) -> ::laravel::Result<#oauth::OauthToken> {
                let #oauth::OauthTokenRow {
                    client, token_hash, refresh_token_hash, grant, resource, expires_at, refresh_expires_at, ..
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
            ) -> ::laravel::Result<::core::option::Option<#oauth::OauthCredential<#user>>> {
                let row = #tokens::query().filter(#tokens::token_hash.eq(token_hash)).first().await?;
                #credential
            }

            async fn find_refresh_token(
                refresh_token_hash: &str,
            ) -> ::laravel::Result<::core::option::Option<#oauth::OauthCredential<#user>>> {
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
                row: #oauth::OauthTokenRow,
            ) -> ::laravel::Result<::core::option::Option<#oauth::OauthToken>> {
                let key = ::halogen::macro_support::parse_key::<<#tokens as ::laravel::model::Model>::Key>(id)?;
                let connection = ::halogen::macro_support::connection::<#tokens>()?;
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
                        let created = <Self as ::halogen::store::OauthStore<#user>>::create_token(user, row).await?;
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

            async fn revoke_tokens_at(
                user: &#user,
                client: &str,
                is_own: &(dyn ::core::ops::Fn(&str) -> bool + ::core::marker::Sync),
            ) -> ::laravel::Result<()> {
                let held: ::std::vec::Vec<_> = #tokens::query()
                    .filter(#tokens::user_id.eq(#user_key))
                    .filter(#tokens::oauth_client_id.eq(#client_key))
                    .filter(#tokens::revoked_at.is_null())
                    .get()
                    .await?
                    .into_iter()
                    .filter(|row| is_own(&row.resource))
                    .map(|row| row.id)
                    .collect();
                for ids in held.chunks(500) {
                    ::laravel::model::update!(
                        #tokens::query()
                            .filter(#tokens::id.is_in(ids.to_vec()))
                            .filter(#tokens::revoked_at.is_null()) {
                            revoked_at: ::laravel::now()
                        }
                    )
                    .await?;
                }
                #ok(())
            }

            #forget_user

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

        impl ::halogen::store::EnterpriseIdentityStore<#user> for #clients {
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

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[oauth(#args)] #model))
    }

    fn model() -> TokenStream {
        quote!(
            pub struct OauthClient {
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
            tokens.contains(":: halogen :: store :: OauthStore < User > for OauthClient"),
            "{tokens}"
        );
        assert!(
            tokens.contains("crate :: models :: OauthConsent :: query ()"),
            "{tokens}"
        );
        assert!(tokens.contains("crate :: models :: OauthToken :: query ()"), "{tokens}");
        assert!(
            tokens.contains("store :: EnterpriseIdentityStore < User > for OauthClient"),
            "{tokens}"
        );
        assert!(
            tokens.contains("crate :: models :: OauthIdentity :: query ()"),
            "{tokens}"
        );
    }

    #[test]
    fn the_other_models_may_be_named() {
        let tokens = expand(quote!(user = Member, tokens = AiToken), model())
            .unwrap()
            .to_string();
        assert!(tokens.contains("OauthStore < Member >"), "{tokens}");
        assert!(tokens.contains("AiToken :: query ()"), "{tokens}");
    }

    #[test]
    fn a_missing_column_or_unknown_argument_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct OauthClient {
                    pub id: Ulid,
                    pub client_id: String,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the OAuth clients' model has no `name`"), "{error}");
        let error = expand(quote!(model = User), model()).unwrap_err().to_string();
        assert!(error.starts_with("Unknown field: `model`"), "{error}");
    }
}
