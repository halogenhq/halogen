//! A panel's multi-factor authentication: the providers that it offers, who must turn one on, and
//! the session's state of the challenge that follows the password.
//!
//! The password step logs nobody in when the user has a provider on: it keeps a pending challenge in
//! the session, with the user's ID, `remember`, the password hash encrypted and an expiry, and the
//! challenge logs the user in once a provider accepts its answer. A session that passed the challenge
//! carries the user's ID under [`PASSED`], which the panel's logged-in routes ask for, so that a
//! session logged in anywhere else in the application meets the challenge too.

use std::sync::Arc;

use laravel::auth::{Ability, Authenticatable};
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::action::MenuAction;
use crate::auth::{
    AppAuthentication, ChallengeInput, EmailAuthentication, HasAppAuthentication, HasEmailAuthentication,
    MultiFactorAuthenticationProvider, ProviderActions,
};
#[cfg(feature = "passkeys")]
use crate::auth::{Challenge, HasPasskeys, PasskeyAuthentication};
use crate::http::PanelUser;
use crate::resource::{BoxAbility, BoxFuture};
use crate::schema::props::{
    AppAuthenticationState, EmailAuthenticationState, MultiFactorAuthenticationProviderState,
    MultiFactorAuthenticationState,
};

/// The session key that holds the ID of the user whose challenge the session passed.
pub(crate) const PASSED: &str = "halogen.multi_factor_challenge_passed";

/// The session key of the challenge that waits for its answer after the password.
const PENDING: &str = "halogen.multi_factor_challenge";

/// The session key of the providers that the session's challenge got ready, by ID, with whether
/// each sends its codes, so that a reload doesn't send another.
const PREPARED: &str = "halogen.multi_factor_challenge.prepared";

/// The minutes that a pending challenge lasts, as Filament's login keeps its own.
const PENDING_MINUTES: i64 = 10;

/// A panel's multi-factor authentication, which [`Panel::multi_factor_authentication`] adds: the
/// providers that its users may turn on, on their profile, and whom it requires to.
///
/// ```ignore
/// MultiFactorAuthentication::new()
///     .app(AppAuthentication::new().recoverable())
///     .email(EmailAuthentication::new())
///     .required_for(AdminPolicy::requires_multi_factor_authentication)
/// ```
///
/// [`Panel::multi_factor_authentication`]: crate::Panel::multi_factor_authentication
pub struct MultiFactorAuthentication<U> {
    pub(crate) providers: Vec<Arc<dyn MultiFactorAuthenticationProvider<U>>>,
    pub(crate) app: Option<Arc<dyn AppManagement<U>>>,
    pub(crate) email: Option<EmailManagement<U>>,
    #[cfg(feature = "passkeys")]
    pub(crate) passkeys: Option<Arc<dyn PasskeyManagement<U>>>,
    pub(crate) required: Option<BoxAbility<U>>,
    /// The providers that [`provider`](Self::provider) added, with their actions.
    pub(crate) hosted: Vec<HostedProvider<U>>,
}

/// A provider of the host's or a plugin's own, with the actions that manage it.
pub(crate) struct HostedProvider<U> {
    pub(crate) provider: Arc<dyn MultiFactorAuthenticationProvider<U>>,
    pub(crate) actions: Arc<[MenuAction<U>]>,
}

impl<U> Clone for HostedProvider<U> {
    fn clone(&self) -> Self {
        Self {
            provider: Arc::clone(&self.provider),
            actions: Arc::clone(&self.actions),
        }
    }
}

impl<U> Clone for MultiFactorAuthentication<U> {
    fn clone(&self) -> Self {
        Self {
            providers: self.providers.clone(),
            app: self.app.clone(),
            email: self.email.clone(),
            #[cfg(feature = "passkeys")]
            passkeys: self.passkeys.clone(),
            required: self.required.clone(),
            hosted: self.hosted.clone(),
        }
    }
}

impl<U> std::fmt::Debug for MultiFactorAuthentication<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MultiFactorAuthentication")
            .finish_non_exhaustive()
    }
}

