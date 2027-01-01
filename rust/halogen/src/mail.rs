//! The emails that the panel sends, each in the language that its reader prefers, or else the panel's. Their words are the
//! messages under `mail.`, which [`Panel::translations`](crate::Panel::translations) and the application's `lang` files
//! reword.

use std::fmt::Display;
use std::sync::Arc;

use laravel::auth::Authenticatable;
use laravel::mail::{Address, Mailable};
use serde::Serialize;

use crate::i18n::{self, Translator};

/// The code that passes a panel's email authentication, which
/// [`EmailAuthentication`](crate::accounts::EmailAuthentication) queues as the challenge opens and as
/// the user asks for another. Its view is `halogen::mail.email-authentication-code`.
#[derive(Debug, Mailable, Serialize)]
#[mail(subject = Self::subject, view = "halogen::mail.email-authentication-code")]
pub struct EmailAuthenticationCode {
    /// The six digits.
    pub code: String,
    /// The minutes until the code expires.
    pub expires_in_minutes: u32,
    pub(crate) words: Words,
}

/// The link that makes a new email address the user's, which
/// [`request_email_change`](crate::accounts::request_email_change) queues to that address. Its view is
/// `halogen::mail.email-change-verification`.
#[derive(Debug, Mailable, Serialize)]
#[mail(subject = Self::subject, view = "halogen::mail.email-change-verification")]
pub struct EmailChangeVerification {
    /// The signed link.
    pub url: String,
    /// The new address.
    pub email: String,
    /// The minutes until the link expires.
    pub expires_in_minutes: i64,
    pub(crate) words: Words,
}

/// The notice to the old address that a change of the user's email address was asked for, with the
/// signed link that reverts it, which [`request_email_change`](crate::accounts::request_email_change)
/// queues. Its view is `halogen::mail.email-change-notice`.
#[derive(Debug, Mailable, Serialize)]
#[mail(subject = Self::subject, view = "halogen::mail.email-change-notice")]
pub struct EmailChangeNotice {
    /// The signed link that reverts the change.
    pub url: String,
    /// The new address.
    pub email: String,
    /// The hours until the link expires.
    pub expires_in_hours: i64,
    pub(crate) words: Words,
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
    pub(crate) reason: String,
    pub(crate) turn_off: String,
    pub(crate) profile: Option<String>,
    pub(crate) link_hint: String,
}

/// What an account's email says around its code or its link.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Words {
    subject: String,
    intro: String,
    action: String,
    expiry: String,
    unexpected: String,
    link_hint: String,
}

impl EmailAuthenticationCode {
    pub(crate) fn new(reader: &Reader, code: String, expires_in_minutes: u32) -> Self {
        let words = Words {
            subject: reader.text("mail.sign_in_code.subject", &[]),
            intro: reader.text("mail.sign_in_code.intro", &[]),
            expiry: reader.expiry("mail.sign_in_code.expiry", expires_in_minutes.into()),
            unexpected: reader.text("mail.sign_in_code.unexpected", &[]),
            ..Words::default()
        };
        Self {
            code,
            expires_in_minutes,
            words,
        }
    }

    fn subject(&self) -> String {
        self.words.subject.clone()
    }
}

impl EmailChangeVerification {
    pub(crate) fn new(reader: &Reader, url: String, email: String, expires_in_minutes: i64) -> Self {
        let words = Words {
            subject: reader.text("mail.email_change.subject", &[]),
            intro: reader.text("mail.email_change.intro", &[("email", &email)]),
            action: reader.text("mail.email_change.action", &[]),
            expiry: reader.expiry("mail.email_change.expiry", expires_in_minutes.unsigned_abs()),
            unexpected: reader.text("mail.email_change.unexpected", &[]),
            link_hint: reader.text("mail.link", &[]),
        };
        Self {
            url,
            email,
            expires_in_minutes,
            words,
        }
    }

    fn subject(&self) -> String {
        self.words.subject.clone()
    }
}

impl EmailChangeNotice {
    pub(crate) fn new(reader: &Reader, url: String, email: String, expires_in_hours: i64) -> Self {
        let words = Words {
            subject: reader.text("mail.email_change_notice.subject", &[]),
            intro: reader.text("mail.email_change_notice.intro", &[("email", &email)]),
            action: reader.text("mail.email_change_notice.action", &[]),
            expiry: reader.expiry("mail.email_change_notice.expiry", expires_in_hours.unsigned_abs()),
            unexpected: reader.text("mail.email_change_notice.unexpected", &[]),
            link_hint: reader.text("mail.link", &[]),
        };
        Self {
            url,
            email,
            expires_in_hours,
            words,
        }
    }

    fn subject(&self) -> String {
        self.words.subject.clone()
    }
}

/// Whom an email goes to: the language that they read it in, and the messages of the panel that sends it.
pub(crate) struct Reader {
    pub(crate) locale: String,
    translator: Arc<Translator>,
}

impl Reader {
    /// `user`, whose request asked for the email.
    pub(crate) async fn of<U: Authenticatable>(user: &U) -> laravel::Result<Self>
    where
        for<'a> &'a U: Into<Address>,
    {
        let address: Address = user.into();
        let preferred = address.locale().map(str::to_owned);
        Ok(Self {
            locale: crate::notification::recipient_locale(user, preferred).await,
            translator: crate::panel::translator().await?,
        })
    }

    pub(crate) fn new(locale: String, translator: Arc<Translator>) -> Self {
        Self { locale, translator }
    }

    /// The message of `key`, whose `:app` is the application's name.
    pub(crate) fn text(&self, key: &str, replacements: &[(&str, &dyn Display)]) -> String {
        let app = laravel::config().app.name.clone();
        let replacements: Vec<_> = replacements
            .iter()
            .copied()
            .chain([("app", &app as &dyn Display)])
            .collect();
        i18n::replace(&self.translator.message(&self.locale, key), &replacements)
    }

    fn expiry(&self, key: &str, count: u64) -> String {
        i18n::replace(
            &self.translator.plural_message(&self.locale, key, count),
            &[("count", &count)],
        )
    }
}
