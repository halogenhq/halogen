use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use laravel::auth::Authenticatable;
use laravel::mail::{Address, MailFake};
use laravel::testing::TestRequest;
use serde::Serialize;
use serde_json::Map;

use crate::accounts::multi_factor_authentication::PASSED;
use crate::accounts::{
    AppAuthentication, Challenge, ChallengeInput, HasAppAuthentication, MultiFactorAuthenticationProvider, Prepared,
    marks,
};
use crate::mail::EmailAuthenticationCode;
use crate::resource::BoxFuture;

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

/// Sends a request as a user whose session has passed their multi-factor challenge, as the panel's
/// login and challenge leave it: `app.halogen().index::<PostResource>().acting_as_past_challenge(&editor)`.
///
/// The framework's `acting_as` logs the user in without the panel's login, and so without its
/// challenge, which the panel's logged-in routes then ask a user with a second factor for. This logs
/// the user in with `acting_as` and seeds the session with the framework's `with_session`, so that
/// the request reaches the page. [`TestFormAction`](super::TestFormAction) and
/// [`TestFormState`](super::TestFormState) have the same method.
pub trait PassesMultiFactorChallenges: super::sealed::Sealed + Sized {
    /// Sends the request as `user`, past their challenge.
    fn acting_as_past_challenge<U: Authenticatable>(self, user: &U) -> Self;
}

impl PassesMultiFactorChallenges for TestRequest {
    #[track_caller]
    fn acting_as_past_challenge<U: Authenticatable>(self, user: &U) -> Self {
        let passed = marks::typed(user).expect("the user's ID serializes");
        self.acting_as(user)
            .with_session(Map::from_iter([(PASSED.to_owned(), passed)]))
    }
}

/// Reads the codes of a panel's email authentication from `mail::fake()`, which records the
/// [`EmailAuthenticationCode`]s that the challenge and the profile queue.
pub trait ReadsEmailAuthenticationCodes: super::sealed::Sealed {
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

impl ReadsEmailAuthenticationCodes for MailFake {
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

/// A second factor that sends nothing, for a test of a panel whose host or plugin offers its own
/// provider, such as codes by text message: it accepts one fixed code, `123456` unless
/// [`code`](Self::code) sets another, for the users that [`enable`](Self::enable) turned it on for,
/// and records each challenge that it got ready and each answer that passed. A clone shares what it
/// records, so a test keeps one for its assertions:
///
/// ```ignore
/// let sms = FakeMultiFactorAuthenticationProvider::new("sms");
/// sms.enable(&editor);
/// let panel = admin_panel().multi_factor_authentication(MultiFactorAuthentication::new().provider(sms.clone()));
///
/// // Log in, then answer the challenge with `sms`'s code.
/// sms.assert_prepared_for(&editor);
/// sms.assert_verified_for(&editor);
/// ```
pub struct FakeMultiFactorAuthenticationProvider<U> {
    id: &'static str,
    code: String,
    state: Arc<Mutex<FakeProviderState<U>>>,
}

struct FakeProviderState<U> {
    enabled: Vec<U>,
    prepared: Vec<String>,
    verified: Vec<String>,
}

impl<U> Clone for FakeMultiFactorAuthenticationProvider<U> {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            code: self.code.clone(),
            state: Arc::clone(&self.state),
        }
    }
}

impl<U> std::fmt::Debug for FakeMultiFactorAuthenticationProvider<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("FakeMultiFactorAuthenticationProvider")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl<U: Authenticatable + Clone> FakeMultiFactorAuthenticationProvider<U> {
    /// A provider whose ID is `id`, as `sms`, which no user has turned on.
    pub fn new(id: &'static str) -> Self {
        Self {
            id,
            code: "123456".to_owned(),
            state: Arc::new(Mutex::new(FakeProviderState {
                enabled: Vec::new(),
                prepared: Vec::new(),
                verified: Vec::new(),
            })),
        }
    }

    /// The code that the provider accepts, whose digits the challenge asks for.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = code.into();
        self
    }

    /// Turns the provider on for `user`, whom the challenge then asks for its code.
    pub fn enable(&self, user: &U) {
        let id = user_key(user);
        let mut state = self.state();
        state.enabled.retain(|enabled| user_key(enabled) != id);
        state.enabled.push(user.clone());
    }

    /// Asserts that a challenge of `user`'s got ready on the provider, as a real one would send its
    /// code.
    ///
    /// # Panics
    ///
    /// When none did.
    #[track_caller]
    pub fn assert_prepared_for(&self, user: &U) {
        let id = user_key(user);
        assert!(
            self.state().prepared.contains(&id),
            "the provider `{}` got no challenge of the user {id} ready",
            self.id,
        );
    }

    /// Asserts that `user` passed a challenge with the provider's code.
    ///
    /// # Panics
    ///
    /// When they didn't.
    #[track_caller]
    pub fn assert_verified_for(&self, user: &U) {
        let id = user_key(user);
        assert!(
            self.state().verified.contains(&id),
            "the user {id} passed no challenge of the provider `{}`",
            self.id,
        );
    }

    /// Asserts that the provider got no challenge ready.
    ///
    /// # Panics
    ///
    /// When it got one ready.
    #[track_caller]
    pub fn assert_nothing_prepared(&self) {
        let prepared = self.state().prepared.clone();
        assert!(
            prepared.is_empty(),
            "the provider `{}` got challenges ready for {prepared:?}",
            self.id,
        );
    }

    fn state(&self) -> MutexGuard<'_, FakeProviderState<U>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn user_key<U: Authenticatable>(user: &U) -> String {
    id_key(&user.auth_id())
}

