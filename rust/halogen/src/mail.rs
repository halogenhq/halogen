//! The emails that the panel sends.

use laravel::mail::Mailable;
use serde::Serialize;

/// The code that passes a panel's email authentication, which
/// [`EmailAuthentication`](crate::accounts::EmailAuthentication) queues as the challenge opens and as
/// the user asks for another. Its view is `halogen::mail.email-authentication-code`.
#[derive(Debug, Mailable, Serialize)]
#[mail(subject = "Your sign-in code", view = "halogen::mail.email-authentication-code")]
pub struct EmailAuthenticationCode {
    /// The six digits.
    pub code: String,
    /// The minutes until the code expires.
    pub expires_in_minutes: u32,
}

/// The link that makes a new email address the user's, which
/// [`request_email_change`](crate::accounts::request_email_change) queues to that address. Its view is
/// `halogen::mail.email-change-verification`.
#[derive(Mailable, Serialize)]
#[mail(
    subject = "Verify your new email address",
    view = "halogen::mail.email-change-verification"
)]
#[derive(Debug)]
pub struct EmailChangeVerification {
    /// The signed link.
    pub url: String,
    /// The new address.
    pub email: String,
    /// The minutes until the link expires.
    pub expires_in_minutes: i64,
}

/// The notice to the old address that a change of the user's email address was asked for, with the
/// signed link that reverts it, which [`request_email_change`](crate::accounts::request_email_change)
/// queues. Its view is `halogen::mail.email-change-notice`.
#[derive(Mailable, Serialize)]
#[mail(
    subject = "Your email address is changing",
    view = "halogen::mail.email-change-notice"
)]
#[derive(Debug)]
pub struct EmailChangeNotice {
    /// The signed link that reverts the change.
    pub url: String,
    /// The new address.
    pub email: String,
    /// The hours until the link expires.
    pub expires_in_hours: i64,
}

/// A discussion's notification by email, which a panel with
/// [`discussion_mail`](crate::Panel::discussion_mail) sends to a user from a
/// [`SendDiscussionEmail`](crate::discussions::SendDiscussionEmail), once that job has checked that
/// they may still read the discussion. Its view is `halogen::mail.discussion-notification`.
#[derive(Debug, Mailable, Serialize)]
#[mail(subject = "{title}", view = "halogen::mail.discussion-notification")]
pub struct DiscussionEmail {
    /// What happened, as the notification's title says it: who mentioned the user or replied, and
    /// where.
    pub title: String,
    /// The start of the message.
    pub excerpt: Option<String>,
    /// The label of the link to the discussion.
    pub action: String,
    /// The page that the user reaches the discussion on.
    pub url: String,
}
