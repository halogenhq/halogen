use proc_macro2::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::{Parse, Parser};
use syn::punctuated::Punctuated;
use syn::{ExprPath, Fields, GenericArgument, ItemStruct, Path, PathArguments, Token, Type, bracketed};

/// The columns of the discussions' table, as `halogen:install --discussions` writes its model.
const COLUMNS: [&str; 11] = [
    "id",
    "user_id",
    "panel",
    "context_type",
    "context_key",
    "parent_id",
    "body",
    "mentions",
    "edited_at",
    "deleted_at",
    "created_at",
];

const FIELDS: &str = "`id: Ulid`, `user_id: Option<..>` of the user's key type, `panel: String`, \
                      `context_type: String`, `context_key: String`, `parent_id: Option<Ulid>`, `body: String`, \
                      `mentions: Json<Vec<serde_json::Value>>`, `edited_at: Option<Timestamp>`, \
                      `deleted_at: Option<Timestamp>` and `created_at: Timestamp`";

const USAGE: &str = "expected `#[halogen::discussion(user = User)]` or \
                     `#[halogen::discussion(user = User, search = [User::name, User::email])]`";

/// `#[halogen::discussion(user = User, search = [User::name])]` on the model of the discussions'
/// table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let (user, search) = parse_args(args)?;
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

    Ok(quote! {
        #model

        impl #store::DiscussionStore<#user> for #ident {
            async fn post(message: #store::NewMessage) -> ::laravel::Result<::std::string::String> {
                let #store::NewMessage { author, panel, context_type, context_key, parent, body, mentions } = message;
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

            async fn latest(
                context: #store::ContextRef<'_>,
            ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                let latest = #in_context
                    .filter(#ident::deleted_at.is_null())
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
                let mut unread = #in_context
                    .filter(#ident::deleted_at.is_null())
                    .filter(#ident::user_id.ne(::core::clone::Clone::clone(reader)) | #ident::user_id.is_null());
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
                let mut keys = #ident::query()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::context_type.eq(context_type))
                    .pluck(#ident::context_key)
                    .await?;
                keys.sort();
                keys.dedup();
                ::core::result::Result::Ok(keys)
            }

            async fn forget(panel: &str, context_type: &str, keys: &[::std::string::String]) -> ::laravel::Result<u64> {
                #ident::query()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::context_type.eq(context_type))
                    .filter(#ident::context_key.is_in(keys.iter().map(::std::string::String::as_str)))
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

        impl ::laravel::notification::Receives<::halogen::DiscussionChannel> for #user {
            fn route(&self) -> ::core::option::Option<::halogen::NotifiableKey> {
                ::core::option::Option::Some(::halogen::NotifiableKey::new(#user_meta.key.get(self)))
            }
        }

        /// The messages as the discussions read them, with their authors.
        async fn stored(
            messages: ::std::vec::Vec<#ident>,
        ) -> ::laravel::Result<::std::vec::Vec<#store::StoredMessage<#user>>> {
            let keys: ::std::vec::Vec<#user_key> =
                messages.iter().filter_map(|message| message.user_id.clone()).collect();
            let users = match keys.is_empty() {
                true => ::std::vec::Vec::new(),
                false => #user::query().filter(#user_meta.key.is_in(keys)).get().await?,
            };
            ::core::result::Result::Ok(
                messages
                    .into_iter()
                    .map(|message| #store::StoredMessage {
                        id: ::std::string::ToString::to_string(&message.id),
                        parent: message.parent_id.as_ref().map(::std::string::ToString::to_string),
                        author: users
                            .iter()
                            .find(|user| {
                                ::core::option::Option::Some(#user_meta.key.get(user)) == message.user_id.as_ref()
                            })
                            .cloned(),
                        body: message.body,
                        mentions: message.mentions.0,
                        created_at: ::std::string::ToString::to_string(&message.created_at),
                        edited_at: message.edited_at.as_ref().map(::std::string::ToString::to_string),
                        deleted_at: message.deleted_at.as_ref().map(::std::string::ToString::to_string),
                    })
                    .collect(),
            )
        }
    })
}

/// The items of a resource's expansion that answer `ResourceDiscussions::discussion`: the policy's `discuss`,
/// or the read access, `view` or else `update`, that stands for a missing one, and its
/// `moderate_discussion`, or the denial that stands for a missing one.
pub(crate) fn resource_items(policy: &Path, user: &Path) -> TokenStream {
    quote! {
        mod discussion_policy {
            #[derive(Clone, Copy)]
            pub struct UseView;

            #[derive(Clone, Copy)]
            pub struct Denied;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait DiscussionDefaults {
                const discuss: UseView = UseView;
                const moderate_discussion: Denied = Denied;
            }
        }

        impl discussion_policy::DiscussionDefaults for #policy {}

        /// A policy method of the discussion, or what stands for a missing one.
        trait PickDiscussion<M> {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                view: ::laravel::auth::Access,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A, M: 'static> PickDiscussion<(M,)> for A
        where
            A: for<'r> ::laravel::auth::Ability<#user, &'r ResourceModel, M> + 'static,
        {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                view: ::laravel::auth::Access,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = view;
                check_record(self, user, record)
            }
        }

        impl PickDiscussion<discussion_policy::ByDefault> for discussion_policy::UseView {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                view: ::laravel::auth::Access,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = (user, record);
                ::std::boxed::Box::pin(async move { ::core::result::Result::Ok(view) })
            }
        }

        impl PickDiscussion<discussion_policy::ByDefault> for discussion_policy::Denied {
            fn pick<'a>(
                self,
                user: &'a #user,
                record: &'a ResourceModel,
                view: ::laravel::auth::Access,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = (user, record, view);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(::laravel::auth::Access::from(false)) })
            }
        }

        /// What `user` may do in the discussion of `record`, when the policy lets them read it, on its
        /// View page or its edit page: whether they reach the View page, post and moderate. None when it
        /// lets them do neither.
        async fn discussion_access(
            scope: Scope<'_>,
            user: &#user,
            record: &ResourceModel,
        ) -> ::laravel::Result<::core::option::Option<(bool, bool, bool)>> {
            use discussion_policy::DiscussionDefaults as _;
            let mut read = allows(scope, user, record, ::halogen::RecordAbility::View).await?;
            let can_view = read.allowed();
            if !can_view {
                read = allows(scope, user, record, ::halogen::RecordAbility::Update).await?;
            }
            if !read.allowed() {
                return ::core::result::Result::Ok(::core::option::Option::None);
            }
            let can_post = PickDiscussion::pick(#policy::discuss, user, record, read.clone()).await?.allowed();
            let can_moderate = PickDiscussion::pick(#policy::moderate_discussion, user, record, read).await?.allowed();
            ::core::result::Result::Ok(::core::option::Option::Some((can_view, can_post, can_moderate)))
        }
    }
}

/// The methods of a resource's discussions capability, which its records' discussions read.
pub(crate) fn resource_methods(user: &Path) -> TokenStream {
    quote! {
        fn discussion<'a>(
            &'a self,
            user: &'a #user,
            key: ::halogen::discussions::DiscussionKey<'a>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::discussions::RecordDiscussion>> {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let model = match key {
                    ::halogen::discussions::DiscussionKey::Route(key) => {
                        let ::core::result::Result::Ok(route_key) = ::halogen::macro_support::parse_key::<RouteKey>(key) else {
                            return ::core::result::Result::Ok(::core::option::Option::None);
                        };
                        find_by_route_key(user, route_key, scope).await?
                    }
                    ::halogen::discussions::DiscussionKey::Primary(key) => {
                        let meta = <ResourceModel as ::laravel::model::Model>::META;
                        let ::core::result::Result::Ok(key) =
                            ::halogen::macro_support::parse_key::<<ResourceModel as ::laravel::model::Model>::Key>(key)
                        else {
                            return ::core::result::Result::Ok(::core::option::Option::None);
                        };
                        scoped(user, scope).filter(meta.key.eq(key)).first().await?
                    }
                };
                let ::core::option::Option::Some(model) = model else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let ::core::option::Option::Some((can_view, can_post, can_moderate)) =
                    discussion_access(scope, user, &model).await?
                else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                ::core::result::Result::Ok(::core::option::Option::Some(::halogen::discussions::RecordDiscussion {
                    key: ::halogen::activity_log::key_text(&key_value(&model)?),
                    route_key: route_key(&to_json(&model)?)?,
                    title: ::halogen::ResourceIdentity::<#user>::record_title(
                        self,
                        &::halogen::ErasedRecord::new(::halogen::ResourceIdentity::<#user>::slug(self), &model),
                    )?,
                    can_view,
                    can_post,
                    can_moderate,
                }))
            })
        }

        fn existing_keys<'a>(
            &'a self,
            keys: &'a [::std::string::String],
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
            ::std::boxed::Box::pin(async move {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let parsed: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key> = keys
                    .iter()
                    .filter_map(|key| ::halogen::macro_support::parse_key(key).ok())
                    .collect();
                if parsed.is_empty() {
                    return ::core::result::Result::Ok(::std::vec::Vec::new());
                }
                ResourceModel::query()
                    .filter(meta.key.is_in(parsed))
                    .pluck(meta.key)
                    .await?
                    .iter()
                    .map(|key| {
                        ::core::result::Result::Ok(::halogen::activity_log::key_text(&::halogen::macro_support::to_wire(
                            ::halogen::json::to_value(key)?,
                        )))
                    })
                    .collect()
            })
        }
    }
}