impl<U: Authenticatable> Default for MultiFactorAuthentication<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: Authenticatable> MultiFactorAuthentication<U> {
    /// Multi-factor authentication without providers, which nobody is required to turn on.
    pub fn new() -> Self {
        Self {
            providers: Vec::new(),
            app: None,
            email: None,
            #[cfg(feature = "passkeys")]
            passkeys: None,
            required: None,
            hosted: Vec::new(),
        }
    }

    /// Offers codes from an authenticator app.
    pub fn app(mut self, app: AppAuthentication<U>) -> Self
    where
        U: HasAppAuthentication,
    {
        let app = Arc::new(app);
        self.app = Some(app.clone());
        self.providers.push(app);
        self
    }

    /// Offers codes by email, to the address that `&U` converts into.
    pub fn email(mut self, email: EmailAuthentication<U>) -> Self
    where
        U: HasEmailAuthentication,
        for<'a> &'a U: Into<Address>,
    {
        self.email = Some(EmailManagement {
            enable: |user| Box::pin(user.save_email_authentication(true)),
        });
        self.providers.push(Arc::new(email));
        self
    }

    /// Offers the user's passkeys, which they register on their profile.
    #[cfg(feature = "passkeys")]
    pub fn passkeys(mut self, passkeys: PasskeyAuthentication<U>) -> Self
    where
        U: HasPasskeys,
    {
        let passkeys = Arc::new(passkeys);
        self.passkeys = Some(passkeys.clone());
        self.providers.push(passkeys);
        self
    }

    /// Offers a provider of the host's or a plugin's own, such as codes by text message, which the
    /// challenge asks for as it asks for the built-in ones. The profile and the set-up page show it
    /// with whether the user turned it on, and with the actions that its
    /// [`actions`](MultiFactorAuthenticationProvider::actions) adds, which set it up and turn it off.
    pub fn provider(mut self, provider: impl MultiFactorAuthenticationProvider<U>) -> Self {
        let provider: Arc<dyn MultiFactorAuthenticationProvider<U>> = Arc::new(provider);
        self.hosted.push(HostedProvider {
            actions: provider.actions(ProviderActions::new()).actions.into(),
            provider: Arc::clone(&provider),
        });
        self.providers.push(provider);
        self
    }

    /// Requires every user to turn a provider on: one without sees the set-up page until they do.
    pub fn required(self) -> Self {
        self.required_for(|_: &U| true)
    }

    /// Requires the users that `ability` allows, such as
    /// `AdminPolicy::requires_multi_factor_authentication`, to turn a provider on: one without sees
    /// the set-up page until they do.
    pub fn required_for<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.required = Some(BoxAbility::new(ability));
        self
    }
}

impl<U: Authenticatable> MultiFactorAuthentication<U> {
    /// The provider whose ID is `id`.
    pub(crate) fn provider_by_id(&self, id: &str) -> Option<&dyn MultiFactorAuthenticationProvider<U>> {
        self.providers
            .iter()
            .find(|provider| provider.id() == id)
            .map(|provider| &**provider)
    }

    /// The providers that `user` turned on, in the panel's order.
    pub(crate) fn enabled(&self, user: &U) -> Vec<&dyn MultiFactorAuthenticationProvider<U>> {
        self.providers
            .iter()
            .filter(|provider| provider.is_enabled(user))
            .map(|provider| &**provider)
            .collect()
    }

    /// Whether `user` turned a provider on.
    pub(crate) fn is_enabled(&self, user: &U) -> bool {
        self.providers.iter().any(|provider| provider.is_enabled(user))
    }

    /// Whether the panel requires `user` to turn a provider on.
    pub(crate) async fn is_required(&self, user: &U) -> laravel::Result<bool> {
        match &self.required {
            Some(required) => Ok(required.check(user).await?.allowed()),
            None => Ok(false),
        }
    }

