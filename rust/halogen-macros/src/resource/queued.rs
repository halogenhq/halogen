//! The jobs of a resource's queued actions (P39), and the notification that their batch's callback,
//! and a queued export's, sends to the user who ran them.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

/// The queued actions' jobs, `items`, and `methods`, the `Resource` method that dispatches a run.
pub(super) struct Queued {
    pub(super) items: TokenStream,
    pub(super) methods: TokenStream,
}

/// A notification of a queue batch's callback, sent to a user who receives the panel's database
/// notifications. The panel's export and import ask for them before they dispatch the batch, and a
/// queued action's run checks it, so a user who doesn't receive them never gets here.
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
                    "the panel's user doesn't receive database notifications: add `#[halogen::database_notification]`",
                ))
            }

            async fn send(&self, notification: ::halogen::Notification) -> ::laravel::Result<()> {
                let _ = notification;
                self.can_send()
            }
        }
    }
}

/// A job for each chunk of a run's records, and the batch's callback, which notifies the user who
/// ran the action.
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
            user: &'a #user,
            run: ::halogen::action::QueuedRun,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::queue::BatchId> {
            ::std::boxed::Box::pin(async move {
                (&Notifies(user)).can_send()?;
                let run = match run.kind() {
                    ::halogen::action::QueuedKind::Bulk => self.toolbar_actions.find(run.action())?.plan(run),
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
                    })
                    .await?;
                ::halogen::macro_support::follow_run(user, &run, batch).await?;
                ::core::result::Result::Ok(batch)
            })
        }
    };
    Queued { items, methods }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_is_a_batch_of_the_resources_jobs_that_notifies_its_user() {
        let Queued { items, methods } = queued(&format_ident!("PostResource"), &syn::parse_quote!(User));
        let (items, methods) = (items.to_string(), methods.to_string());
        assert!(items.contains("pub struct PostResourceQueuedRun"), "{items}");
        assert!(items.contains("pub struct PostResourceQueuedRunFinished"), "{items}");
        assert!(methods.contains("fn queue_run"), "{methods}");
        assert!(
            methods.contains(". finally (PostResourceQueuedRunFinished"),
            "{methods}"
        );
        let notify = notify().to_string();
        assert!(notify.contains("impl < T > CannotSend for & Notifies"), "{notify}");
    }
}
