use proc_macro2::TokenStream;
use quote::quote;

// What an export's and an import's jobs notify their user through. The panel checks it before it
// dispatches, so a user who doesn't receive them never gets here.
pub(super) fn notify() -> TokenStream {
    quote! {
        struct Notifies<'a, T>(&'a T);

        trait Sends {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(
                &self,
                run: ::halogen::macro_support::FollowedRun,
                notification: ::halogen::Notification,
            ) -> ::laravel::Result<()>;
        }

        impl<T: ::laravel::notification::Receives<::halogen::Database> + ::halogen::PanelUser + Sync> Sends for Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Ok(())
            }

            async fn send(
                &self,
                run: ::halogen::macro_support::FollowedRun,
                notification: ::halogen::Notification,
            ) -> ::laravel::Result<()> {
                ::halogen::macro_support::end_run(self.0, run, notification).await
            }
        }

        trait CannotSend {
            fn can_send(&self) -> ::laravel::Result<()>;

            async fn send(
                &self,
                run: ::halogen::macro_support::FollowedRun,
                notification: ::halogen::Notification,
            ) -> ::laravel::Result<()>;
        }

        impl<T> CannotSend for &Notifies<'_, T> {
            fn can_send(&self) -> ::laravel::Result<()> {
                ::core::result::Result::Err(::laravel::Error::msg(
                    "the panel's user doesn't receive database notifications: derive `halogen::DatabaseNotificationStore` on the notification's model",
                ))
            }

            async fn send(
                &self,
                run: ::halogen::macro_support::FollowedRun,
                notification: ::halogen::Notification,
            ) -> ::laravel::Result<()> {
                let _ = (run, notification);
                self.can_send()
            }
        }
    }
}