    /// The user with the ID `id`, read again from the database through the first provider, as no
    /// user is logged in while the challenge runs (U18).
    pub(crate) async fn find_user(&self, id: U::Id) -> laravel::Result<Option<U>> {
        match self.providers.first() {
            Some(provider) => provider.find_user(id).await,
            None => Ok(None),
        }
    }

    /// The IDs shared by two of the panel's providers, which the challenge couldn't tell apart.
    pub(crate) fn duplicate_ids(&self) -> Vec<&'static str> {
        let mut duplicates = Vec::new();
        for (index, provider) in self.providers.iter().enumerate() {
            let id = provider.id();
            if self.providers[..index].iter().any(|other| other.id() == id) && !duplicates.contains(&id) {
                duplicates.push(id);
            }
        }
        duplicates
    }
}

impl<U: PanelUser> MultiFactorAuthentication<U> {
    /// The action `action` of the host's provider `provider`.
    pub(crate) fn provider_action(&self, provider: &str, action: &str) -> Option<&MenuAction<U>> {
        self.hosted
            .iter()
            .find(|hosted| hosted.provider.id() == provider)?
            .actions
            .iter()
            .find(|menu_action| menu_action.name() == action)
    }

    /// The user's state of each host's provider, with the actions that they may run on it.
    async fn hosted_state(&self, user: &U) -> laravel::Result<Vec<MultiFactorAuthenticationProviderState>> {
        let mut providers = Vec::with_capacity(self.hosted.len());
        for hosted in &self.hosted {
            let mut actions = Vec::new();
            for action in hosted.actions.iter() {
                actions.extend(action.to_schema_for(user).await?);
            }
            let id = hosted.provider.id();
            providers.push(MultiFactorAuthenticationProviderState {
                id: id.to_owned(),
                label: hosted
                    .provider
                    .label()
                    .map_or_else(|| id.to_owned(), |label| label.text()),
                is_enabled: hosted.provider.is_enabled(user),
                actions,
            });
        }
        Ok(providers)
    }

    /// The user's state of each provider that the profile's section shows.
    pub(crate) async fn state(&self, user: &U) -> laravel::Result<MultiFactorAuthenticationState> {
        Ok(MultiFactorAuthenticationState {
            app: self.app.as_ref().map(|app| AppAuthenticationState {
                is_enabled: app.is_enabled(user),
                is_recoverable: app.is_recoverable(),
                can_regenerate_recovery_codes: app.can_regenerate_recovery_codes(),
                recovery_codes_remaining: u32::try_from(app.remaining_recovery_codes(user)).unwrap_or(u32::MAX),
                code_length: code_length(app.input()),
            }),
            email: self
                .provider_by_id("email")
                .filter(|_| self.email.is_some())
                .map(|email| EmailAuthenticationState {
                    is_enabled: email.is_enabled(user),
                    code_length: code_length(email.input()),
                }),
            #[cfg(feature = "passkeys")]
            passkeys: self.passkeys.as_ref().map(|passkeys| passkeys.registered(user)),
            #[cfg(not(feature = "passkeys"))]
            passkeys: None,
            providers: self.hosted_state(user).await?,
            is_required: self.is_required(user).await?,
        })
    }
}

/// The digits of a provider's codes, which a passkey has none of.
fn code_length(input: ChallengeInput) -> u8 {
    match input {
        ChallengeInput::Code { length } => length,
        ChallengeInput::Passkey => 0,
    }
}

/// What the profile's management of app authentication needs of a panel's [`AppAuthentication`],
/// whose user type has bounds that the panel's handlers don't know.
pub(crate) trait AppManagement<U>: MultiFactorAuthenticationProvider<U>
where
    U: Authenticatable,
{
    fn is_recoverable(&self) -> bool;

    fn can_regenerate_recovery_codes(&self) -> bool;

    fn remaining_recovery_codes(&self, user: &U) -> usize;

    fn generate_secret(&self) -> String;

    fn url(&self, user: &U, secret: &str, panel_brand: &str) -> laravel::Result<String>;

    /// Saves `secret` once `code` matches it, with new recovery codes when the user gets them, which
    /// it returns; `None` when the code doesn't match.
    fn enable<'a>(&'a self, user: &'a mut U, secret: String, code: &'a str) -> BoxFuture<'a, Option<Vec<String>>>;

    /// Whether `code` is one of the user's unused recovery codes, which it spends.
    fn verify_recovery_code<'a>(&'a self, user: &'a U, code: &'a str) -> BoxFuture<'a, bool>;

    /// Replaces the user's recovery codes with new ones, which it returns.
    fn regenerate_recovery_codes<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, Vec<String>>;
}

