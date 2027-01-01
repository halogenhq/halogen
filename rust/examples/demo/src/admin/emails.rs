//! The magazine's side of the Email texts plugin (`halogen-email-texts`): the email that confirms a reader's address,
//! which the audience team words for each title in both languages of the newsletter.

use halogen_email_texts::{EmailTexts, EmailTextsUser};

use crate::admin::navigation::Desk;
use crate::mail::ConfirmSubscription;
use crate::models::User;

/// The community team, who keep the subscribers, word the emails they get.
impl EmailTextsUser for User {
    fn can_view_email_texts(&self) -> bool {
        self.role.can_moderate()
    }

    fn can_manage_email_texts(&self) -> bool {
        self.role.can_moderate()
    }

    fn test_email_address(&self) -> Option<String> {
        Some(self.email.clone())
    }
}

/// The email's page closes the Audience desk, and each title has a text of its own.
pub fn emails() -> EmailTexts<User> {
    EmailTexts::default()
        .email::<ConfirmSubscription>()
        .locale("en", "English")
        .locale("vi", "Tiếng Việt")
        .tenant_texts()
        .navigation_group(Desk::Audience)
}
