use laravel::auth::Authenticatable;
use laravel::mail::{Address, MailFake};
use laravel::testing::TestRequest;
use serde_json::Map;

use super::{TestFormAction, TestFormState};
use crate::auth::multi_factor_authentication::PASSED;
use crate::auth::{AppAuthentication, HasAppAuthentication};
use crate::mail::EmailAuthenticationCode;

/// The code that `user`'s authenticator app shows at [`laravel::now`], from the secret in their row,
/// which the challenge, the set-up and the management of app authentication take. A test moves it
/// with `app.travel(..)`, as the app's clock moves it:
///
/// ```ignore
/// app.post("/admin/multi-factor-authentication/challenge")
///     .with_cookies_from(&login)
///     .json(json!({ "provider": "app", "code": app_authentication_code(&editor) }))
///     .await
///     .assert_redirect_to("/admin");
/// ```
///
/// # Panics
///
/// When `user` has no app authentication, or its secret isn't base32.
#[track_caller]
pub fn app_authentication_code<U: HasAppAuthentication>(user: &U) -> String {
    let secret = user
        .app_authentication_secret()
        .expect("the user has no app authentication: set its secret up first");
    AppAuthentication::<U>::code_at(secret, laravel::now().timestamp())
        .unwrap_or_else(|error| panic!("the user's app authentication secret isn't base32: {error}"))
}

/// Sends a request whose session has passed a user's multi-factor challenge, as the panel's challenge
/// leaves it: `app.halogen().index::<PostResource>().acting_as(&editor).with_multi_factor_challenge_passed(&editor)`.
///
/// The framework's `acting_as` logs the user in without the panel's login, and so without its
/// challenge, which the panel's logged-in routes then ask a user with a second factor for. This seeds
/// the session with the framework's `with_session`, so that the request reaches the page.
pub trait PassesMultiFactorChallenges: Sized {
    /// Marks the request's session as having passed `user`'s challenge.
    fn with_multi_factor_challenge_passed<U: Authenticatable>(self, user: &U) -> Self;
}

impl PassesMultiFactorChallenges for TestRequest {
    #[track_caller]
    fn with_multi_factor_challenge_passed<U: Authenticatable>(self, user: &U) -> Self {
        let id = serde_json::to_value(user.auth_id()).expect("the user's ID serializes");
        self.with_session(Map::from_iter([(PASSED.to_owned(), id)]))
    }
}

impl<M> PassesMultiFactorChallenges for TestFormAction<M> {
    fn with_multi_factor_challenge_passed<U: Authenticatable>(mut self, user: &U) -> Self {
        self.request = self.request.with_multi_factor_challenge_passed(user);
        self
    }
}

impl<M> PassesMultiFactorChallenges for TestFormState<M> {
    fn with_multi_factor_challenge_passed<U: Authenticatable>(mut self, user: &U) -> Self {
        self.request = self.request.with_multi_factor_challenge_passed(user);
        self
    }
}

/// Reads the codes of a panel's email authentication from `mail::fake()`, which records the
/// [`EmailAuthenticationCode`]s that the challenge and the profile queue.
pub trait EmailAuthenticationCodes {
    /// The last code queued to `user`, which replaced any before it, as the challenge's code field
    /// takes it.
    ///
    /// # Panics
    ///
    /// When no code was queued to `user`'s address.
    fn email_authentication_code<U>(&self, user: &U) -> String
    where
        for<'a> &'a U: Into<Address>;
}

impl EmailAuthenticationCodes for MailFake {
    #[track_caller]
    fn email_authentication_code<U>(&self, user: &U) -> String
    where
        for<'a> &'a U: Into<Address>,
    {
        let address: Address = user.into();
        self.queued::<EmailAuthenticationCode>()
            .iter()
            .rev()
            .find(|queued| queued.has_to(address.email()))
            .map(|queued| queued.mailable().code.clone())
            .unwrap_or_else(|| panic!("no email authentication code was queued to `{}`", address.email()))
    }
}