impl<U: HasAppAuthentication> AppManagement<U> for AppAuthentication<U> {
    fn is_recoverable(&self) -> bool {
        AppAuthentication::is_recoverable(self)
    }

    fn can_regenerate_recovery_codes(&self) -> bool {
        AppAuthentication::can_regenerate_recovery_codes(self)
    }

    fn remaining_recovery_codes(&self, user: &U) -> usize {
        AppAuthentication::remaining_recovery_codes(self, user)
    }

    fn generate_secret(&self) -> String {
        Self::generate_secret()
    }

    fn url(&self, user: &U, secret: &str, panel_brand: &str) -> laravel::Result<String> {
        AppAuthentication::url(self, user, secret, panel_brand)
    }

    fn enable<'a>(&'a self, user: &'a mut U, secret: String, code: &'a str) -> BoxFuture<'a, Option<Vec<String>>> {
        Box::pin(async move {
            let Some(step) = Self::matching_step(&secret, code)? else {
                return Ok(None);
            };
            user.save_app_authentication_secret(Some(secret)).await?;
            // The code that confirmed the secret doesn't pass a challenge too.
            user.accept_app_authentication_step(step).await?;
            if !AppAuthentication::is_recoverable(self) {
                return Ok(Some(Vec::new()));
            }
            let codes = self.generate_recovery_codes();
            self.save_recovery_codes(user, &codes).await?;
            Ok(Some(codes))
        })
    }

    fn verify_recovery_code<'a>(&'a self, user: &'a U, code: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(AppAuthentication::verify_recovery_code(self, user, code))
    }

    fn regenerate_recovery_codes<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let codes = self.generate_recovery_codes();
            self.save_recovery_codes(user, &codes).await?;
            Ok(codes)
        })
    }
}

/// What the profile's management of email authentication needs beyond its provider: turning it on,
/// which the user type's bounds allow.
pub(crate) struct EmailManagement<U> {
    pub(crate) enable: for<'a> fn(&'a mut U) -> BoxFuture<'a, ()>,
}

impl<U> Clone for EmailManagement<U> {
    fn clone(&self) -> Self {
        Self { enable: self.enable }
    }
}

/// What the profile's management of passkeys needs of a panel's
/// [`PasskeyAuthentication`](crate::auth::PasskeyAuthentication).
#[cfg(feature = "passkeys")]
pub(crate) trait PasskeyManagement<U>: MultiFactorAuthenticationProvider<U>
where
    U: Authenticatable,
{
    fn registered(&self, user: &U) -> Vec<crate::schema::props::RegisteredPasskey>;

    fn start_registration<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Value>;

    fn finish_registration<'a>(
        &'a self,
        challenge: Challenge<'a, U>,
        name: &'a str,
        credential: &'a str,
    ) -> BoxFuture<'a, bool>;

    fn remove<'a>(&'a self, user: &'a U, id: &'a str) -> BoxFuture<'a, bool>;
}

#[cfg(feature = "passkeys")]
impl<U: HasPasskeys> PasskeyManagement<U> for PasskeyAuthentication<U> {
    fn registered(&self, user: &U) -> Vec<crate::schema::props::RegisteredPasskey> {
        user.passkeys()
            .iter()
            .map(|passkey| crate::schema::props::RegisteredPasskey {
                id: passkey.id(),
                name: passkey.name.clone(),
                created_at: passkey.created_at.to_string(),
                last_used_at: passkey.last_used_at.map(|used| used.to_string()),
            })
            .collect()
    }

