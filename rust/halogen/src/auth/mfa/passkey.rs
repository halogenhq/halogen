//! Passkeys as a second factor, on WebAuthn (`webauthn-rs`).
//!
//! The user registers passkeys on their profile, and the challenge asks the browser for an assertion
//! of one of them, which the authenticator makes once the user verifies themselves, with a fingerprint
//! or a PIN. Each ceremony takes two requests: the first stores its state in the cache under a key of
//! the panel, the user's ID and the session's ID for five minutes, and the second takes it, so that a
//! ceremony passes once and only in the browser that started it. The relying party is the
//! application's URL, `APP_URL`: its host is the passkeys' domain.
//!
//! An assertion passes only for a passkey of the user, and its signature counter must grow, which
//! rejects a cloned authenticator. As the password comes first, a passkey that another account also
//! registered can't open this one.

use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use webauthn_rs::prelude::{
    PasskeyAuthentication as AuthenticationState, PasskeyRegistration as RegistrationState, PublicKeyCredential,
    RegisterPublicKeyCredential, Url, Uuid, Webauthn, WebauthnBuilder,
};

use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::resource::BoxFuture;

/// The minutes that a ceremony's state lasts, as WebAuthn's recommended timeout.
const CEREMONY_MINUTES: i64 = 5;

/// The namespace of the users' handles, which [`Uuid::new_v5`] derives from their IDs.
const USER_HANDLES: Uuid = Uuid::from_u128(0x6a7c_1f0e_4d2b_5e83_9c41_0b6f_2d8a_73e5);

/// A passkey that a user registered, as their row stores it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Passkey {
    /// What the user called it, such as "Work laptop".
    pub name: String,
    /// When the user registered it.
    pub created_at: Timestamp,
    /// When it last passed a challenge.
    pub last_used_at: Option<Timestamp>,
    credential: webauthn_rs::prelude::Passkey,
}

impl Passkey {
    /// The credential's ID, in hexadecimal, which the profile names it by to remove it.
    pub fn id(&self) -> String {
        self.credential
            .cred_id()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

/// A user who passes the second factor with a passkey.
///
/// `#[derive(HasPasskeys)]` implements it on a `#[model]` user, which needs
/// `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>`, `#[serde(skip)]`, and an `email`, which
/// the authenticator shows the passkey under.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no passkeys",
    note = "derive `HasPasskeys` on the `#[model]` user, with `passkeys: Option<Json<Vec<halogen::auth::Passkey>>>`, `#[serde(skip)]`"
)]
pub trait HasPasskeys: Authenticatable + Sized {
    /// The user's passkeys.
    fn passkeys(&self) -> &[Passkey];

    /// The account's name in the authenticator, the user's email.
    fn passkey_user_name(&self) -> &str;

    /// Changes the user's passkeys with `change`, which says whether it changed them, on their row
    /// read again with `lock_for_update` inside a transaction, so that two requests that change them
    /// take turns. Says whether it saved a change.
    fn change_passkeys<'a, F>(&'a self, change: F) -> impl Future<Output = laravel::Result<bool>> + Send + 'a
    where
        F: FnOnce(&mut Vec<Passkey>) -> bool + Send + 'a;

    /// The user with the ID `id`, read again from the database.
    fn find_for_multi_factor_authentication(id: Self::Id)
    -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// A panel's passkey authentication: the user answers the challenge with one of their passkeys.
pub struct PasskeyAuthentication<U> {
    user: PhantomData<fn() -> U>,
}

impl<U> std::fmt::Debug for PasskeyAuthentication<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PasskeyAuthentication").finish_non_exhaustive()
    }
}

impl<U: HasPasskeys> Default for PasskeyAuthentication<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: HasPasskeys> PasskeyAuthentication<U> {
    /// Passkey authentication, whose relying party is the application's URL.
    pub fn new() -> Self {
        Self { user: PhantomData }
    }

    /// Starts registering a passkey for the challenge's user, on their profile: the options that the
    /// browser passes to `navigator.credentials.create`, with the user's passkeys excluded.
    ///
    /// # Errors
    ///
    /// Fails when the application's URL has no host, or the ceremony's state can't be cached.
    pub async fn start_registration(&self, challenge: Challenge<'_, U>) -> laravel::Result<Value> {
        let user = challenge.user;
        let handle = Uuid::new_v5(&USER_HANDLES, serde_json::to_string(&user.auth_id())?.as_bytes());
        let existing = user
            .passkeys()
            .iter()
            .map(|passkey| passkey.credential.cred_id().clone())
            .collect();
        let name = user.passkey_user_name();
        let (options, state) = relying_party()?
            .start_passkey_registration(handle, name, name, Some(existing))
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        put_state(challenge, "registration", &state).await?;
        Ok(serde_json::to_value(options)?)
    }

