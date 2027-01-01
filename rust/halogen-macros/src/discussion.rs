use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Expr, ExprArray, ExprPath, Fields, GenericArgument, ItemStruct, Path, PathArguments, Type};

const COLUMNS: [&str; 14] = [
    "id",
    "user_id",
    "panel",
    "context_type",
    "context_key",
    "parent_id",
    "body",
    "mentions",
    "answers_id",
    "answer_status",
    "answer_read",
    "edited_at",
    "deleted_at",
    "created_at",
];

const FIELDS: &str = "`id: Ulid`, `user_id: Option<..>` of the user's key type, `panel: String`, \
                      `context_type: String`, `context_key: String`, `parent_id: Option<Ulid>`, `body: String`, \
                      `mentions: Json<Vec<serde_json::Value>>`, `answers_id: Option<Ulid>`, \
                      `answer_status: Option<String>`, `answer_read: Option<Json<serde_json::Value>>`, \
                      `edited_at: Option<Timestamp>`, `deleted_at: Option<Timestamp>` and `created_at: Timestamp`";

#[derive(FromDeriveInput)]
#[darling(attributes(discussion), supports(struct_named))]
struct Args {
    search: Option<ExprArray>,
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let args = Args::from_derive_input(&input)?;
    let user = args.user.user();
    let search = args.search.map(search_columns).transpose()?;
    let model: ItemStruct = syn::parse2(item)?;
    let user_key = user_key(&model)?;
    let ident = &model.ident;
    let store = quote!(::halogen::discussions);
    let model_key = quote!(<#ident as ::laravel::model::Model>::Key);
    let user_meta = quote!(<#user as ::laravel::model::Model>::META);
    let search = match search {
        Some(columns) => columns,
        None => vec![syn::parse_quote!(#user::name)],
    };
    let matches = search.iter().map(|column| quote!(#column.contains(search)));
    let in_context = quote! {
        #ident::query()
            .filter(#ident::panel.eq(context.panel))
            .filter(#ident::context_type.eq(context.context_type))
            .filter(#ident::context_key.eq(context.key))
    };
    // An answer counts once it came.
    let finished = quote! {
        #in_context
            .filter(#ident::deleted_at.is_null())
            .filter(#ident::answer_status.is_null() | #ident::answer_status.eq("completed"))
    };

    let forget_user = crate::forget::forget_user(
        &user,
        &[
            quote! {{
                let nobody: ::core::option::Option<#user_key> = ::core::option::Option::None;
                let nothing = ::laravel::db::Json(::std::vec::Vec::<::halogen::json::Value>::new());
                let theirs = #ident::query().filter(#ident::user_id.eq(::core::clone::Clone::clone(&user)));
                ::laravel::model::update!(theirs {
                    user_id: nobody,
                    body: ::std::string::String::new(),
                    mentions: nothing,
                    deleted_at: ::laravel::now(),
                })
                .await?
            }},
            quote!(without_mentions(&::halogen::json::to_value(&user)?).await?),
        ],
    );

    Ok(quote! {
        impl ::halogen::store::DiscussionStore<#user> for #ident {
            async fn post(message: #store::NewMessage) -> ::laravel::Result<::std::string::String> {
                let #store::NewMessage { author, panel, context_type, context_key, parent, body, mentions, .. } = message;
                let user_id: ::core::option::Option<#user_key> = ::halogen::json::from_value(author)?;
                let parent_id: ::core::option::Option<#model_key> = match parent {
                    ::core::option::Option::Some(parent) => {
                        ::core::option::Option::Some(::halogen::macro_support::parse_key(&parent)?)
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                let mentions = ::laravel::db::Json(mentions);
                let message = ::laravel::model::create!(#ident {
                    user_id, panel, context_type, context_key, parent_id, body, mentions
                })
                .await?;
                ::core::result::Result::Ok(::std::string::ToString::to_string(&message.id))
            }

            async fn page(
                context: #store::ContextRef<'_>,
                before: ::core::option::Option<&str>,
                limit: u64,
            ) -> ::laravel::Result<::std::vec::Vec<#store::StoredMessage<#user>>> {
                let mut messages = #in_context;
                if let ::core::option::Option::Some(before) = before {
                    let before: #model_key = ::halogen::macro_support::parse_key(before)?;
                    messages = messages.filter(#ident::id.lt(before));
                }
                stored(messages.order_by(#ident::id.desc()).limit(limit).get().await?).await
            }

            async fn find(
                context: #store::ContextRef<'_>,
                id: &str,
            ) -> ::laravel::Result<::core::option::Option<#store::StoredMessage<#user>>> {
                let ::core::result::Result::Ok(id) = ::halogen::macro_support::parse_key::<#model_key>(id) else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let found = #in_context.filter(#ident::id.eq(id)).get().await?;
                ::core::result::Result::Ok(stored(found).await?.into_iter().next())
            }

            async fn edit(
                id: &str,
                body: ::std::string::String,
                mentions: ::std::vec::Vec<::halogen::json::Value>,
            ) -> ::laravel::Result<()> {
                let id: #model_key = ::halogen::macro_support::parse_key(id)?;
                let mentions = ::laravel::db::Json(mentions);
                let one = #ident::query().filter(#ident::id.eq(id));
                ::laravel::model::update!(one { body, mentions, edited_at: ::laravel::now() }).await?;
                ::core::result::Result::Ok(())
            }

            async fn delete(id: &str) -> ::laravel::Result<()> {
                let id: #model_key = ::halogen::macro_support::parse_key(id)?;
                let one = #ident::query().filter(#ident::id.eq(id));
                ::laravel::model::update!(one { deleted_at: ::laravel::now() }).await?;
                ::core::result::Result::Ok(())
            }

            async fn forget_message(id: &str) -> ::laravel::Result<()> {
                let id: #model_key = ::halogen::macro_support::parse_key(id)?;
                #ident::query().filter(#ident::id.eq(id)).delete().await?;
                ::core::result::Result::Ok(())
            }

            async fn start_answer(answer: #store::NewAnswer) -> ::laravel::Result<::std::string::String> {
                let #store::NewAnswer { asker, panel, context_type, context_key, question, thread, .. } = answer;
                let user_id: ::core::option::Option<#user_key> = ::halogen::json::from_value(asker)?;
                let question: #model_key = ::halogen::macro_support::parse_key(&question)?;
                let parent_id: ::core::option::Option<#model_key> =
                    ::core::option::Option::Some(::halogen::macro_support::parse_key(&thread)?);
                let id = ::halogen::macro_support::ulid_after(&question);
                let answers_id = ::core::option::Option::Some(question);
                let answer_status = ::core::option::Option::Some(::std::string::String::from("running"));
                let body = ::std::string::String::new();
                let mentions = ::laravel::db::Json(::std::vec::Vec::new());
                let answer = ::laravel::model::create!(#ident {
                    id, user_id, panel, context_type, context_key, parent_id, body, mentions, answers_id, answer_status
                })
                .await?;
                ::core::result::Result::Ok(::std::string::ToString::to_string(&answer.id))
            }

            async fn complete_answer(
                id: &str,
                body: ::std::string::String,
                read: ::halogen::schema::DiscussionAnswerRead,
            ) -> ::laravel::Result<bool> {
                let id: #model_key = ::halogen::macro_support::parse_key(id)?;
                let answer_status = ::core::option::Option::Some(::std::string::String::from("completed"));
                let answer_read = ::core::option::Option::Some(::laravel::db::Json(::halogen::json::to_value(read)?));
                let running = #ident::query().filter(#ident::id.eq(id)).filter(#ident::answer_status.eq("running"));
                let count = ::laravel::model::update!(running { body, answer_status, answer_read }).await?;
                ::core::result::Result::Ok(count > 0)
            }

            async fn fail_answer(id: &str) -> ::laravel::Result<bool> {
                let id: #model_key = ::halogen::macro_support::parse_key(id)?;
                let answer_status = ::core::option::Option::Some(::std::string::String::from("failed"));
                let running = #ident::query().filter(#ident::id.eq(id)).filter(#ident::answer_status.eq("running"));
                let count = ::laravel::model::update!(running { answer_status }).await?;
                ::core::result::Result::Ok(count > 0)
            }

            async fn is_answering(context: #store::ContextRef<'_>) -> ::laravel::Result<bool> {
                #in_context
                    .filter(#ident::answer_status.eq("running"))
                    .filter(#ident::created_at.gt(::halogen::macro_support::lost_answers_until()))
                    .exists()
                    .await
            }

            async fn latest(
                context: #store::ContextRef<'_>,
            ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                let latest = #finished
                    .order_by(#ident::id.desc())
                    .first()
                    .await?;
                ::core::result::Result::Ok(latest.map(|message| ::std::string::ToString::to_string(&message.id)))
            }

            async fn unread(
                context: #store::ContextRef<'_>,
                reader: &#user,
                seen: ::core::option::Option<&str>,
            ) -> ::laravel::Result<u64> {
                let reader = #user_meta.key.get(reader);
                let mut unread = #finished.filter(
                    #ident::user_id.ne(::core::clone::Clone::clone(reader))
                        | #ident::user_id.is_null()
                        | #ident::answer_status.is_not_null(),
                );
                if let ::core::option::Option::Some(seen) = seen {
                    if let ::core::result::Result::Ok(seen) = ::halogen::macro_support::parse_key::<#model_key>(seen) {
                        unread = unread.filter(#ident::id.gt(seen));
                    }
                }
                unread.count().await
            }

            async fn participants(
                context: #store::ContextRef<'_>,
                thread: &str,
            ) -> ::laravel::Result<::std::vec::Vec<#user>> {
                let thread: #model_key = ::halogen::macro_support::parse_key(thread)?;
                let authors = #in_context
                    .filter(#ident::id.eq(thread.clone()) | #ident::parent_id.eq(thread))
                    .filter(#ident::user_id.is_not_null())
                    .select_column(#ident::user_id);
                #user::query().filter(#user_meta.key.is_in(authors)).get().await
            }

            async fn users(keys: &[::halogen::json::Value]) -> ::laravel::Result<::std::vec::Vec<#user>> {
                let keys: ::std::vec::Vec<#user_key> =
                    keys.iter().filter_map(|key| ::halogen::macro_support::decode_key(key)).collect();
                if keys.is_empty() {
                    return ::core::result::Result::Ok(::std::vec::Vec::new());
                }
                #user::query().filter(#user_meta.key.is_in(keys)).get().await
            }

            async fn search_users(search: &str, limit: u64) -> ::laravel::Result<::std::vec::Vec<#user>> {
                let mut users = #user::query();
                if !search.is_empty() {
                    users = users.filter(#(#matches)|*);
                }
                users.order_by(#user_meta.key.asc()).limit(limit).get().await
            }

            async fn keys(
                panel: &str,
                context_type: &str,
            ) -> ::laravel::Result<::std::vec::Vec<::std::string::String>> {
                #ident::query()
                    .distinct()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::context_type.eq(context_type))
                    .pluck(#ident::context_key)
                    .await
            }

            #forget_user

            async fn forget(panel: &str, context_type: &str, keys: &[::std::string::String]) -> ::laravel::Result<u64> {
                #ident::query()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::context_type.eq(context_type))
                    .filter(#ident::context_key.is_in(keys.iter().map(::std::string::String::as_str)))
                    .delete()
                    .await
            }
        }

        impl ::laravel::notification::Receives<::halogen::DiscussionChannel> for #user {
            fn route(&self) -> ::core::option::Option<::halogen::NotifiableKey> {
                ::core::option::Option::Some(::halogen::NotifiableKey::new(#user_meta.key.get(self)))
            }
        }

        /// Takes `user` out of the mentions of every message, and returns how many mentioned them.
        async fn without_mentions(user: &::halogen::json::Value) -> ::laravel::Result<u64> {
            let mut changed: u64 = 0;
            let mut after: ::core::option::Option<#model_key> = ::core::option::Option::None;
            loop {
                let mut messages = #ident::query().filter(#ident::mentions.json_contains(user));
                if let ::core::option::Option::Some(after) = after.take() {
                    messages = messages.filter(#ident::id.gt(after));
                }
                for message in messages.order_by(#ident::id.asc()).limit(200).get().await? {
                    let mut mentions = message.mentions.0;
                    mentions.retain(|mentioned| mentioned != user);
                    let mentions = ::laravel::db::Json(mentions);
                    let one = #ident::query().filter(#ident::id.eq(::core::clone::Clone::clone(&message.id)));
                    changed += ::laravel::model::update!(one { mentions }).await?;
                    after = ::core::option::Option::Some(message.id);
                }
                if after.is_none() {
                    return ::core::result::Result::Ok(changed);
                }
            }
        }

        /// The messages as the discussions read them, with their authors.
        async fn stored(
            messages: ::std::vec::Vec<#ident>,
        ) -> ::laravel::Result<::std::vec::Vec<#store::StoredMessage<#user>>> {
            let keys: ::std::vec::Vec<#user_key> =
                messages.iter().filter_map(|message| message.user_id.clone()).collect();
            let users = if keys.is_empty() {
                ::std::vec::Vec::new()
            } else {
                #user::query().filter(#user_meta.key.is_in(keys)).get().await?
            };
            ::core::result::Result::Ok(
                messages
                    .into_iter()
                    .map(|message| {
                        let mut stored = #store::StoredMessage::new(
                            ::std::string::ToString::to_string(&message.id),
                            message.body,
                            ::std::string::ToString::to_string(&message.created_at),
                        );
                        stored.parent = message.parent_id.as_ref().map(::std::string::ToString::to_string);
                        stored.author = users
                            .iter()
                            .find(|user| {
                                ::core::option::Option::Some(#user_meta.key.get(user)) == message.user_id.as_ref()
                            })
                            .cloned();
                        stored.answer = ::halogen::macro_support::stored_answer(
                            message.answers_id.as_ref().map(::std::string::ToString::to_string),
                            message.answer_status.as_deref(),
                            message.answer_read.map(|read| read.0),
                            &message.created_at,
                        );
                        stored.mentions = message.mentions.0;
                        stored.edited_at = message.edited_at.as_ref().map(::std::string::ToString::to_string);
                        stored.deleted_at = message.deleted_at.as_ref().map(::std::string::ToString::to_string);
                        stored
                    })
                    .collect(),
            )
        }
    })
}

pub(crate) fn typed_methods(user: &Path) -> TokenStream {
    quote! {
        fn discussed<'a>(
            &'a self,
            slug: &'a str,
            user: &'a #user,
            key: ::halogen::macro_support::DiscussionKey<'a>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::ErasedRecord<'static>>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let model = match key {
                    ::halogen::macro_support::DiscussionKey::Route(key) => {
                        let ::core::result::Result::Ok(route_key) = ::halogen::macro_support::parse_key::<RouteKey>(key) else {
                            return ::core::result::Result::Ok(::core::option::Option::None);
                        };
                        find_by_route_key(::core::option::Option::Some(user), route_key, scope).await?
                    }
                    ::halogen::macro_support::DiscussionKey::Primary(key) => {
                        let meta = <ResourceModel as ::laravel::model::Model>::META;
                        let ::core::result::Result::Ok(key) =
                            ::halogen::macro_support::parse_key::<<ResourceModel as ::laravel::model::Model>::Key>(key)
                        else {
                            return ::core::result::Result::Ok(::core::option::Option::None);
                        };
                        scoped(user, scope).filter(meta.key.eq(key)).first().await?
                    }
                };
                ::core::result::Result::Ok(model.map(|model| ::halogen::ErasedRecord::owned(slug, model)))
            })
        }

        fn existing_keys<'a>(
            &'a self,
            keys: &'a [::std::string::String],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
            ::std::boxed::Box::pin(async move {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                // A key is compared parsed, since the database may write it otherwise than the message holds it, as a ULID in
                // another case.
                let parsed: ::std::vec::Vec<(&::std::string::String, <ResourceModel as ::laravel::model::Model>::Key)> =
                    keys.iter()
                        .filter_map(|key| {
                            ::core::option::Option::Some((key, ::halogen::macro_support::parse_key(key).ok()?))
                        })
                        .collect();
                if parsed.is_empty() {
                    return ::core::result::Result::Ok(::std::vec::Vec::new());
                }
                let existing: ::std::collections::HashSet<<ResourceModel as ::laravel::model::Model>::Key> =
                    ResourceModel::query()
                        .filter(meta.key.is_in(parsed.iter().map(|(_, key)| ::core::clone::Clone::clone(key))))
                        .pluck(meta.key)
                        .await?
                        .into_iter()
                        .collect();
                ::core::result::Result::Ok(
                    parsed
                        .into_iter()
                        .filter(|(_, key)| existing.contains(key))
                        .map(|(text, _)| ::core::clone::Clone::clone(text))
                        .collect(),
                )
            })
        }
    }
}

fn search_columns(search: ExprArray) -> syn::Result<Vec<ExprPath>> {
    if search.elems.is_empty() {
        return Err(syn::Error::new_spanned(
            search,
            "`search` names at least one column of the user, such as `User::name`",
        ));
    }
    search
        .elems
        .into_iter()
        .map(|column| match column {
            Expr::Path(column) => Ok(column),
            column => Err(syn::Error::new_spanned(
                column,
                "`search` names columns of the user, such as `User::name`",
            )),
        })
        .collect()
}

fn user_key(model: &ItemStruct) -> syn::Result<&Type> {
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
    if let Some(name) = COLUMNS.iter().find(|name| field(name).is_none()) {
        return Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the discussions' model has no `{name}`: it needs {FIELDS}, as `halogen:install --discussions` writes \
                 them"
            ),
        ));
    }
    let user_id = field("user_id").expect("every column was found");
    option_of(&user_id.ty).ok_or_else(|| {
        syn::Error::new_spanned(
            &user_id.ty,
            "`user_id` is null once its user is deleted: make it an `Option` of the user's key type",
        )
    })
}

fn option_of(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else {
        return None;
    };
    let segment = path.path.segments.last()?;
    let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
        return None;
    };
    match (segment.ident == "Option", arguments.args.first()) {
        (true, Some(GenericArgument::Type(inner))) => Some(inner),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[discussion(#args)] #model))
    }

    fn model(user_id: TokenStream) -> TokenStream {
        quote!(
            pub struct DiscussionMessage {
                pub id: Ulid,
                pub user_id: #user_id,
                pub panel: String,
                pub context_type: String,
                pub context_key: String,
                pub parent_id: Option<Ulid>,
                pub body: String,
                pub mentions: Json<Vec<serde_json::Value>>,
                pub answers_id: Option<Ulid>,
                pub answer_status: Option<String>,
                pub answer_read: Option<Json<serde_json::Value>>,
                pub edited_at: Option<Timestamp>,
                pub deleted_at: Option<Timestamp>,
                pub created_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_and_the_channel_over_the_users_key() {
        let tokens = expand(quote!(user = User), model(quote!(Option<i64>)))
            .unwrap()
            .to_string();
        assert!(
            tokens.contains(":: halogen :: store :: DiscussionStore < User > for DiscussionMessage"),
            "{tokens}"
        );
        assert!(
            tokens.contains(":: laravel :: notification :: Receives < :: halogen :: DiscussionChannel > for User"),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "let user_id : :: core :: option :: Option < i64 > = :: halogen :: json :: from_value (author) ?"
            ),
            "{tokens}"
        );
    }

    #[test]
    fn the_picker_searches_the_name_unless_told_otherwise() {
        let tokens = expand(quote!(user = User), model(quote!(Option<i64>)))
            .unwrap()
            .to_string();
        assert!(
            tokens.contains("users . filter (User :: name . contains (search))"),
            "{tokens}"
        );
        let tokens = expand(
            quote!(user = User, search = [User::name, User::email]),
            model(quote!(Option<i64>)),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("users . filter (User :: name . contains (search) | User :: email . contains (search))"),
            "{tokens}"
        );
    }

    #[test]
    fn a_user_id_that_isnt_nullable_is_refused() {
        let error = expand(quote!(user = User), model(quote!(i64))).unwrap_err();
        assert!(error.to_string().contains("make it an `Option`"), "{error}");
    }

    #[test]
    fn a_missing_column_is_named() {
        let error = expand(
            quote!(),
            quote!(
                pub struct DiscussionMessage {
                    pub id: Ulid,
                    pub user_id: Option<i64>,
                }
            ),
        )
        .unwrap_err();
        assert!(error.to_string().contains("has no `panel`"), "{error}");
    }

    #[test]
    fn an_unknown_argument_is_refused() {
        let error = expand(quote!(users = User), model(quote!(Option<i64>))).unwrap_err();
        assert_eq!(error.to_string(), "Unknown field: `users`. Did you mean `user`?");
    }
}