    fn start_registration<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Value> {
        Box::pin(PasskeyAuthentication::start_registration(self, challenge))
    }

    fn finish_registration<'a>(
        &'a self,
        challenge: Challenge<'a, U>,
        name: &'a str,
        credential: &'a str,
    ) -> BoxFuture<'a, bool> {
        Box::pin(PasskeyAuthentication::finish_registration(
            self, challenge, name, credential,
        ))
    }

    fn remove<'a>(&'a self, user: &'a U, id: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(PasskeyAuthentication::remove(self, user, id))
    }
}

/// The challenge that waits for its answer after the password, as the session keeps it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PendingChallenge {
    /// The panel's path, so that one panel's challenge never logs in to another.
    panel: String,
    /// The user's ID.
    pub(crate) user: Value,
    /// Whether the login asked to be remembered.
    pub(crate) remember: bool,
    /// The user's password hash as the password step read it, encrypted, so that a password change
    /// in between ends the challenge, as Filament's `passwordKey` does.
    password: Option<String>,
    expires_at: Timestamp,
}

/// What the session holds of a challenge on the panel at `panel`.
pub(crate) enum PendingState {
    /// No challenge waits.
    None,
    /// A challenge waited, but it expired.
    Expired,
    /// A challenge waits.
    Pending(PendingChallenge),
}

/// Starts the challenge of `user`, whose password passed on the panel at `panel`: the session keeps
/// it for 10 minutes, and no provider is ready yet.
pub(crate) fn begin<U: Authenticatable>(
    session: &Session,
    panel: &str,
    user: &U,
    remember: bool,
) -> laravel::Result<()> {
    let password = user
        .auth_password()
        .map(|hash| laravel::crypt::encrypt_string(hash.as_str()))
        .transpose()?;
    session.put(
        PENDING,
        PendingChallenge {
            panel: panel.to_owned(),
            user: serde_json::to_value(user.auth_id())?,
            remember,
            password,
            expires_at: (laravel::now() + PENDING_MINUTES.minutes()).timestamp(),
        },
    );
    session.forget(PREPARED);
    session.forget(PASSED);
    Ok(())
}

/// The session's challenge on the panel at `panel`.
pub(crate) fn pending(session: &Session, panel: &str) -> PendingState {
    match session.get::<PendingChallenge>(PENDING) {
        Some(pending) if pending.panel != panel => PendingState::None,
        Some(pending) if pending.expires_at < laravel::now().timestamp() => PendingState::Expired,
        Some(pending) => PendingState::Pending(pending),
        None => PendingState::None,
    }
}

impl PendingChallenge {
    /// Whether `user`'s password hash is the one that the password step read.
    pub(crate) fn has_password_of<U: Authenticatable>(&self, user: &U) -> bool {
        let current = user.auth_password().map(|hash| hash.as_str().to_owned());
        let stored = match &self.password {
            Some(encrypted) => match laravel::crypt::decrypt_string(encrypted) {
                Ok(hash) => Some(hash),
                Err(_) => return false,
            },
            None => None,
        };
        current == stored
    }
}

/// Ends the session's challenge, whether it passed or was spent.
pub(crate) fn forget(session: &Session) {
    session.forget(PENDING);
    session.forget(PREPARED);
}

/// Marks the session as having passed `user`'s challenge, which the panel's logged-in routes ask
/// for.
pub(crate) fn pass<U: Authenticatable>(session: &Session, user: &U) -> laravel::Result<()> {
    forget(session);
    session.put(PASSED, serde_json::to_value(user.auth_id())?);
    Ok(())
}

/// Whether the session passed `user`'s challenge.
pub(crate) fn has_passed<U: Authenticatable>(session: &Session, user: &U) -> laravel::Result<bool> {
    Ok(session.get::<Value>(PASSED) == Some(serde_json::to_value(user.auth_id())?))
}

