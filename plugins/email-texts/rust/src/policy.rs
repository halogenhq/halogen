use halogen::PanelUser;
use laravel::auth::Access;
use laravel::lang;

/// What the plugin asks of the application's user, as `impl EmailTextsUser for User`. Under a tenant, answer for the
/// tenant that the request is in.
pub trait EmailTextsUser: PanelUser {
    /// Whether the user reads the emails' texts, with a preview of each.
    fn can_view_email_texts(&self) -> bool;

    /// Whether the user changes a text and resets it to the default. One who doesn't read the texts changes none.
    fn can_manage_email_texts(&self) -> bool;

    /// Whether the user sends a test of an email, to any address. Those who change the texts do by default.
    fn can_send_test_emails(&self) -> bool {
        self.can_manage_email_texts()
    }

    /// The address that a test is offered to go to, such as the user's own.
    fn test_email_address(&self) -> Option<String> {
        None
    }
}

/// Who reads the texts, changes them and sends a test, as [`EmailTextsUser`] answers.
pub struct EmailTextsPolicy;

impl EmailTextsPolicy {
    /// Opens the page of an email.
    pub fn view_any<U: EmailTextsUser>(user: &U) -> Access {
        if user.can_view_email_texts() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't see the emails' texts."))
        }
    }

    /// Opens the text of a language.
    pub fn view<U: EmailTextsUser, R>(user: &U, _record: &R) -> Access {
        Self::view_any(user)
    }

    /// The panel's languages come from the application's code.
    pub fn create<U: EmailTextsUser>(_user: &U) -> bool {
        false
    }

    /// Changes a text, or resets it to the default.
    pub fn update<U: EmailTextsUser, R>(user: &U, _record: &R) -> Access {
        if !user.can_view_email_texts() {
            Self::view_any(user)
        } else if user.can_manage_email_texts() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't change the emails' texts."))
        }
    }

    /// A text is reset to the default, never deleted.
    pub fn delete<U: EmailTextsUser, R>(_user: &U, _record: &R) -> bool {
        false
    }

    /// Sends a test.
    pub fn send_test<U: EmailTextsUser, R>(user: &U, _record: &R) -> Access {
        if !user.can_view_email_texts() {
            Self::view_any(user)
        } else if user.can_send_test_emails() {
            Access::allow()
        } else {
            Access::deny(lang::get!("You can't send a test email."))
        }
    }
}
