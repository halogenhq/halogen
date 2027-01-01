use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Type};

const COLUMNS: [&str; 5] = ["id", "panel", "user_id", "thread_id", "created_at"];

#[derive(FromDeriveInput)]
#[darling(attributes(discussion_mute), supports(struct_named))]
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

    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let key = quote! {
        ::core::clone::Clone::clone(<#user as ::laravel::model::Model>::META.key.get(user))
    };
    let mine = quote! {
        #ident::query().filter(#ident::user_id.eq(#key)).filter(#ident::panel.eq(panel))
    };
    // What the user muted in the panel: one thread, or the discussions' emails.
    let muted = quote! {
        match thread {
            ::core::option::Option::Some(thread) => {
                let thread: #model_key = ::halogen::macro_support::parse_key(thread)?;
                #mine.filter(#ident::thread_id.eq(thread))
            }
            ::core::option::Option::None => #mine.filter(#ident::thread_id.is_null()),
        }
    };

    let forget_user = crate::forget::forget_user(&user, &[crate::forget::delete(ident)]);

    Ok(quote! {
        impl ::halogen::store::DiscussionMuteStore<#user> for #ident {
            async fn mute(
                user: &#user,
                panel: &str,
                thread: ::core::option::Option<&str>,
            ) -> ::laravel::Result<()> {
                if #muted.exists().await? {
                    return ::core::result::Result::Ok(());
                }
                let user_id: #user_key = #key;
                let thread_id: ::core::option::Option<#model_key> = match thread {
                    ::core::option::Option::Some(thread) => {
                        ::core::option::Option::Some(::halogen::macro_support::parse_key(thread)?)
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                let created = ::laravel::model::create!(#ident {
                    user_id,
                    panel: ::std::borrow::ToOwned::to_owned(panel),
                    thread_id,
                })
                .await;
                // Another request may have muted it in between.
                if created.is_err() && #muted.exists().await? {
                    return ::core::result::Result::Ok(());
                }
                created.map(|_| ())
            }

            #forget_user

            async fn unmute(
                user: &#user,
                panel: &str,
                thread: ::core::option::Option<&str>,
            ) -> ::laravel::Result<()> {
                #muted.delete().await?;
                ::core::result::Result::Ok(())
            }

            async fn is_muted(
                user: &#user,
                panel: &str,
                thread: ::core::option::Option<&str>,
            ) -> ::laravel::Result<bool> {
                #muted.exists().await
            }

            async fn muted(
                user: &#user,
                panel: &str,
                threads: &[::std::string::String],
            ) -> ::laravel::Result<::std::vec::Vec<::std::string::String>> {
                let threads: ::std::vec::Vec<#model_key> =
                    threads.iter().filter_map(|thread| ::halogen::macro_support::parse_key(thread).ok()).collect();
                if threads.is_empty() {
                    return ::core::result::Result::Ok(::std::vec::Vec::new());
                }
                let muted = #mine.filter(#ident::thread_id.is_in(threads)).get().await?;
                ::core::result::Result::Ok(
                    muted
                        .iter()
                        .filter_map(|mute| mute.thread_id.as_ref().map(::std::string::ToString::to_string))
                        .collect(),
                )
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
                "the discussions' mutes' model has no `{missing}`: it needs `id: Ulid`, `panel: String`, `user_id` of \
                 the user's key type, `thread_id: Option<Ulid>` and `created_at: Timestamp`, as \
                 `halogen:install --discussions` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("every column was found").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[discussion_mute(user = User)] #model))
    }

    #[test]
    fn implements_the_store_filtered_by_the_users_key() {
        let tokens = expand(quote!(
            pub struct DiscussionMute {
                pub id: Ulid,
                pub panel: String,
                pub user_id: i64,
                pub thread_id: Option<Ulid>,
                pub created_at: Timestamp,
            }
        ))
        .unwrap()
        .to_string();
        assert!(tokens.contains(":: halogen :: store :: DiscussionMuteStore < User > for DiscussionMute"));
        assert!(tokens.contains("DiscussionMute :: user_id . eq"));
    }

    #[test]
    fn names_the_column_that_the_model_lacks() {
        let error = expand(quote!(
            pub struct DiscussionMute {
                pub id: Ulid,
                pub panel: String,
                pub user_id: i64,
                pub created_at: Timestamp,
            }
        ))
        .unwrap_err()
        .to_string();
        assert!(
            error.starts_with("the discussions' mutes' model has no `thread_id`"),
            "{error}"
        );
    }
}
