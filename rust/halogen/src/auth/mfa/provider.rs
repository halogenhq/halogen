//! What every second factor is to the panel: a [`MultiFactorAuthenticationProvider`], which the
//! challenge after the password and the profile's management dispatch over by its [`id`].
//!
//! The trait is shaped by its three implementations: [`AppAuthentication`], whose codes come from
//! an authenticator app, [`EmailAuthentication`], whose codes the panel mails as the challenge opens,
//! and `PasskeyAuthentication`, which answers with a WebAuthn ceremony rather than a code.
//!
//! [`id`]: MultiFactorAuthenticationProvider::id
//! [`AppAuthentication`]: crate::auth::AppAuthentication
//! [`EmailAuthentication`]: crate::auth::EmailAuthentication

use laravel::auth::Authenticatable;
use laravel::rate_limit::{self, Limit, TooManyAttempts};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::action::{MenuAction, UserMenuAction};
use crate::http::PanelUser;
use crate::i18n::Label;
use crate::resource::BoxFuture;

/// Attempts at a challenge's answer, per user and panel, as Filament's
/// `MultiFactorChallenge::$maxRateLimiterAttempts` (`MultiFactorChallenge.php:20`). Every attempt
/// counts, before its answer is checked.
const CHALLENGE_LIMIT: Limit = Limit::per_minute(5);

/// A boxed [`MultiFactorAuthenticationProvider`], as a panel holds each of its providers.
pub type BoxMultiFactorAuthenticationProvider<U> = Box<dyn MultiFactorAuthenticationProvider<U>>;

/// A second factor of a panel's login: an authenticator app, codes by email, a passkey, or a host's
/// own, such as codes by text message.
///
/// The panel asks every provider that [`is_enabled`](Self::is_enabled) for the user once the password
/// passed, offers a choice when more than one is, and logs the user in only once one accepted its
/// answer. Before an answer is checked, the attempt counts against the challenge's limit of five a
/// minute per user, whatever the provider.
///
/// A provider keeps what an answer is checked against server-side, scoped to the user, and for what
/// it sends to one browser, such as an emailed code or a passkey ceremony, to the session too
/// ([`Challenge`]). An answer passes once: a code or a ceremony that passed is spent.
pub trait MultiFactorAuthenticationProvider<U: Authenticatable>: Send + Sync + 'static {
    /// The provider's name among the panel's providers, which the challenge's `provider` names, as
    /// `app`, `email` or `passkey`.
    fn id(&self) -> &'static str;

    /// What the choice between providers calls this one. The built-in providers have none, and the
    /// panel words them from its catalog, under `auth.multi_factor.{id}.label`; a host's provider
    /// returns its own.
    fn label(&self) -> Option<Label> {
        None
    }

    /// Whether the user has turned this factor on, so that the challenge asks for it.
    fn is_enabled(&self, user: &U) -> bool;

    /// What the user answers the challenge with.
    fn input(&self) -> ChallengeInput;

    /// The user whose ID the challenge holds, read again from the database, as no user is logged in
    /// yet while it runs.
    fn find_user<'a>(&'a self, id: U::Id) -> BoxFuture<'a, Option<U>>;

    /// Gets the challenge ready as it opens on this provider, or as the user asks for a new code:
    /// the email provider sends a code, and the passkey provider starts a ceremony.
    fn prepare<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Prepared>;

    /// Whether `answer` passes the challenge, which spends it.
    fn verify<'a>(&'a self, challenge: Challenge<'a, U>, answer: &'a str) -> BoxFuture<'a, bool>;

    /// Turns the factor off for the user, with everything that it stored, as the user's own
    /// "Disable" does, or an admin's reset for someone who lost their device.
    fn disable<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, ()>;

    /// The actions that manage the factor on the user's profile and on the set-up page, as Filament's
    /// `getManagementSchemaComponents`: setting it up, which verifies a code before it saves the
    /// factor, and turning it off. None unless the provider adds them; the built-in providers have
    /// management of their own.
    ///
    /// ```ignore
    /// fn actions(&self, actions: ProviderActions<User>) -> ProviderActions<User> {
    ///     actions.add::<SetUpSmsAuthentication>().add::<DisableSmsAuthentication>()
    /// }
    /// ```
    fn actions(&self, actions: ProviderActions<U>) -> ProviderActions<U> {
        actions
    }
}

