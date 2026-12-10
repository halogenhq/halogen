use proc_macro2::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Fields, ItemStruct, Path, Type};

/// The columns of the notifications table, as `halogen:install --notifications` writes its model.
const COLUMNS: [&str; 5] = ["id", "user_id", "data", "read_at", "created_at"];

/// `#[halogen::database_notification(user = User)]` on the model of the notifications table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let user = parse_user(args)?;
    let model: ItemStruct = syn::parse2(item)?;
    let (user_key, read_at) = column_types(&model)?;
    let ident = &model.ident;

    // Each query of the user's notifications is filtered by the user's key.
    let mine = quote! {
        #ident::query().filter(#ident::user_id.eq(::core::clone::Clone::clone(
            <#user as ::laravel::model::Model>::META.key.get(user),
        )))
    };
    // A query of one notification that changed no row found none of the user's.
    let found = quote! {
        match rows {
            0 => ::core::result::Result::Err(::laravel::abort(404)),
            _ => ::core::result::Result::Ok(()),
        }
    };
    let one = quote! {
        #mine.filter(#ident::id.eq(::halogen::macro_support::parse_key::<<#ident as ::laravel::model::Model>::Key>(id)?))
    };

    Ok(quote! {
        #model

        impl ::halogen::DatabaseNotificationStore<#user> for #ident {
            async fn store(
                user: ::halogen::NotifiableKey,
                notification: ::halogen::schema::Notification,
            ) -> ::laravel::Result<()> {
                let user_id: #user_key = user.decode()?;
                let data = ::laravel::db::Json(notification);
                ::laravel::model::create!(#ident { user_id, data }).await?;
                ::core::result::Result::Ok(())
            }

            async fn unread_count(user: &#user) -> ::laravel::Result<u64> {
                #mine.filter(#ident::read_at.is_null()).count().await
            }

            async fn page(
                user: &#user,
                per_page: u64,
                cursor_name: &str,
            ) -> ::laravel::Result<::halogen::DatabaseNotificationPage> {
                let page = #mine
                    .order_by(#ident::created_at.desc())
                    .order_by(#ident::id.desc())
                    .cursor_paginate(per_page)
                    .cursor_name(cursor_name)
                    .await?;
                let scroll = ::laravel::inertia::ProvidesScrollMetadata::scroll_metadata(&page);
                let notifications = page
                    .into_items()
                    .into_iter()
                    .map(|notification| ::halogen::schema::DatabaseNotification {
                        id: ::std::string::ToString::to_string(&notification.id),
                        notification: notification.data.0,
                        read_at: notification.read_at.as_ref().map(::std::string::ToString::to_string),
                        created_at: ::std::string::ToString::to_string(&notification.created_at),
                    })
                    .collect();
                ::core::result::Result::Ok(::halogen::DatabaseNotificationPage::new(notifications, scroll))
            }

            async fn mark_as_read(user: &#user, id: &str) -> ::laravel::Result<()> {
                let rows = ::laravel::model::update!(#one { read_at: ::laravel::now() }).await?;
                #found
            }

            async fn mark_as_unread(user: &#user, id: &str) -> ::laravel::Result<()> {
                let rows = ::laravel::model::update!(#one { read_at: <#read_at>::None }).await?;
                #found
            }

            async fn remove(user: &#user, id: &str) -> ::laravel::Result<()> {
                let rows = #one.delete().await?;
                #found
            }

            async fn mark_all_as_read(user: &#user) -> ::laravel::Result<()> {
                ::laravel::model::update!(#mine.filter(#ident::read_at.is_null()) { read_at: ::laravel::now() }).await?;
                ::core::result::Result::Ok(())
            }

            async fn clear(user: &#user) -> ::laravel::Result<()> {
                #mine.delete().await?;
                ::core::result::Result::Ok(())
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

        impl ::laravel::notification::Receives<::halogen::Database> for #user {
            fn route(&self) -> ::core::option::Option<::halogen::NotifiableKey> {
                ::core::option::Option::Some(::halogen::NotifiableKey::new(
                    <#user as ::laravel::model::Model>::META.key.get(self),
                ))
            }
        }
    })
}

/// The `user = User` argument, `crate::models::User` without it.
fn parse_user(args: TokenStream) -> syn::Result<Path> {
    let mut user = None;
    syn::meta::parser(|meta: ParseNestedMeta| {
        if !meta.path.is_ident("user") {
            return Err(meta.error("expected `#[halogen::database_notification(user = User)]`"));
        }
        if user.is_some() {
            return Err(meta.error("duplicate argument"));
        }
        user = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(args)?;
    Ok(user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)))
}

/// The types of the model's `user_id` and `read_at`, after checking that it has every column of the
/// table.
fn column_types(model: &ItemStruct) -> syn::Result<(&Type, &Type)> {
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
    match COLUMNS.map(field) {
        [Some(_), Some(user_id), Some(_), Some(read_at), Some(_)] => Ok((&user_id.ty, &read_at.ty)),
        columns => {
            let missing = COLUMNS.iter().zip(columns).find(|(_, field)| field.is_none());
            Err(syn::Error::new_spanned(
                &model.ident,
                format!(
                    "the notifications model has no `{}`: it needs `id: Ulid`, `user_id` of the user's key type, \
                     `data: Json<halogen::schema::Notification>`, `read_at: Option<Timestamp>` and \
                     `created_at: Timestamp`, as `halogen:install --notifications` writes them",
                    missing.map_or("", |(name, _)| name),
                ),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implements_the_store_and_the_route() {
        let tokens = expand(
            quote!(user = User),
            quote!(
                pub struct DatabaseNotification {
                    pub id: Ulid,
                    pub user_id: i64,
                    pub data: Json<halogen::schema::Notification>,
                    pub read_at: Option<Timestamp>,
                    pub created_at: Timestamp,
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains(":: halogen :: DatabaseNotificationStore < User > for DatabaseNotification"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 = user . decode () ?"), "{tokens}");
        assert!(
            tokens.contains(":: laravel :: notification :: Receives < :: halogen :: Database > for User"),
            "{tokens}"
        );
    }

    #[test]
    fn a_missing_column_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct DatabaseNotification {
                    pub id: Ulid,
                    pub user_id: i64,
                    pub data: Json<halogen::schema::Notification>,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the notifications model has no `read_at`"), "{error}");
        let error = expand(
            quote!(model = User),
            quote!(
                pub struct DatabaseNotification;
            ),
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("expected `#[halogen::database_notification(user = User)]`")
        );
    }
}
