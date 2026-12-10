use laravel::auth::Authenticatable;
use laravel::testing::TestRequest;
use serde_json::Map;

use crate::auth::confirmation::{CONFIRMED, Confirmed};

/// Sends a request whose session confirmed it's `user` just now, as the panel's confirm page leaves
/// it, so that an action that
/// [requires a password confirmation](crate::ActionDefinition::requires_password_confirmation) runs:
/// `app.halogen().call_page_action::<SettingsPage, InviteStaff>(input).acting_as(&admin).with_password_confirmed(&admin)`.
///
/// It seeds the session with the framework's `with_session`, at the clock's time, which a test moves
/// past the panel's timeout with `app.travel(..)`.
pub trait ConfirmsPasswords: Sized {
    /// Marks the request's session as having confirmed that it's `user` now.
    fn with_password_confirmed<U: Authenticatable>(self, user: &U) -> Self;
}

impl ConfirmsPasswords for TestRequest {
    #[track_caller]
    fn with_password_confirmed<U: Authenticatable>(self, user: &U) -> Self {
        let confirmed = Confirmed {
            user: serde_json::to_value(user.auth_id()).expect("the user's ID serializes"),
            at: laravel::now().timestamp().as_second(),
        };
        let confirmed = serde_json::to_value(confirmed).expect("the confirmation serializes");
        self.with_session(Map::from_iter([(CONFIRMED.to_owned(), confirmed)]))
    }
}
