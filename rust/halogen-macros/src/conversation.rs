use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Fields, ItemStruct, Path, Type};

const COLUMNS: [&str; 8] = [
    "id",
    "user_id",
    "panel",
    "title",
    "running_message_id",
    "last_message_at",
    "created_at",
    "updated_at",
];

#[derive(FromDeriveInput)]
#[darling(attributes(conversation), supports(struct_named))]
struct Args {
    messages: Option<Path>,
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let args = Args::from_derive_input(&input)?;
    let user = args.user.user();
    let messages = args
        .messages
        .unwrap_or_else(|| syn::parse_quote!(crate::models::ConversationMessage));
    let model: ItemStruct = syn::parse2(item)?;
    let last_message_at = time_type(&model)?;
    let ident = &model.ident;

    let ok = quote!(::core::result::Result::Ok);
    let key = quote! {
        ::core::clone::Clone::clone(<#user as ::laravel::model::Model>::META.key.get(user))
    };
    let ulid = |id| quote!(::halogen::macro_support::parse_key::<<#ident as ::laravel::model::Model>::Key>(#id)?);
    let time = |time| quote!(::halogen::json::from_value::<#last_message_at>(::halogen::json::to_value(#time)?)?);
    // The user's conversations in one place.
    let mine = quote! {
        #ident::query().filter(#ident::user_id.eq(#key)).filter(#ident::panel.eq(panel))
    };
    let conversation_id = ulid(quote!(id));
    let one = quote! {
        #mine.filter(#ident::id.eq(#conversation_id))
    };
    let of_conversation = {
        let id = ulid(quote!(conversation));
        quote!(#messages::query().filter(#messages::conversation_id.eq(#id)))
    };
    let to_conversation = quote! {
        |row: #ident| {
            let mut conversation = ::halogen::store::ConversationRow::new(
                ::std::string::ToString::to_string(&row.id),
                ::std::string::String::clone(&row.title),
                ::std::string::ToString::to_string(&row.last_message_at),
            );
            conversation.running_message_id =
                row.running_message_id.as_ref().map(::std::string::ToString::to_string);
            conversation
        }
    };
    let to_message = quote! {
        |row: #messages| {
            let mut message = ::halogen::store::MessageRow::new(
                ::std::string::ToString::to_string(&row.id),
                row.position,
                row.role,
                row.status,
                ::std::string::ToString::to_string(&row.created_at),
            );
            message.parts = ::halogen::json::Value::clone(&row.parts);
            message.steps = ::halogen::json::Value::clone(&row.steps);
            message.input_tokens = row.input_tokens;
            message.output_tokens = row.output_tokens;
            message.updated_at = ::std::string::ToString::to_string(&row.updated_at);
            message
        }
    };
    let after = time(quote!(&after.last_message_at));
    let after_id = ulid(quote!(&after.id));
    let since = time(quote!(since));
    // The user's tokens, by step, on the conversations' connection.
    let tokens = quote! {
        ::halogen::macro_support::connection::<#ident>()?
            .table(::halogen::macro_support::tokens_table(<#messages as ::laravel::model::Model>::META.table))
    };
    let before = time(quote!(before));
    let claimed = ulid(quote!(message));
    let running = ulid(quote!(running));
    let new_id = ulid(quote!(&conversation.id));
    let new_running = ulid(quote!(&conversation.running_message_id));
    let message_id = ulid(quote!(&message.id));
    let in_conversation = ulid(quote!(conversation));

    let held = quote!(::core::clone::Clone::clone(&user));
    let forget_user = crate::forget::forget_user(
        &user,
        &[
            quote! {
                #messages::query()
                    .filter(#messages::conversation_id.is_in(
                        #ident::query().filter(#ident::user_id.eq(#held)).select_column(#ident::id),
                    ))
                    .delete()
                    .await?
            },
            quote!(#tokens.filter(::laravel::db::col("user_id").eq(#held)).delete().await?),
            crate::forget::delete(ident),
        ],
    );

    Ok(quote! {
        impl ::halogen::store::ConversationStore<#user> for #ident {
            async fn conversations(
                user: &#user,
                panel: &str,
                after: ::core::option::Option<&::halogen::store::ConversationCursor>,
                limit: u64,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::store::ConversationRow>> {
                let mut query = #mine;
                if let ::core::option::Option::Some(after) = after {
                    let at = #after;
                    query = query.filter(
                        #ident::last_message_at.lt(::core::clone::Clone::clone(&at))
                            | (#ident::last_message_at.eq(at) & #ident::id.lt(#after_id)),
                    );
                }
                let rows = query
                    .order_by(#ident::last_message_at.desc())
                    .order_by(#ident::id.desc())
                    .limit(limit)
                    .get()
                    .await?;
                #ok(rows.into_iter().map(#to_conversation).collect())
            }

            async fn conversation(
                user: &#user,
                panel: &str,
                id: &str,
            ) -> ::laravel::Result<::core::option::Option<::halogen::store::ConversationRow>> {
                #ok(#one.first().await?.map(#to_conversation))
            }

            async fn create(
                user: &#user,
                panel: &str,
                conversation: ::halogen::store::NewConversation,
            ) -> ::laravel::Result<()> {
                ::laravel::model::create!(#ident {
                    id: #new_id,
                    user_id: #key,
                    panel: ::std::borrow::ToOwned::to_owned(panel),
                    title: conversation.title,
                    running_message_id: ::core::option::Option::Some(#new_running),
                    last_message_at: ::laravel::now(),
                })
                .await?;
                #ok(())
            }

            async fn rename(user: &#user, panel: &str, id: &str, title: &str) -> ::laravel::Result<bool> {
                let renamed = ::laravel::model::update!(#one { title: ::std::borrow::ToOwned::to_owned(title) }).await?;
                #ok(renamed > 0)
            }

            async fn delete(user: &#user, panel: &str, id: &str) -> ::laravel::Result<bool> {
                let ::core::option::Option::Some(conversation) = #one.first().await? else {
                    return #ok(false);
                };
                #messages::query()
                    .filter(#messages::conversation_id.eq(::core::clone::Clone::clone(&conversation.id)))
                    .delete()
                    .await?;
                #ident::query().filter(#ident::id.eq(conversation.id)).delete().await?;
                #ok(true)
            }

            async fn claim(
                id: &str,
                running: ::core::option::Option<&str>,
                message: &str,
            ) -> ::laravel::Result<bool> {
                let query = #ident::query().filter(#ident::id.eq(#conversation_id));
                let query = match running {
                    ::core::option::Option::Some(running) => {
                        query.filter(#ident::running_message_id.eq(#running))
                    }
                    ::core::option::Option::None => query.filter(#ident::running_message_id.is_null()),
                };
                let claimed = ::laravel::model::update!(query {
                    running_message_id: ::core::option::Option::Some(#claimed),
                    last_message_at: ::laravel::now(),
                })
                .await?;
                #ok(claimed > 0)
            }

            async fn release(id: &str, message: &str) -> ::laravel::Result<()> {
                let query = #ident::query()
                    .filter(#ident::id.eq(#conversation_id))
                    .filter(#ident::running_message_id.eq(#claimed));
                let released: ::core::option::Option<<#ident as ::laravel::model::Model>::Key> = ::core::option::Option::None;
                ::laravel::model::update!(query { running_message_id: released }).await?;
                #ok(())
            }

            async fn messages(
                conversation: &str,
                limit: u64,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::store::MessageRow>> {
                let rows = #of_conversation
                    .order_by(#messages::position.desc())
                    .limit(limit)
                    .get()
                    .await?;
                #ok(rows.into_iter().rev().map(#to_message).collect())
            }

            async fn message(
                conversation: &str,
                id: &str,
            ) -> ::laravel::Result<::core::option::Option<::halogen::store::MessageRow>> {
                let row = #of_conversation.filter(#messages::id.eq(#conversation_id)).first().await?;
                #ok(row.map(#to_message))
            }

            async fn add_message(
                conversation: &str,
                message: ::halogen::store::NewMessage,
            ) -> ::laravel::Result<()> {
                ::laravel::model::create!(#messages {
                    id: #message_id,
                    conversation_id: #in_conversation,
                    position: message.position,
                    role: ::std::borrow::ToOwned::to_owned(message.role),
                    status: ::std::borrow::ToOwned::to_owned(message.status),
                    parts: message.parts,
                    steps: message.steps,
                    input_tokens: 0,
                    output_tokens: 0,
                })
                .await?;
                #ok(())
            }

            async fn save_message(
                conversation: &str,
                status: &str,
                message: &::halogen::store::MessageRow,
            ) -> ::laravel::Result<bool> {
                let query = #of_conversation
                    .filter(#messages::id.eq(#message_id))
                    .filter(#messages::status.eq(status));
                let saved = ::laravel::model::update!(query {
                    status: ::std::string::String::clone(&message.status),
                    parts: ::halogen::json::Value::clone(&message.parts),
                    steps: ::halogen::json::Value::clone(&message.steps),
                    input_tokens: message.input_tokens,
                    output_tokens: message.output_tokens,
                })
                .await?;
                #ok(saved > 0)
            }

            async fn spend(user: &#user, tokens: u64) -> ::laravel::Result<()> {
                let row = ::laravel::db::Values::new()
                    .set("user_id", #key)
                    .set("tokens", i32::try_from(tokens).unwrap_or(i32::MAX))
                    .set("created_at", ::laravel::now().timestamp());
                #tokens.insert(row).await?;
                #ok(())
            }

            async fn spent_tokens(user: &#user, since: &str) -> ::laravel::Result<u64> {
                let spent: ::core::option::Option<i64> = #tokens
                    .filter(::laravel::db::col("user_id").eq(#key))
                    .filter(::laravel::db::col("created_at").ge(#since))
                    .sum("tokens")
                    .await?;
                #ok(u64::try_from(spent.unwrap_or_default()).unwrap_or_default())
            }

            async fn prune(
                panel: &str,
                tenants: bool,
                nested: &[::std::string::String],
                before: &str,
            ) -> ::laravel::Result<u64> {
                let place = #ident::panel.eq(panel);
                let place = if tenants {
                    place | #ident::panel.starts_with(::std::format!("{panel}/"))
                } else {
                    place
                };
                let mut old = #ident::query().filter(place).filter(#ident::last_message_at.lt(#before));
                // A tenant's place is under its panel's, as is a panel's at a path below it.
                for nested in nested {
                    old = old.filter(
                        !(#ident::panel.eq(nested.as_str())
                            | #ident::panel.starts_with(::std::format!("{nested}/"))),
                    );
                }
                #messages::query()
                    .filter(#messages::conversation_id.is_in(old.clone().select_column(#ident::id)))
                    .delete()
                    .await?;
                // A day's budget reads its own day's tokens alone.
                let spent_before = ::laravel::now()
                    .checked_sub(<i64 as ::laravel::time::ToSpan>::days(2))?
                    .timestamp();
                #tokens.filter(::laravel::db::col("created_at").lt(spent_before)).delete().await?;
                old.delete().await
            }

            #forget_user

            async fn has_table() -> ::laravel::Result<bool> {
                let connection = ::halogen::macro_support::connection::<#ident>()?;
                let messages = <#messages as ::laravel::model::Model>::META.table;
                #ok(connection.schema().has_table(<#ident as ::laravel::model::Model>::META.table).await?
                    && connection.schema().has_table(messages).await?
                    && connection.schema().has_table(&::halogen::macro_support::tokens_table(messages)).await?)
            }
        }
    })
}

// The type of the times, which a cursor and a cutoff parse into.
fn time_type(model: &ItemStruct) -> syn::Result<&Type> {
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
                "the conversations' model has no `{missing}`: it needs `id: Ulid`, `user_id` of the user's key type, \
                 `panel: String`, `title: Encrypted<String>`, `running_message_id: Option<Ulid>`, \
                 `last_message_at: Timestamp`, `created_at: Timestamp` and `updated_at: Timestamp`, as \
                 `halogen:install --assistant` writes them"
            ),
        ));
    }
    Ok(&field("last_message_at").expect("every column was found").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[conversation(#args)] #model))
    }

    fn model() -> TokenStream {
        quote!(
            pub struct Conversation {
                pub id: Ulid,
                pub user_id: i64,
                pub panel: String,
                #[serde(skip)]
                pub title: Encrypted<String>,
                pub running_message_id: Option<Ulid>,
                pub last_message_at: Timestamp,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_for_the_user_and_the_messages_model() {
        let tokens = expand(quote!(user = Staff, messages = Line), model())
            .unwrap()
            .to_string();
        assert!(
            tokens.contains(":: halogen :: store :: ConversationStore < Staff > for Conversation"),
            "{tokens}"
        );
        assert!(tokens.contains("Line :: query ()"), "{tokens}");
        assert!(tokens.contains("filter (Conversation :: user_id . eq"), "{tokens}");
        assert!(
            tokens.contains("filter (Conversation :: running_message_id . is_null ())"),
            "{tokens}"
        );
    }

    #[test]
    fn defaults_to_the_installed_models() {
        let tokens = expand(quote!(), model()).unwrap().to_string();
        assert!(
            tokens.contains("ConversationStore < crate :: models :: User >"),
            "{tokens}"
        );
        assert!(
            tokens.contains("crate :: models :: ConversationMessage :: query ()"),
            "{tokens}"
        );
    }

    #[test]
    fn a_missing_column_is_an_error() {
        let error = expand(
            quote!(),
            quote!(
                pub struct Conversation {
                    pub id: Ulid,
                    pub user_id: i64,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the conversations' model has no `panel`"), "{error}");
    }
}