fn id_key(id: &impl Serialize) -> String {
    serde_json::to_string(id).unwrap_or_default()
}

impl<U: Authenticatable + Clone> MultiFactorAuthenticationProvider<U> for FakeMultiFactorAuthenticationProvider<U> {
    fn id(&self) -> &'static str {
        self.id
    }

    fn is_enabled(&self, user: &U) -> bool {
        let id = user_key(user);
        self.state().enabled.iter().any(|enabled| user_key(enabled) == id)
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code {
            length: u8::try_from(self.code.chars().count()).unwrap_or(u8::MAX),
        }
    }

    fn find_user<'a>(&'a self, id: U::Id) -> BoxFuture<'a, Option<U>> {
        let id = id_key(&id);
        let user = self
            .state()
            .enabled
            .iter()
            .find(|enabled| user_key(*enabled) == id)
            .cloned();
        Box::pin(async move { Ok(user) })
    }

    fn prepare<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Prepared> {
        self.state().prepared.push(user_key(challenge.user));
        Box::pin(async { Ok(Prepared::CodeSent) })
    }

    fn verify<'a>(&'a self, challenge: Challenge<'a, U>, answer: &'a str) -> BoxFuture<'a, bool> {
        let passed = answer == self.code;
        if passed {
            self.state().verified.push(user_key(challenge.user));
        }
        Box::pin(async move { Ok(passed) })
    }

    fn disable<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, ()> {
        let id = user_key(user);
        self.state().enabled.retain(|enabled| user_key(enabled) != id);
        Box::pin(async { Ok(()) })
    }
}

#[cfg(test)]
mod tests {
    use laravel::cookie::EncryptCookies;
    use laravel::hash::PasswordHash;
    use laravel::http::MiddlewareGroup;
    use laravel::session::StartSession;
    use laravel::testing::prelude::*;

    use super::*;

    #[derive(Clone)]
    struct User(i64);

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            self.0
        }

        fn auth_password(&self) -> Option<&PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[laravel::test]
    async fn the_fake_provider_accepts_its_code_for_the_users_it_was_turned_on_for() -> laravel::Result<()> {
        let sms = FakeMultiFactorAuthenticationProvider::new("sms").code("2468");
        let observed = sms.clone();
        let (mut ann, bob) = (User(1), User(2));
        sms.enable(&ann);
        assert!(sms.is_enabled(&ann));
        assert!(!sms.is_enabled(&bob));
        assert_eq!(sms.input(), ChallengeInput::Code { length: 4 });
        assert_eq!(sms.find_user(1).await?.map(|user| user.0), Some(1));
        assert!(sms.find_user(2).await?.is_none());
        observed.assert_nothing_prepared();

        let challenge = Challenge::new(&ann, "/admin", "session");
        assert_eq!(sms.prepare(challenge).await?, Prepared::CodeSent);
        observed.assert_prepared_for(&ann);
        assert!(!sms.verify(challenge, "1357").await?);
        assert!(sms.verify(challenge, "2468").await?);
        observed.assert_verified_for(&ann);

        sms.disable(&mut ann).await?;
        assert!(!observed.is_enabled(&ann));
        Ok(())
    }

    #[test]
    #[should_panic(expected = "passed no challenge of the provider `sms`")]
    fn the_fake_provider_fails_the_assertion_of_a_challenge_never_passed() {
        FakeMultiFactorAuthenticationProvider::<User>::new("sms").assert_verified_for(&User(1));
    }

    async fn started() -> laravel::Result<String> {
        Ok("started".to_owned())
    }

    fn create() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_routing(|routing, _| {
                routing.routes(|route| {
                    route.get("/session", started).middleware(
                        MiddlewareGroup::new()
                            .with(EncryptCookies::default())
                            .with(StartSession),
                    );
                });
            })
            .create()
    }

    #[laravel::test(app = create)]
    async fn a_request_past_the_challenge_starts_its_session_with_the_users_passed_challenge(app: Application) {
        app.get("/session")
            .acting_as_past_challenge(&User(7))
            .await
            .assert_ok()
            .assert_session_has(PASSED, marks::typed(&User(7)).unwrap());
    }
}
