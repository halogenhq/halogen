//! The derives of the second factors' user traits: `HasAppAuthentication`,
//! `HasAppAuthenticationRecovery`, `HasEmailAuthentication` and `HasPasskeys`. Each implements its
//! `halogen::auth` trait on a `#[model]` user, with typed queries of the model, so that the
//! `halogen` crate stays without a database driver.

use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::{Data, DeriveInput, Field, Fields, Meta, Token};

/// A column that a derive reads, by its name, with the type that the derive needs it to hold.
struct Column {
    name: &'static str,
    ty: &'static str,
    /// Whether the value stays on the server, so that the field must be `#[serde(skip)]`.
    secret: bool,
}

/// The user struct's fields, as one derive reads them.
struct User<'a> {
    derive: &'static str,
    input: &'a DeriveInput,
    fields: &'a Punctuated<Field, Token![,]>,
}

impl<'a> User<'a> {
    fn of(input: &'a DeriveInput, derive: &'static str) -> syn::Result<Self> {
        let fields = match &input.data {
            Data::Struct(data) => match &data.fields {
                Fields::Named(fields) => Some(&fields.named),
                _ => None,
            },
            _ => None,
        };
        let Some(fields) = fields else {
            return Err(syn::Error::new_spanned(
                &input.ident,
                format!("`{derive}` needs a `#[model]` struct with named fields"),
            ));
        };
        if !input.generics.params.is_empty() {
            return Err(syn::Error::new_spanned(
                &input.generics,
                format!("`{derive}` can't be derived for a generic struct"),
            ));
        }
        Ok(Self { derive, input, fields })
    }

    /// The field that holds `column`, or an error that names the field or the attribute it lacks.
    fn require(&self, column: &Column) -> syn::Result<&'a Field> {
        let Some(field) = self.find(column.name) else {
            return Err(syn::Error::new_spanned(
                &self.input.ident,
                format!(
                    "`{}` needs the column `{}`: add `{}: {}`{}",
                    self.derive,
                    column.name,
                    column.name,
                    column.ty,
                    if column.secret { ", marked `#[serde(skip)]`" } else { "" },
                ),
            ));
        };
        if column.secret && !is_skipped(field) {
            return Err(syn::Error::new_spanned(
                field.ident.as_ref().unwrap_or(&self.input.ident),
                format!(
                    "`{}` stays on the server, so a page never receives it: mark the field `#[serde(skip)]`",
                    column.name
                ),
            ));
        }
        Ok(field)
    }

    /// The user's `email` field, which names the account in `place`.
    fn email(&self, place: &str) -> syn::Result<&'a syn::Ident> {
        self.find("email")
            .and_then(|field| field.ident.as_ref())
            .ok_or_else(|| {
                syn::Error::new_spanned(
                    &self.input.ident,
                    format!(
                        "`{}` names {place} by the user's email: add an `email` field",
                        self.derive
                    ),
                )
            })
    }

    fn find(&self, name: &str) -> Option<&'a Field> {
        self.fields
            .iter()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    }
}

/// Whether serde leaves the field out of the struct's JSON.
fn is_skipped(field: &Field) -> bool {
    field
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("serde"))
        .any(|attribute| {
            attribute
                .parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)
                .is_ok_and(|metas| {
                    metas
                        .iter()
                        .any(|meta| meta.path().is_ident("skip") || meta.path().is_ident("skip_serializing"))
                })
        })
}

/// The model's own key and a query of the user's row, which every derive filters its writes by.
fn row() -> TokenStream {
    quote! {
        let meta = <Self as ::laravel::model::Model>::META;
        let key = ::core::clone::Clone::clone(meta.key.get(self));
        let row = Self::query().filter(::laravel::db::col(meta.key.name()).eq(key));
    }
}

/// `find_for_multi_factor_authentication`, which loads a user that the challenge only knows by ID:
/// `Auth` loads none by ID (U18).
fn find() -> TokenStream {
    quote! {
        fn find_for_multi_factor_authentication(
            id: <Self as ::laravel::auth::Authenticatable>::Id,
        ) -> impl ::core::future::Future<Output = ::laravel::Result<::core::option::Option<Self>>> + ::core::marker::Send {
            async move { Self::find(id).await }
        }
    }
}

/// Runs `write` in a transaction on the model's connection, which reads the user's row again with
/// `lock_for_update`, so that two requests that change the same list take turns. SQLite drops `FOR
/// UPDATE`, so there the transaction first takes the write lock with a write that changes no row, as
/// `BEGIN IMMEDIATE` would (U24).
fn locked(write: TokenStream) -> TokenStream {
    quote! {
        let connection = match meta.connection {
            ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
            ::core::option::Option::None => ::laravel::db::default_connection()?,
        };
        let sqlite = connection.driver() == ::laravel::db::Driver::Sqlite;
        connection
            .transaction(async |_| {
                if sqlite {
                    Self::query()
                        .filter(::laravel::db::raw!("1 = 0"))
                        .update_values(::laravel::db::Values::new().set(meta.key.name(), ::laravel::db::col(meta.key.name())))
                        .await?;
                }
                let ::core::option::Option::Some(locked) = ::core::clone::Clone::clone(&row).lock_for_update().first().await? else {
                    return ::core::result::Result::Ok(::core::default::Default::default());
                };
                #write
            })
            .await
    }
}

