//! The emails that the panel sends.

use laravel::mail::Mailable;
use serde::Serialize;

/// The code that passes a panel's email authentication, which
/// [`EmailAuthentication`](crate::auth::EmailAuthentication) queues as the challenge opens and as
/// the user asks for another. Its view is `halogen::mail.email-authentication-code`.
#[derive(Mailable, Serialize)]
#[mail(subject = "Your sign-in code", view = "halogen::mail.email-authentication-code")]
pub struct EmailAuthenticationCode {
    /// The six digits.
    pub code: String,
    /// The minutes until the code expires.
    pub expires_in_minutes: u32,
}
