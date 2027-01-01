use darling::FromDeriveInput;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{DeriveInput, Fields, ItemStruct, Type};

const COLUMNS: [&str; 5] = ["id", "user_id", "data", "read_at", "created_at"];

#[derive(FromDeriveInput)]
#[darling(attributes(database_notification), supports(struct_named))]
struct Args {
    #[darling(flatten)]
    user: crate::args::UserArg,
}

pub(crate) fn expand(item: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(item.clone())?;
    let user = Args::from_derive_input(&input)?.user.user();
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

    let queued_job = format_ident!("{ident}QueuedRun");
    let queued_finished = format_ident!("{ident}QueuedRunFinished");
    let queued_finish = format_ident!("{ident}QueuedRunFinish");
    // Panels of different users need jobs of their own, and the name has to be a literal, without the module's path.
    let job_name = |job: &str| {
        let user = quote!(#user).to_string().replace(' ', "");
        format!("halogen.actions.{job}:{user}:{ident}")
    };
    let (run_name, finished_name, finish_name) = (
        job_name("queued"),
        job_name("queued.finished"),
        job_name("queued.finish"),
    );

    let forget_user = crate::forget::forget_user(&user, &[crate::forget::delete(ident)]);

    Ok(quote! {
        impl ::halogen::action::QueuedActions for #ident {
            type Job = #queued_job;
            type Finished = #queued_finished;
            type Finish = #queued_finish;
        }

        /// A job of a queued action's run: one chunk of its records, or the whole run of an action
        /// on no record, as its user, whom the queue reads again by their key.
        #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
        pub struct #queued_job {
            user: #user,
            run: ::halogen::action::QueuedRun,
            chunk: u64,
        }

        // Run once, since a second try would run a chunk's records again.
        #[::laravel::queue::job(
            name = #run_name,
            tries = 1,
            timeout = ::halogen::macro_support::QUEUED_RUN_TIMEOUT,
        )]
        impl #queued_job {
            async fn handle(self) -> ::laravel::Result<()> {
                ::halogen::macro_support::run_chunk(&self.user, &self.run, self.chunk).await
            }
        }

        /// The callback of a queued action's batch, once every job has run or the run was cancelled. It
        /// runs once and its error is only logged, so it queues the job that the queue tries again.
        #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
        pub struct #queued_finished {
            user: #user,
            run: ::halogen::action::QueuedRun,
        }

        #[::laravel::queue::callback(name = #finished_name)]
        impl #queued_finished {
            async fn finally(self, batch: &::laravel::queue::Batch) -> ::laravel::Result<()> {
                let finish = #queued_finish {
                    user: self.user,
                    run: self.run,
                    progress: batch.progress(),
                    is_cancelled: batch.is_cancelled(),
                };
                ::halogen::macro_support::enqueue(::laravel::queue::dispatch(finish)).await?;
                ::core::result::Result::Ok(())
            }
        }

        /// The last job of a queued action's run, which notifies the user who ran the action of what
        /// it did.
        #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
        pub struct #queued_finish {
            user: #user,
            run: ::halogen::action::QueuedRun,
            progress: u8,
            is_cancelled: bool,
        }

        #[::laravel::queue::job(
            name = #finish_name,
            tries = 3,
            backoff = ::halogen::macro_support::RETRY_AFTER,
        )]
        impl #queued_finish {
            async fn handle(self) -> ::laravel::Result<()> {
                ::halogen::macro_support::finish_run(&self.user, &self.run, self.progress, self.is_cancelled).await
            }
        }

        impl ::halogen::store::DatabaseNotificationStore<#user> for #ident {
            async fn store(
                user: ::halogen::NotifiableKey,
                notification: ::halogen::schema::Notification,
            ) -> ::laravel::Result<()> {
                let user_id: #user_key = user.decode()?;
                let data = ::laravel::db::Json(notification);
                ::laravel::model::create!(#ident { user_id, data }).await?;
                ::core::result::Result::Ok(())
            }

            async fn queue_run(
                user: &#user,
                run: ::halogen::action::QueuedRun,
            ) -> ::laravel::Result<::laravel::queue::BatchId> {
                let jobs: ::std::vec::Vec<#queued_job> = (0..run.chunks())
                    .map(|chunk| #queued_job {
                        user: ::core::clone::Clone::clone(user),
                        run: run.chunk(chunk),
                        chunk,
                    })
                    .collect();
                // A job that fails leaves the others to run: the notification counts its records as not run.
                let batch = ::laravel::queue::batch(jobs)
                    .name(run.batch_name())
                    .allow_failures()
                    .finally(#queued_finished {
                        user: ::core::clone::Clone::clone(user),
                        run: ::core::clone::Clone::clone(&run),
                    });
                let batch = match run.queue() {
                    ::core::option::Option::Some(queue) => batch.on_queue(queue),
                    ::core::option::Option::None => batch,
                };
                ::halogen::macro_support::enqueue(batch).await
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

            #forget_user

            async fn clear(user: &#user) -> ::laravel::Result<()> {
                #mine.delete().await?;
                ::core::result::Result::Ok(())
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

    fn expand(args: TokenStream, model: TokenStream) -> syn::Result<TokenStream> {
        super::expand(quote!(#[database_notification(#args)] #model))
    }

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
            tokens.contains(":: halogen :: store :: DatabaseNotificationStore < User > for DatabaseNotification"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 = user . decode () ?"), "{tokens}");
        assert!(
            tokens.contains(":: laravel :: notification :: Receives < :: halogen :: Database > for User"),
            "{tokens}"
        );
        assert!(
            tokens.contains("pub struct DatabaseNotificationQueuedRun { user : User"),
            "{tokens}"
        );
        assert!(
            tokens.contains("pub struct DatabaseNotificationQueuedRunFinished { user : User"),
            "{tokens}"
        );
        assert!(
            tokens.contains("pub struct DatabaseNotificationQueuedRunFinish { user : User"),
            "{tokens}"
        );
        assert!(
            tokens.contains(":: halogen :: action :: QueuedActions for DatabaseNotification"),
            "`halogen::testing` finds a run's jobs through it: {tokens}"
        );
        for job in ["queued", "queued.finished", "queued.finish"] {
            let name = format!("name = \"halogen.actions.{job}:User:DatabaseNotification\"");
            assert!(tokens.contains(&name), "{name} names no job: {tokens}");
        }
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
                pub struct DatabaseNotification {
                    pub id: Ulid,
                }
            ),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "Unknown field: `model`. Available values: `user`");
    }
}