/// The `user = User` argument, `crate::models::User` without it, and the user columns that the
/// mention picker searches, `search = [User::name, User::email]`.
fn parse_args(args: TokenStream) -> syn::Result<(Path, Option<Vec<ExprPath>>)> {
    let (mut user, mut search) = (None, None);
    syn::meta::parser(|meta: ParseNestedMeta| {
        if meta.path.is_ident("user") {
            if user.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            user = Some(meta.value()?.parse()?);
        } else if meta.path.is_ident("search") {
            if search.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            let value = meta.value()?;
            let content;
            bracketed!(content in value);
            let columns: Punctuated<ExprPath, Token![,]> = content.parse_terminated(ExprPath::parse, Token![,])?;
            if columns.is_empty() {
                return Err(meta.error("`search` names at least one column of the user, such as `User::name`"));
            }
            search = Some(columns.into_iter().collect());
        } else {
            return Err(meta.error(USAGE));
        }
        Ok(())
    })
    .parse2(args)?;
    Ok((user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)), search))
}

/// The user's key type, which `user_id: Option<..>` holds, after checking that the model has every
/// column of the table.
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

/// `T` of `Option<T>`.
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
            tokens.contains(":: halogen :: discussions :: DiscussionStore < User > for DiscussionMessage"),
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
        assert!(
            error
                .to_string()
                .contains("expected `#[halogen::discussion(user = User)]`"),
            "{error}"
        );
    }

    #[test]
    fn discuss_defaults_to_view_and_moderation_to_nobody() {
        let tokens = resource_items(&syn::parse_quote!(PostPolicy), &syn::parse_quote!(User)).to_string();
        assert!(tokens.contains("const discuss : UseView = UseView ;"), "{tokens}");
        assert!(
            tokens.contains("const moderate_discussion : Denied = Denied ;"),
            "{tokens}"
        );
        assert!(
            tokens.contains("impl discussion_policy :: DiscussionDefaults for PostPolicy { }"),
            "{tokens}"
        );
    }
}
