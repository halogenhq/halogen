use laravel::auth::Authenticatable;
use laravel::testing::TestRequest;
use serde_json::Map;

use crate::accounts::confirmation::{CONFIRMED, Confirmed};
use crate::accounts::marks;

/// Sends a request whose session confirmed it's `user` just now, as the panel's confirm page leaves
/// it, so that an action that
/// [requires a password confirmation](crate::ActionDefinition::requires_password_confirmation) runs:
/// `app.halogen().call_page_action::<SettingsPage, InviteStaff>(input).acting_as(&admin).with_password_confirmed(&admin)`.
///
/// It seeds the session with the framework's `with_session`, at the clock's time, which a test moves
/// past the panel's timeout with `app.travel(..)`.
pub trait ConfirmsPasswords: super::sealed::Sealed + Sized {
    /// Marks the request's session as having confirmed that it's `user` now.
    fn with_password_confirmed<U: Authenticatable>(self, user: &U) -> Self;
}

impl ConfirmsPasswords for TestRequest {
    #[track_caller]
    fn with_password_confirmed<U: Authenticatable>(self, user: &U) -> Self {
        let confirmed = Confirmed::now(user)
            .and_then(|confirmed| Ok(serde_json::to_value(confirmed)?))
            .expect("the confirmation serializes");
        self.with_session(Map::from_iter([(marks::key::<U>(CONFIRMED), confirmed)]))
    }
}
