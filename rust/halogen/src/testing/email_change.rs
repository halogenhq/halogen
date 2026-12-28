use laravel::mail::{Address, MailFake};

use crate::mail::{EmailChangeNotice, EmailChangeVerification};

/// Reads the links of a panel's email change verification from `mail::fake()`, which records the
/// emails that [`request_email_change`](crate::accounts::request_email_change) queues: the link to the new
/// address, and the notice's link to the old one. The change's
/// [`EmailChangeRequested`](crate::events::EmailChangeRequested),
/// [`EmailChanged`](crate::events::EmailChanged) and
/// [`EmailChangeReverted`](crate::events::EmailChangeReverted) go through the event fake, which
/// [`assert_security_event`](super::assert_security_event) reads:
///
/// ```ignore
/// let (mail, events) = (mail::fake(), event::fake());
/// app.halogen().submit::<ProfilePage>(FormData::new().set(Profile::email, "new@example.com")).acting_as(&ann).await;
///
/// app.get(mail.email_change_verification_url("new@example.com")).acting_as(&ann).await.assert_redirect();
/// assert_security_event::<EmailChanged>(&events, |event| event.actor == ann.id);
/// app.get(mail.email_change_revert_url(&ann)).await.assert_redirect();
/// ```
pub trait ReadsEmailChangeLinks: super::sealed::Sealed {
    /// The last link queued to the new address `email`, which makes it the user's.
    ///
    /// # Panics
    ///
    /// When no link was queued to `email`.
    fn email_change_verification_url(&self, email: &str) -> String;

    /// The last revert link queued to `user`'s address, in the notice of a change.
    ///
    /// # Panics
    ///
    /// When no notice was queued to `user`'s address.
    fn email_change_revert_url<U>(&self, user: &U) -> String
    where
        for<'a> &'a U: Into<Address>;
}

impl ReadsEmailChangeLinks for MailFake {
    #[track_caller]
    fn email_change_verification_url(&self, email: &str) -> String {
        self.queued::<EmailChangeVerification>()
            .iter()
            .rev()
            .find(|queued| queued.has_to(email))
            .map(|queued| queued.mailable().url.clone())
            .unwrap_or_else(|| panic!("no email change verification was queued to `{email}`"))
    }

    #[track_caller]
    fn email_change_revert_url<U>(&self, user: &U) -> String
    where
        for<'a> &'a U: Into<Address>,
    {
        let address: Address = user.into();
        self.queued::<EmailChangeNotice>()
            .iter()
            .rev()
            .find(|queued| queued.has_to(address.email()))
            .map(|queued| queued.mailable().url.clone())
            .unwrap_or_else(|| panic!("no email change notice was queued to `{}`", address.email()))
    }
}