/// The actions that manage a [`MultiFactorAuthenticationProvider`] for the logged-in user, which its
/// [`actions`](MultiFactorAuthenticationProvider::actions) adds, in the order they show.
///
/// Each is a [`UserMenuAction`], which runs for the logged-in user on no record: its `authorize`
/// decides whether the user sees it, so that a set-up shows while the factor is off and turning it
/// off while it is on, and its `handle` saves the factor once its modal's code is right. A request
/// that runs an action that `authorize` denies gets a `403`.
pub struct ProviderActions<U> {
    pub(crate) actions: Vec<MenuAction<U>>,
}

impl<U: PanelUser> std::fmt::Debug for ProviderActions<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_list()
            .entries(self.actions.iter().map(MenuAction::name))
            .finish()
    }
}

impl<U> ProviderActions<U> {
    pub(crate) fn new() -> Self {
        Self { actions: Vec::new() }
    }
}

impl<U: PanelUser> ProviderActions<U> {
    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When `A` takes a built-in action's name, or its modal can't be submitted, as the user menu
    /// refuses it.
    #[must_use]
    pub fn add<A: UserMenuAction<U>>(mut self) -> Self {
        self.actions.push(MenuAction::new::<A>());
        self
    }
}

/// The user who meets a challenge, with what scopes the challenge's state to their attempt.
#[derive(Debug)]
pub struct Challenge<'a, U> {
    /// The user, whose password passed.
    pub user: &'a U,
    /// The panel's path, such as `/admin`, so that a panel's state never passes another's challenge.
    pub panel: &'a str,
    /// The session's ID, so that what one browser received, such as an emailed code, never passes
    /// another browser's challenge.
    pub session: &'a str,
}

impl<U> Clone for Challenge<'_, U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for Challenge<'_, U> {}

impl<'a, U> Challenge<'a, U> {
    /// The challenge of `user` on the panel at `panel`, in the session `session`.
    pub fn new(user: &'a U, panel: &'a str, session: &'a str) -> Self {
        Self { user, panel, session }
    }
}

impl<U: Authenticatable> Challenge<'_, U> {
    /// The cache key of the challenge's `state`, such as an emailed code: a hash of the panel, the
    /// user's ID and the session's ID, so that the cache never holds the session's ID.
    pub(crate) fn cache_key(&self, state: &str) -> laravel::Result<String> {
        let user = serde_json::to_string(&self.user.auth_id())?;
        let digest = Sha256::new()
            .chain_update(self.panel)
            .chain_update([0])
            .chain_update(user)
            .chain_update([0])
            .chain_update(self.session)
            .finalize();
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(format!("halogen.{state}:{hex}"))
    }
}

/// What a user answers a provider's challenge with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChallengeInput {
    /// A code of `length` digits, which the challenge asks for in a `OneTimeCodeInput`.
    Code {
        /// How many digits the code has.
        length: u8,
    },
    /// A passkey's assertion, which the browser makes from the options that
    /// [`prepare`](MultiFactorAuthenticationProvider::prepare) returned, and which the challenge
    /// sends as its JSON.
    Passkey,
}

/// What getting a challenge ready did.
#[derive(Debug, Clone, PartialEq)]
pub enum Prepared {
    /// Nothing was needed, as for codes from an authenticator app.
    Ready,
    /// A code went out to the user.
    CodeSent,
    /// No code went out, because the user asked for too many: the last one still stands, and a new
    /// one may be asked for after `retry_after` seconds.
    Throttled {
        /// The seconds until a new code may be sent.
        retry_after: u64,
    },
    /// The options of a passkey ceremony, which the browser passes to `navigator.credentials.get`.
    Options(Value),
}

/// Counts an attempt at `user`'s challenge on the panel at `panel`, before its answer is checked:
/// the sixth in a minute is refused, as Filament's login refuses it. The panel's challenge counts
/// its attempts with it, and so does a host's own, such as one before a sensitive action, which then
/// shares the budget. `user` is the user's ID as text.
///
/// # Errors
///
/// Fails when the cache can't be read or written.
pub async fn attempt_challenge(panel: &str, user: &str) -> laravel::Result<Result<(), TooManyAttempts>> {
    let key = format!("halogen.multi_factor_challenge:{panel}:{user}");
    Ok(rate_limit::attempt(&key, CHALLENGE_LIMIT).await?.map(|_| ()))
}