const APP_SECRET: Column = Column {
    name: "app_authentication_secret",
    ty: "Option<Encrypted<String>>",
    secret: true,
};

const APP_LAST_STEP: Column = Column {
    name: "app_authentication_last_step",
    ty: "Option<i64>",
    secret: true,
};

const RECOVERY_CODES: Column = Column {
    name: "app_authentication_recovery_codes",
    ty: "Option<Encrypted<Vec<String>>>",
    secret: true,
};

const EMAIL_AUTHENTICATION: Column = Column {
    name: "has_email_authentication",
    ty: "bool",
    secret: false,
};

const PASSKEYS: Column = Column {
    name: "passkeys",
    ty: "Option<Json<Vec<halogen::auth::Passkey>>>",
    secret: true,
};

/// `#[derive(halogen::auth::HasAppAuthentication)]`.
pub fn expand_app(input: DeriveInput) -> syn::Result<TokenStream> {
    let user = User::of(&input, "HasAppAuthentication")?;
    user.require(&APP_SECRET)?;
    user.require(&APP_LAST_STEP)?;
    let holder = user.email("the account in the authenticator app")?;
    let ident = &input.ident;
    let row = row();
    let find = find();

    Ok(quote! {
        #[automatically_derived]
        impl ::halogen::auth::HasAppAuthentication for #ident {
            fn app_authentication_secret(&self) -> ::core::option::Option<&str> {
                ::core::option::Option::map(
                    ::core::option::Option::as_ref(&self.app_authentication_secret),
                    |secret| ::core::convert::AsRef::<str>::as_ref(secret),
                )
            }

            fn app_authentication_holder_name(&self) -> &str {
                ::core::convert::AsRef::<str>::as_ref(&self.#holder)
            }

            fn save_app_authentication_secret(
                &mut self,
                secret: ::core::option::Option<::std::string::String>,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<()>> + ::core::marker::Send {
                async move {
                    ::laravel::model::update!(self {
                        app_authentication_secret: secret,
                        app_authentication_last_step: ::core::option::Option::None::<i64>,
                    })
                    .await?;
                    ::core::result::Result::Ok(())
                }
            }

            fn accept_app_authentication_step(
                &self,
                step: i64,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<bool>> + ::core::marker::Send {
                async move {
                    #row
                    let fresh = row.filter(
                        #ident::app_authentication_last_step.is_null()
                            | #ident::app_authentication_last_step.lt(step),
                    );
                    let changed = ::laravel::model::update!(fresh {
                        app_authentication_last_step: step,
                    })
                    .await?;
                    ::core::result::Result::Ok(changed > 0)
                }
            }

            #find
        }
    })
}

/// `#[derive(halogen::auth::HasAppAuthenticationRecovery)]`.
pub fn expand_recovery(input: DeriveInput) -> syn::Result<TokenStream> {
    let user = User::of(&input, "HasAppAuthenticationRecovery")?;
    user.require(&RECOVERY_CODES)?;
    let ident = &input.ident;
    let row = row();
    let consume = locked(quote! {
        let codes = ::core::option::Option::map(
            ::core::option::Option::as_ref(&locked.app_authentication_recovery_codes),
            |codes| ::core::ops::Deref::deref(codes).as_slice(),
        );
        let ::core::option::Option::Some(remaining) =
            ::halogen::macro_support::remaining_recovery_codes(codes, code).await
        else {
            return ::core::result::Result::Ok(false);
        };
        ::laravel::model::update!(row { app_authentication_recovery_codes: remaining }).await?;
        ::core::result::Result::Ok(true)
    });

    Ok(quote! {
        #[automatically_derived]
        impl ::halogen::auth::HasAppAuthenticationRecovery for #ident {
            fn app_authentication_recovery_codes(&self) -> ::core::option::Option<&[::std::string::String]> {
                ::core::option::Option::map(
                    ::core::option::Option::as_ref(&self.app_authentication_recovery_codes),
                    |codes| ::core::ops::Deref::deref(codes).as_slice(),
                )
            }

            fn save_app_authentication_recovery_codes(
                &mut self,
                codes: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<()>> + ::core::marker::Send {
                async move {
                    ::laravel::model::update!(self { app_authentication_recovery_codes: codes }).await?;
                    ::core::result::Result::Ok(())
                }
            }

            fn consume_app_authentication_recovery_code<'a>(
                &'a self,
                code: &'a str,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<bool>> + ::core::marker::Send + 'a {
                async move {
                    #row
                    #consume
                }
            }
        }
    })
}

/// `#[derive(halogen::auth::HasEmailAuthentication)]`.
pub fn expand_email(input: DeriveInput) -> syn::Result<TokenStream> {
    let user = User::of(&input, "HasEmailAuthentication")?;
    user.require(&EMAIL_AUTHENTICATION)?;
    let ident = &input.ident;
    let find = find();

    Ok(quote! {
        #[automatically_derived]
        impl ::halogen::auth::HasEmailAuthentication for #ident {
            fn has_email_authentication(&self) -> bool {
                self.has_email_authentication
            }

            fn save_email_authentication(
                &mut self,
                enabled: bool,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<()>> + ::core::marker::Send {
                async move {
                    ::laravel::model::update!(self { has_email_authentication: enabled }).await?;
                    ::core::result::Result::Ok(())
                }
            }

            #find
        }
    })
}

/// `#[derive(halogen::auth::HasPasskeys)]`.
pub fn expand_passkeys(input: DeriveInput) -> syn::Result<TokenStream> {
    let user = User::of(&input, "HasPasskeys")?;
    user.require(&PASSKEYS)?;
    let email = user.email("the passkey in the authenticator")?;
    let ident = &input.ident;
    let row = row();
    let find = find();
    let change = locked(quote! {
        let mut passkeys = ::core::option::Option::map_or_else(
            locked.passkeys,
            ::std::vec::Vec::new,
            |passkeys| passkeys.0,
        );
        if !change(&mut passkeys) {
            return ::core::result::Result::Ok(false);
        }
        ::laravel::model::update!(row { passkeys: ::laravel::db::Json(passkeys) }).await?;
        ::core::result::Result::Ok(true)
    });

    Ok(quote! {
        #[automatically_derived]
        impl ::halogen::auth::HasPasskeys for #ident {
            fn passkeys(&self) -> &[::halogen::auth::Passkey] {
                ::core::option::Option::map_or(
                    ::core::option::Option::as_ref(&self.passkeys),
                    &[],
                    |passkeys| passkeys.0.as_slice(),
                )
            }

            fn passkey_user_name(&self) -> &str {
                ::core::convert::AsRef::<str>::as_ref(&self.#email)
            }

            fn change_passkeys<'a, F>(
                &'a self,
                change: F,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<bool>> + ::core::marker::Send + 'a
            where
                F: ::core::ops::FnOnce(&mut ::std::vec::Vec<::halogen::auth::Passkey>) -> bool
                    + ::core::marker::Send
                    + 'a,
            {
                async move {
                    #row
                    #change
                }
            }

            #find
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn derive(expand: fn(DeriveInput) -> syn::Result<TokenStream>, input: TokenStream) -> String {
        match expand(syn::parse2(input).unwrap()) {
            Ok(tokens) => tokens.to_string(),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn app_authentication_needs_its_columns_kept_from_the_pages() {
        let missing = derive(
            expand_app,
            quote!(
                struct User {
                    id: i64,
                    email: String,
                }
            ),
        );
        assert_eq!(
            missing,
            "`HasAppAuthentication` needs the column `app_authentication_secret`: add \
             `app_authentication_secret: Option<Encrypted<String>>`, marked `#[serde(skip)]`"
        );
        let shown = derive(
            expand_app,
            quote!(
                struct User {
                    email: String,
                    #[serde(skip)]
                    app_authentication_secret: Option<Encrypted<String>>,
                    app_authentication_last_step: Option<i64>,
                }
            ),
        );
        assert_eq!(
            shown,
            "`app_authentication_last_step` stays on the server, so a page never receives it: mark the field \
             `#[serde(skip)]`"
        );
        let accepted = derive(
            expand_app,
            quote!(
                struct User {
                    email: String,
                    #[serde(skip)]
                    app_authentication_secret: Option<Encrypted<String>>,
                    #[serde(skip)]
                    app_authentication_last_step: Option<i64>,
                }
            ),
        );
        assert!(accepted.contains("HasAppAuthentication for User"), "{accepted}");
        assert!(
            accepted.contains("app_authentication_last_step . lt (step)"),
            "{accepted}"
        );
    }

    #[test]
    fn email_authentication_needs_its_switch() {
        let missing = derive(
            expand_email,
            quote!(
                struct User {
                    id: i64,
                }
            ),
        );
        assert_eq!(
            missing,
            "`HasEmailAuthentication` needs the column `has_email_authentication`: add `has_email_authentication: bool`"
        );
    }

    #[test]
    fn recovery_codes_are_consumed_under_a_row_lock() {
        let tokens = derive(
            expand_recovery,
            quote!(
                struct User {
                    #[serde(skip)]
                    app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>,
                }
            ),
        );
        assert!(tokens.contains("lock_for_update"), "{tokens}");
        assert!(tokens.contains("remaining_recovery_codes"), "{tokens}");
    }
}
