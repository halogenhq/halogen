use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

pub(super) struct Queued {
    pub(super) items: TokenStream,
    pub(super) methods: TokenStream,
}

// The panel checks it before it dispatches, so a user who doesn't receive them never gets here.
pub(super) fn notify() -> TokenStream {
    quote! {
        struct Notifies<'a, T>(&'a T);

        trait Sends {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()>;
        }

        impl<T: ::laravel::notification::Receives<::halogen::Database> + Sync> Sends for Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Ok(())
            }

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()> {
                notification.send_to_database(self.0).await
            }
        }

        trait CannotSend {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()>;
        }

        impl<T> CannotSend for &Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Err(::laravel::Error::msg(
                    "the panel's user doesn't receive database notifications: derive `halogen::DatabaseNotificationStore` on the notification's model",
                ))
            }

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()> {
                let _ = notification;
                self.can_send()
            }
        }
    }
}

pub(super) fn queued(resource: &Ident, user: &syn::Path) -> Queued {
    let queued_job = format_ident!("{resource}QueuedRun");
    let queued_finished = format_ident!("{resource}QueuedRunFinished");
    let items = quote! {
        impl ::halogen::action::QueuedActions for #resource {
            type Job = #queued_job;
            type Finished = #queued_finished;
        }

        /// A job of a queued action's run, on one chunk of its records.
        #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
        pub struct #queued_job {
            user: #user,
            run: ::halogen::action::QueuedRun,
            chunk: u64,
        }

        #[::laravel::queue::job]
        impl #queued_job {
            async fn handle(self) -> ::laravel::Result<()> {
                ::halogen::macro_support::run_chunk(&self.user, &self.run, self.chunk).await
            }
        }

        /// The callback of a queued action's batch, which notifies the user who ran the action of
        /// what it did, once every job has run or the run was cancelled.
        #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
        pub struct #queued_finished {
            user: #user,
            run: ::halogen::action::QueuedRun,
        }

        #[::laravel::queue::callback]
        impl #queued_finished {
            async fn finally(self, batch: &::laravel::queue::Batch) -> ::laravel::Result<()> {
                let notification = ::halogen::macro_support::finish_run(&self.user, &self.run, batch).await?;
                (&Notifies(&self.user)).send(notification).await
            }
        }
    };
    let methods = quote! {
        fn queue_run<'a>(
            &'a self,
            resource: ::halogen::macro_support::Declared<'a, #user>,
            user: &'a #user,
            run: ::halogen::action::QueuedRun,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::queue::BatchId> {
            ::std::boxed::Box::pin(async move {
                (&Notifies(user)).can_send()?;
                let run = match run.kind() {
                    ::halogen::action::QueuedKind::Bulk => resource.toolbar_actions.find(run.action())?.plan(run),
                    ::halogen::action::QueuedKind::Record { .. } => run,
                };
                let jobs: ::std::vec::Vec<#queued_job> = (0..run.chunks())
                    .map(|chunk| #queued_job {
                        user: ::core::clone::Clone::clone(user),
                        run: run.chunk(chunk),
                        chunk,
                    })
                    .collect();
                // A job that fails leaves the others to run: the notification counts its records
                // as not run.
                let batch = ::laravel::queue::batch(jobs)
                    .name(run.batch_name())
                    .allow_failures()
                    .finally(#queued_finished {
                        user: ::core::clone::Clone::clone(user),
                        run: ::core::clone::Clone::clone(&run),
                    });
                let batch = ::halogen::macro_support::enqueue(batch).await?;
                ::halogen::macro_support::follow_run(user, &run, batch).await?;
                ::core::result::Result::Ok(batch)
            })
        }
    };
    Queued { items, methods }
}
