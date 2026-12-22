// The second request takes the state that the first stored, so that a ceremony passes once and only in the browser that
// started it.

use std::marker::PhantomData;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::auth::Authenticatable;
use laravel::cache;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use webauthn_rs::prelude::{
    DiscoverableAuthentication as LoginState, PasskeyAuthentication as AuthenticationState,
    PasskeyRegistration as RegistrationState, PublicKeyCredential, RegisterPublicKeyCredential, Url, Uuid, Webauthn,
    WebauthnBuilder,
};

use crate::accounts::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::hash::sha256_hex;
use crate::resource::BoxFuture;

// WebAuthn's recommended timeout.
const CEREMONY_MINUTES: i64 = 5;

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
/// `passkeys: Option<Json<Vec<halogen::accounts::Passkey>>>`, `#[serde(skip)]`, and an `email`, which
/// the authenticator shows the passkey under.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no passkeys",
    note = "derive `HasPasskeys` on the `#[model]` user, with `passkeys: Option<Json<Vec<halogen::accounts::Passkey>>>`, `#[serde(skip)]`"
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

    /// The user who holds the passkey whose credential ID is `id`, in WebAuthn's unpadded base64url,
    /// which a passkey sign-in finds its user by.
    fn find_for_passkey_login(id: String) -> impl Future<Output = laravel::Result<Option<Self>>> + Send;

    /// The user's type in the authenticator, their table's name, which tells them from a user of another
    /// type with the same ID. A passkey signs its user in only while it stays the same.
    fn passkey_user_type() -> &'static str;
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
        let [handle, _] = user_handles(user)?;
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
        let mut options = serde_json::to_value(options)?;
        // The authenticator keeps the passkey, so that it signs its user in from the login page, as a passkey does.
        if let Some(Value::Object(selection)) = options.pointer_mut("/publicKey/authenticatorSelection") {
            selection.insert("residentKey".into(), json!("required"));
            selection.insert("requireResidentKey".into(), json!(true));
        }
        Ok(options)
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

impl<U: HasPasskeys> PasskeyAuthentication<U> {
    /// Starts a passkey sign-in on the login page of the panel at `panel`, in the session `session`:
    /// the options that the browser passes to `navigator.credentials.get`, which offer any passkey
    /// that the user keeps for the application and ask their device to verify them.
    ///
    /// # Errors
    ///
    /// Fails when the application's URL has no host, or the ceremony's state can't be cached.
    pub async fn start_login(&self, panel: &str, session: &str) -> laravel::Result<Value> {
        let (options, state) = relying_party()?
            .start_discoverable_authentication()
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        cache::put(&login_key(panel, session), &state, CEREMONY_MINUTES.minutes()).await?;
        Ok(serde_json::to_value(options)?)
    }

    /// Finishes the session's passkey sign-in with `assertion`, the JSON of the browser's credential:
    /// the user whose passkey answered, with its counter and last use saved. `None` when the ceremony
    /// expired or ran in another session, the assertion doesn't verify, or no user holds the passkey.
    ///
    /// # Errors
    ///
    /// Fails when the cache or the user's row can't be read or written.
    pub async fn finish_login(&self, panel: &str, session: &str, assertion: &str) -> laravel::Result<Option<U>> {
        let Some(state) = take::<LoginState>(&login_key(panel, session)).await? else {
            return Ok(None);
        };
        let Ok(assertion) = serde_json::from_str::<PublicKeyCredential>(assertion) else {
            return Ok(None);
        };
        let party = relying_party()?;
        let Ok((handle, id)) = party.identify_discoverable_authentication(&assertion) else {
            return Ok(None);
        };
        let Some(user) = U::find_for_passkey_login(URL_SAFE_NO_PAD.encode(id)).await? else {
            return Ok(None);
        };
        // The handle that the authenticator keeps names the user it made the passkey for.
        if !user_handles(&user)?.contains(&handle) {
            return Ok(None);
        }
        let Some(passkey) = user
            .passkeys()
            .iter()
            .find(|passkey| passkey.credential.cred_id().as_slice() == id)
        else {
            return Ok(None);
        };
        let Ok(result) = party.finish_discoverable_authentication_v2(&assertion, state, &passkey.credential) else {
            return Ok(None);
        };
        let used = user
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
        Ok(used.then_some(user))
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

// The handle of a user's passkeys, then the one that Halogen 0.5 gave them. An authenticator keeps one passkey for each
// handle, so users of two types with the same ID need two.
fn user_handles<U: HasPasskeys>(user: &U) -> laravel::Result<[Uuid; 2]> {
    Ok(handles_of(
        U::passkey_user_type(),
        &serde_json::to_string(&user.auth_id())?,
    ))
}

fn handles_of(user_type: &str, id: &str) -> [Uuid; 2] {
    [format!("{user_type}\0{id}").as_str(), id].map(|name| Uuid::new_v5(&USER_HANDLES, name.as_bytes()))
}

// A hash, so that the cache never holds the session's ID.
fn login_key(panel: &str, session: &str) -> String {
    format!("halogen.passkey.login:{}", sha256_hex(format!("{panel}\0{session}")))
}

// Takes the state, so that a ceremony finishes once.
async fn take<T: DeserializeOwned>(key: &str) -> laravel::Result<Option<T>> {
    let state = cache::get::<T>(key).await?;
    Ok(if cache::forget(key).await? { state } else { None })
}

async fn put_state<U: Authenticatable>(
    challenge: Challenge<'_, U>,
    ceremony: &str,
    state: &impl Serialize,
) -> laravel::Result<()> {
    let key = challenge.cache_key(&format!("passkey.{ceremony}"))?;
    cache::put(&key, state, CEREMONY_MINUTES.minutes()).await
}

async fn take_state<T: DeserializeOwned, U: Authenticatable>(
    challenge: Challenge<'_, U>,
    ceremony: &str,
) -> laravel::Result<Option<T>> {
    take(&challenge.cache_key(&format!("passkey.{ceremony}"))?).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn users_of_two_types_with_one_id_have_two_handles() {
        assert_ne!(handles_of("users", "1")[0], handles_of("customers", "1")[0]);
    }

    #[test]
    fn a_users_handles_never_change() {
        let handles = handles_of("users", "1").map(|handle| handle.to_string());
        assert_eq!(
            handles,
            [
                "0d775fcd-5adc-5126-8b33-5b0a4624e274",
                "dd79289b-13f6-54d7-bed4-e7fbb4494844"
            ]
        );
    }
}
