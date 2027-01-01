use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Type};

const COLUMNS: [&str; 9] = [
    "id",
    "user_id",
    "panel",
    "title",
    "screen",
    "shared",
    "pinned",
    "created_at",
    "updated_at",
];

#[derive(FromDeriveInput)]
#[darling(attributes(screen), supports(struct_named))]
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
    let place = quote! {
        #ident::query().filter(#ident::panel.eq(place))
    };
    // The user's own screens of the place.
    let mine = quote! {
        #place.filter(#ident::user_id.eq(#key))
    };
    let id = quote! {
        ::halogen::macro_support::parse_key::<<#ident as ::laravel::model::Model>::Key>(id)?
    };
    // The owners of the screens that others share, loaded at once.
    let stored = quote! {
        async |screens: ::std::vec::Vec<#ident>, key: #user_key| -> ::laravel::Result<::std::vec::Vec<::halogen::store::StoredScreen<#user>>> {
            let others: ::std::vec::Vec<#user_key> = screens
                .iter()
                .filter(|screen| screen.user_id != key)
                .map(|screen| ::core::clone::Clone::clone(&screen.user_id))
                .collect();
            let owners = if others.is_empty() {
                ::std::vec::Vec::new()
            } else {
                #user::query().find_many(others).await?
            };
            screens
                .into_iter()
                .map(|screen| {
                    let is_own = screen.user_id == key;
                    let owner = owners
                        .iter()
                        .find(|owner| !is_own && *<#user as ::laravel::model::Model>::META.key.get(owner) == screen.user_id)
                        .cloned();
                    let mut stored = ::halogen::store::StoredScreen::new(
                        ::std::string::ToString::to_string(&screen.id),
                        screen.title.into_inner(),
                        ::halogen::json::from_value(screen.screen.into_inner())?,
                        screen.updated_at,
                    );
                    stored.shared = screen.shared;
                    stored.pinned = screen.pinned;
                    stored.is_own = is_own;
                    stored.owner = owner;
                    ::core::result::Result::Ok(stored)
                })
                .collect()
        }
    };

    let forget_user = crate::forget::forget_user(&user, &[crate::forget::delete(ident)]);

    Ok(quote! {
        impl ::halogen::store::ScreenStore<#user> for #ident {
            async fn screens(
                user: &#user,
                place: &str,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::store::StoredScreen<#user>>> {
                let key: #user_key = #key;
                let screens = #place
                    .filter(#ident::user_id.eq(::core::clone::Clone::clone(&key)) | #ident::shared.eq(true))
                    .get()
                    .await?;
                let mut screens = (#stored)(screens, key).await?;
                // The titles are encrypted, so they sort once read: a place's own and shared screens are few, each
                // saved by hand.
                screens.sort_by(|left, right| {
                    (!left.is_own, &left.title, &left.id).cmp(&(!right.is_own, &right.title, &right.id))
                });
                ::core::result::Result::Ok(screens)
            }

            async fn pinned(
                user: &#user,
                place: &str,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::store::PinnedScreen>> {
                let key: #user_key = #key;
                let screens = #place
                    .filter(#ident::pinned.eq(true))
                    .filter(#ident::user_id.eq(::core::clone::Clone::clone(&key)) | #ident::shared.eq(true))
                    .get()
                    .await?;
                let mut pinned: ::std::vec::Vec<_> = screens
                    .into_iter()
                    .map(|screen| (
                        screen.user_id != key,
                        screen.title.into_inner(),
                        ::std::string::ToString::to_string(&screen.id),
                    ))
                    .collect();
                pinned.sort();
                ::core::result::Result::Ok(
                    pinned
                        .into_iter()
                        .map(|(_, title, id)| ::halogen::store::PinnedScreen::new(id, title))
                        .collect(),
                )
            }

            async fn screen(
                user: &#user,
                place: &str,
                id: &str,
            ) -> ::laravel::Result<::core::option::Option<::halogen::store::StoredScreen<#user>>> {
                let key: #user_key = #key;
                let screen = #place
                    .filter(#ident::id.eq(#id))
                    .filter(#ident::user_id.eq(::core::clone::Clone::clone(&key)) | #ident::shared.eq(true))
                    .first()
                    .await?;
                let screens = (#stored)(screen.into_iter().collect(), key).await?;
                ::core::result::Result::Ok(screens.into_iter().next())
            }

            async fn create(
                user: &#user,
                place: &str,
                screen: ::halogen::store::NewScreen,
            ) -> ::laravel::Result<::std::string::String> {
                let user_id: #user_key = #key;
                let created = ::laravel::model::create!(#ident {
                    user_id,
                    panel: ::std::borrow::ToOwned::to_owned(place),
                    title: screen.title,
                    screen: ::halogen::json::to_value(screen.screen)?,
                    shared: screen.shared,
                    pinned: screen.pinned,
                })
                .await?;
                ::core::result::Result::Ok(::std::string::ToString::to_string(&created.id))
            }

            async fn update(
                user: &#user,
                place: &str,
                id: &str,
                changes: ::halogen::store::ScreenChanges,
            ) -> ::laravel::Result<()> {
                let one = #mine.filter(#ident::id.eq(#id));
                if one.clone().first().await?.is_none() {
                    return ::core::result::Result::Err(::laravel::abort(404));
                }
                let mut update = one.update();
                if let ::core::option::Option::Some(title) = changes.title {
                    update = update.title(title);
                }
                if let ::core::option::Option::Some(screen) = changes.screen {
                    update = update.screen(::halogen::json::to_value(screen)?);
                }
                if let ::core::option::Option::Some(shared) = changes.shared {
                    update = update.shared(shared);
                }
                if let ::core::option::Option::Some(pinned) = changes.pinned {
                    update = update.pinned(pinned);
                }
                update.await?;
                ::core::result::Result::Ok(())
            }

            #forget_user

            async fn delete(user: &#user, place: &str, id: &str) -> ::laravel::Result<()> {
                match #mine.filter(#ident::id.eq(#id)).delete().await? {
                    0 => ::core::result::Result::Err(::laravel::abort(404)),
                    _ => ::core::result::Result::Ok(()),
                }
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
                "the screens' model has no `{missing}`: it needs `id: Ulid`, `user_id` of the user's key type, \
                 `panel: String`, `title: Encrypted<String>`, `screen: Encrypted<serde_json::Value>`, \
                 `shared: bool`, `pinned: bool`, `created_at: Timestamp` and `updated_at: Timestamp`, as \
                 `halogen:install --assistant` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("every column was found").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[screen(#args)] #model))
    }

    fn model() -> TokenStream {
        quote!(
            pub struct Screen {
                pub id: Ulid,
                pub user_id: i64,
                pub panel: String,
                #[serde(skip)]
                pub title: Encrypted<String>,
                #[serde(skip)]
                pub screen: Encrypted<serde_json::Value>,
                pub shared: bool,
                pub pinned: bool,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_filtered_by_the_users_key_or_the_sharing() {
        let tokens = expand(quote!(user = User), model()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: store :: ScreenStore < User > for Screen"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 ="), "{tokens}");
        assert!(
            tokens.contains(
                "Screen :: user_id . eq (:: core :: clone :: Clone :: clone (& key)) | Screen :: shared . eq (true)"
            ),
            "{tokens}"
        );
    }

    #[test]
    fn a_missing_column_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct Screen {
                    pub id: Ulid,
                    pub user_id: i64,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the screens' model has no `panel`"), "{error}");
    }
}