    /// Finishes registering the passkey whose credential the browser returned as `credential`, its
    /// JSON, under `name`. Says whether it passed and was saved: a ceremony that expired, ran in
    /// another session or doesn't verify saves nothing.
    ///
    /// # Errors
    ///
    /// Fails when the cache or the user's row can't be read or written.
    pub async fn finish_registration(
        &self,
        challenge: Challenge<'_, U>,
        name: &str,
        credential: &str,
    ) -> laravel::Result<bool> {
        let Some(state) = take_state::<RegistrationState, U>(challenge, "registration").await? else {
            return Ok(false);
        };
        let Ok(credential) = serde_json::from_str::<RegisterPublicKeyCredential>(credential) else {
            return Ok(false);
        };
        let Ok(credential) = relying_party()?.finish_passkey_registration(&credential, &state) else {
            return Ok(false);
        };
        let passkey = Passkey {
            name: name.trim().to_owned(),
            created_at: laravel::now().timestamp(),
            last_used_at: None,
            credential,
        };
        challenge
            .user
            .change_passkeys(move |passkeys| {
                if passkeys
                    .iter()
                    .any(|known| known.credential.cred_id() == passkey.credential.cred_id())
                {
                    return false;
                }
                passkeys.push(passkey);
                true
            })
            .await
    }

    /// Removes the user's passkey whose [`id`](Passkey::id) is `id`. Says whether the user had it.
    ///
    /// # Errors
    ///
    /// Fails when the user's row can't be read or written.
    pub async fn remove(&self, user: &U, id: &str) -> laravel::Result<bool> {
        let id = id.to_owned();
        user.change_passkeys(move |passkeys| {
            let count = passkeys.len();
            passkeys.retain(|passkey| passkey.id() != id);
            passkeys.len() != count
        })
        .await
    }

    /// Starts the challenge's ceremony: the options that the browser passes to
    /// `navigator.credentials.get`, which allow the user's passkeys alone.
    ///
    /// # Errors
    ///
    /// Fails when the user has no passkey, the application's URL has no host, or the ceremony's state
    /// can't be cached.
    pub async fn start_authentication(&self, challenge: Challenge<'_, U>) -> laravel::Result<Value> {
        let credentials: Vec<_> = challenge
            .user
            .passkeys()
            .iter()
            .map(|passkey| passkey.credential.clone())
            .collect();
        let (options, state) = relying_party()?
            .start_passkey_authentication(&credentials)
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        put_state(challenge, "authentication", &state).await?;
        Ok(serde_json::to_value(options)?)
    }

    /// Whether `assertion`, the JSON of the browser's credential, finishes the challenge's ceremony
    /// with one of the user's passkeys, whose counter and last use it then saves.
    ///
    /// # Errors
    ///
    /// Fails when the cache or the user's row can't be read or written.
    pub async fn finish_authentication(&self, challenge: Challenge<'_, U>, assertion: &str) -> laravel::Result<bool> {
        let Some(state) = take_state::<AuthenticationState, U>(challenge, "authentication").await? else {
            return Ok(false);
        };
        let Ok(assertion) = serde_json::from_str::<PublicKeyCredential>(assertion) else {
            return Ok(false);
        };
        let Ok(result) = relying_party()?.finish_passkey_authentication(&assertion, &state) else {
            return Ok(false);
        };
        let used = challenge
            .user
            .change_passkeys(move |passkeys| {
                let Some(passkey) = passkeys
                    .iter_mut()
                    .find(|passkey| passkey.credential.cred_id() == result.cred_id())
                else {
                    return false;
                };
                passkey.credential.update_credential(&result);
                passkey.last_used_at = Some(laravel::now().timestamp());
                true
            })
            .await?;
        Ok(used)
    }
}

impl<U: HasPasskeys> MultiFactorAuthenticationProvider<U> for PasskeyAuthentication<U> {
    fn id(&self) -> &'static str {
        "passkey"
    }

    fn is_enabled(&self, user: &U) -> bool {
        !user.passkeys().is_empty()
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Passkey
    }

    fn find_user<'a>(&'a self, id: U::Id) -> BoxFuture<'a, Option<U>> {
        Box::pin(U::find_for_multi_factor_authentication(id))
    }

    fn prepare<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Prepared> {
        Box::pin(async move { Ok(Prepared::Options(self.start_authentication(challenge).await?)) })
    }

    fn verify<'a>(&'a self, challenge: Challenge<'a, U>, answer: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(self.finish_authentication(challenge, answer))
    }

    fn disable<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            user.change_passkeys(|passkeys| {
                passkeys.clear();
                true
            })
            .await?;
            Ok(())
        })
    }
}

/// The relying party: the application's URL, whose host is the passkeys' domain.
fn relying_party() -> laravel::Result<Webauthn> {
    let origin = Url::parse(&laravel::url::to("/")).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let id = origin
        .host_str()
        .ok_or_else(|| laravel::Error::msg("passkeys need an application URL with a host"))?
        .to_owned();
    WebauthnBuilder::new(&id, &origin)
        .and_then(WebauthnBuilder::build)
        .map_err(|error| laravel::Error::msg(error.to_string()))
}

async fn put_state<U: Authenticatable>(
    challenge: Challenge<'_, U>,
    ceremony: &str,
    state: &impl Serialize,
) -> laravel::Result<()> {
    let key = challenge.cache_key(&format!("passkey.{ceremony}"))?;
    cache::put(&key, state, CEREMONY_MINUTES.minutes()).await
}

/// The state that started the challenge's `ceremony`, which it takes, so that a ceremony finishes
/// once.
async fn take_state<T: DeserializeOwned, U: Authenticatable>(
    challenge: Challenge<'_, U>,
    ceremony: &str,
) -> laravel::Result<Option<T>> {
    let key = challenge.cache_key(&format!("passkey.{ceremony}"))?;
    let state = cache::get::<T>(&key).await?;
    Ok(match cache::forget(&key).await? {
        true => state,
        false => None,
    })
}
