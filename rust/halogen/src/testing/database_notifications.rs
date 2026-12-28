use laravel::notification::{NotificationFake, NotifiedBy};

use crate::{Database, schema};

/// Assertions on the [`Database`] notifications that laravel-rust's notification fake recorded:
///
/// ```ignore
/// use halogen::testing::prelude::*;
/// use laravel::notification;
///
/// let notifications = notification::fake();
/// app.halogen().call_action::<PostResource, Publish>(post.id, input).acting_as(&ann).await;
/// notifications
///     .assert_database_notification_sent::<Notification>(&ann, |notification| notification.title == "Published")
///     .assert_database_notification_not_sent::<Notification>(&bob);
/// ```
///
/// `T` is the notification's type: [`Notification`](crate::Notification) for one sent with
/// `send_to_database`, or the host's own for one that adds the panel to its channels with
/// `#[via(halogen::Database)]`. Each assertion sees a notification sent at once as one queued.
pub trait AssertsDatabaseNotifications: super::sealed::Sealed {
    /// Assert that a `T` stored a notification that `matches` in `user`'s notifications.
    ///
    /// # Panics
    ///
    /// Panics when none did, listing the notifications that the fake recorded.
    fn assert_database_notification_sent<T: Send + Sync + 'static>(
        &self,
        user: &impl NotifiedBy<T>,
        matches: impl Fn(&schema::Notification) -> bool,
    ) -> &Self;

    /// Assert that no `T` reached `user`, so that none is in their notifications.
    ///
    /// # Panics
    ///
    /// Panics when one did, listing the notifications that the fake recorded.
    fn assert_database_notification_not_sent<T: Send + Sync + 'static>(&self, user: &impl NotifiedBy<T>) -> &Self;
}

impl AssertsDatabaseNotifications for NotificationFake {
    #[track_caller]
    fn assert_database_notification_sent<T: Send + Sync + 'static>(
        &self,
        user: &impl NotifiedBy<T>,
        matches: impl Fn(&schema::Notification) -> bool,
    ) -> &Self {
        self.assert_sent_to_where::<T>(user, |sent| sent.message::<Database>().is_some_and(&matches))
    }

    #[track_caller]
    fn assert_database_notification_not_sent<T: Send + Sync + 'static>(&self, user: &impl NotifiedBy<T>) -> &Self {
        self.assert_not_sent_to::<T>(user)
    }
}