/// Whether the session's challenge got the provider `id` ready, and if so whether it sends codes.
pub(crate) fn prepared(session: &Session, id: &str) -> Option<bool> {
    session
        .get::<Vec<(String, bool)>>(PREPARED)
        .unwrap_or_default()
        .into_iter()
        .find(|(prepared, _)| prepared == id)
        .map(|(_, sends_codes)| sends_codes)
}

/// Notes that the session's challenge got the provider `id` ready, and whether it sends codes.
pub(crate) fn note_prepared(session: &Session, id: &str, sends_codes: bool) {
    let mut prepared = session.get::<Vec<(String, bool)>>(PREPARED).unwrap_or_default();
    prepared.retain(|(other, _)| other != id);
    prepared.push((id.to_owned(), sends_codes));
    session.put(PREPARED, prepared);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{Challenge, ChallengeInput, Prepared};

    #[derive(Clone, serde::Serialize)]
    struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            7
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    struct Codes(&'static str, bool);

    impl MultiFactorAuthenticationProvider<User> for Codes {
        fn id(&self) -> &'static str {
            self.0
        }

        fn is_enabled(&self, _: &User) -> bool {
            self.1
        }

        fn input(&self) -> ChallengeInput {
            ChallengeInput::Code { length: 6 }
        }

        fn find_user<'a>(&'a self, _: i64) -> BoxFuture<'a, Option<User>> {
            Box::pin(async { Ok(Some(User)) })
        }

        fn prepare<'a>(&'a self, _: Challenge<'a, User>) -> BoxFuture<'a, Prepared> {
            Box::pin(async { Ok(Prepared::Ready) })
        }

        fn verify<'a>(&'a self, _: Challenge<'a, User>, _: &'a str) -> BoxFuture<'a, bool> {
            Box::pin(async { Ok(false) })
        }

        fn disable<'a>(&'a self, _: &'a mut User) -> BoxFuture<'a, ()> {
            Box::pin(async { Ok(()) })
        }
    }

    #[test]
    fn the_enabled_providers_keep_the_panels_order() {
        let mfa = MultiFactorAuthentication::new()
            .provider(Codes("sms", true))
            .provider(Codes("voice", false))
            .provider(Codes("token", true));
        let ids: Vec<_> = mfa.enabled(&User).iter().map(|provider| provider.id()).collect();
        assert_eq!(ids, ["sms", "token"]);
        assert!(mfa.is_enabled(&User));
        assert!(mfa.provider_by_id("voice").is_some());
        assert!(mfa.provider_by_id("app").is_none());
    }

    #[test]
    fn two_providers_with_one_id_are_reported_once() {
        let mfa = MultiFactorAuthentication::new()
            .provider(Codes("sms", true))
            .provider(Codes("sms", false))
            .provider(Codes("sms", false));
        assert_eq!(mfa.duplicate_ids(), ["sms"]);
    }

    #[test]
    fn a_panel_fails_its_boot_without_a_profile_or_with_two_providers_of_one_id() {
        use crate::Panel;
        use crate::renderer::fixture::Fixture;

        let report = Panel::new(crate::any_user::<User>)
            .renderer::<Fixture>()
            .multi_factor_authentication(
                MultiFactorAuthentication::new()
                    .provider(Codes("sms", true))
                    .provider(Codes("sms", false)),
            )
            .check()
            .unwrap_err()
            .to_string();
        assert!(report.contains("two providers with the ID `sms`"), "{report}");
        assert!(
            report.contains("multi-factor authentication but no profile"),
            "{report}"
        );
    }

    #[laravel::test]
    async fn required_covers_every_user_and_required_for_those_whom_its_ability_allows() {
        assert!(
            !MultiFactorAuthentication::<User>::new()
                .is_required(&User)
                .await
                .unwrap()
        );
        assert!(
            MultiFactorAuthentication::<User>::new()
                .required()
                .is_required(&User)
                .await
                .unwrap()
        );
        let nobody = MultiFactorAuthentication::<User>::new().required_for(|_: &User| false);
        assert!(!nobody.is_required(&User).await.unwrap());
    }
}
