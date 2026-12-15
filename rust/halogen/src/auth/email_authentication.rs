//! Email authentication: six-digit codes that the panel mails as the challenge opens.
//!
//! A code comes from the OS's secure random source. The cache holds its [`hash::make`] hash and its
//! expiry under a key of the panel, the user's ID and the session's ID, so that a code mailed for one
//! browser's challenge never passes another's. A new code replaces the old one, and the user may ask
//! for two a minute. Checking a code takes a lock on its key, then forgets the code, so that it passes
//! once.

use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Timestamp, ZonedDateTimeArithmetic};
use laravel::{cache, hash};
use serde::{Deserialize, Serialize};

use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::mail::EmailAuthenticationCode;
use crate::resource::BoxFuture;

/// The digits of a code.
const DIGITS: u8 = 6;

/// The codes a user may ask for, as Filament's `EmailAuthentication` allows
/// (`EmailAuthentication.php:85-91`).
const SEND_LIMIT: Limit = Limit::per_minute(2);

/// The seconds that the lock on a code's key holds at most, and that a check waits for it.
const LOCK_SECONDS: i64 = 10;

/// A user who receives the codes of a panel's [`EmailAuthentication`] by email, as Filament's
/// `HasEmailAuthentication` contract.
///
/// `#[derive(HasEmailAuthentication)]` implements it on a `#[model]` user, which needs
/// `has_email_authentication: bool`. The codes go to the address that `&User` converts into.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no email authentication",
    note = "derive `HasEmailAuthentication` on the `#[model]` user, with `has_email_authentication: bool`"
)]
pub trait HasEmailAuthentication: Authenticatable + Sized {
    /// Whether the user turned email authentication on.
    fn has_email_authentication(&self) -> bool;

    /// Turns email authentication on or off.
    fn save_email_authentication(&mut self, enabled: bool) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The user with the ID `id`, read again from the database.
    fn find_for_multi_factor_authentication(id: Self::Id)
    -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// A code as the cache holds it.
#[derive(Serialize, Deserialize)]
struct StoredCode {
    hash: String,
    expires_at: Timestamp,
}

/// A panel's email authentication: a code mailed to the user each time the challenge opens, which
/// lasts 4 minutes.
pub struct EmailAuthentication<U> {
    code_expiry: ZonedDateTimeArithmetic,
    user: PhantomData<fn() -> U>,
}

impl<U> std::fmt::Debug for EmailAuthentication<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EmailAuthentication")
            .field("code_expiry", &self.code_expiry)
            .finish_non_exhaustive()
    }
}

impl<U: HasEmailAuthentication> Default for EmailAuthentication<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: HasEmailAuthentication> EmailAuthentication<U> {
    /// Email authentication whose codes last 4 minutes, as Filament's.
    pub fn new() -> Self {
        Self {
            code_expiry: 4.minutes().into(),
            user: PhantomData,
        }
    }

    /// Makes a code last `expiry`, such as `10.minutes()`, rather than 4 minutes.
    pub fn code_expiry(mut self, expiry: impl Into<ZonedDateTimeArithmetic>) -> Self {
        self.code_expiry = expiry.into();
        self
    }

    /// Whether `code` is the last code mailed for the challenge, unexpired, which it spends.
    ///
    /// # Errors
    ///
    /// Fails when the cache can't be read or written, or with a `423` when the code's lock stays
    /// taken.
    pub async fn verify_code(&self, challenge: Challenge<'_, U>, code: &str) -> laravel::Result<bool> {
        let key = challenge.cache_key("email_authentication.code")?;
        let code = code.trim().to_owned();
        cache::lock(&format!("{key}:lock"), LOCK_SECONDS.seconds())?
            .block(LOCK_SECONDS.seconds())
            .get(async || {
                let Some(stored) = cache::get::<StoredCode>(&key).await? else {
                    return Ok(false);
                };
                if stored.expires_at < laravel::now().timestamp() || !hash::check(&code, &stored.hash).await {
                    return Ok(false);
                }
                cache::forget(&key).await
            })
            .await
    }
}

impl<U: HasEmailAuthentication> EmailAuthentication<U>
where
    for<'a> &'a U: Into<Address>,
{
    /// Mails the user a new code for the challenge, which replaces the last one, unless they asked
    /// for two in the last minute.
    ///
    /// # Errors
    ///
    /// Fails when the code can't be hashed, cached or queued.
    pub async fn send_code(&self, challenge: Challenge<'_, U>) -> laravel::Result<Prepared> {
        let user = serde_json::to_string(&challenge.user.auth_id())?;
        let limit = format!("halogen.email_authentication.send:{}:{user}", challenge.panel);
        if let Err(too_many) = rate_limit::attempt(&limit, SEND_LIMIT).await? {
            let retry_after = u64::try_from(too_many.retry_after().as_millis().div_ceil(1000)).unwrap_or(u64::MAX);
            return Ok(Prepared::Throttled { retry_after });
        }

        let code = generate_code()?;
        let expires_at = laravel::now()
            .checked_add(self.code_expiry)
            .map_err(|error| laravel::Error::msg(format!("the email code's expiry is out of range: {error}")))?;
        let stored = StoredCode {
            hash: hash::make(&code).await?.into_string(),
            expires_at: expires_at.timestamp(),
        };
        let key = challenge.cache_key("email_authentication.code")?;
        let expiry = self.code_expiry;
        cache::lock(&format!("{key}:lock"), LOCK_SECONDS.seconds())?
            .block(LOCK_SECONDS.seconds())
            .get(async || cache::put(&key, &stored, expiry).await)
            .await?;
        let minutes = crate::time::exact(self.code_expiry).as_secs().div_ceil(60);
        mail::to(challenge.user)
            .queue(EmailAuthenticationCode {
                code,
                expires_in_minutes: u32::try_from(minutes).unwrap_or(u32::MAX),
            })
            .await?;
        Ok(Prepared::CodeSent)
    }
}

impl<U: HasEmailAuthentication> MultiFactorAuthenticationProvider<U> for EmailAuthentication<U>
where
    for<'a> &'a U: Into<Address>,
{
    fn id(&self) -> &'static str {
        "email"
    }

    fn is_enabled(&self, user: &U) -> bool {
        user.has_email_authentication()
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code { length: DIGITS }
    }

    fn find_user<'a>(&'a self, id: U::Id) -> BoxFuture<'a, Option<U>> {
        Box::pin(U::find_for_multi_factor_authentication(id))
    }

    fn prepare<'a>(&'a self, challenge: Challenge<'a, U>) -> BoxFuture<'a, Prepared> {
        Box::pin(self.send_code(challenge))
    }

    fn verify<'a>(&'a self, challenge: Challenge<'a, U>, answer: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(self.verify_code(challenge, answer))
    }

    fn disable<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, ()> {
        Box::pin(user.save_email_authentication(false))
    }
}

/// Six digits from the OS's secure random source, each code as likely as any other.
fn generate_code() -> laravel::Result<String> {
    // The largest multiple of a million that fits in a `u32`: a draw at or above it would favor the
    // lower codes, so it draws again.
    const LIMIT: u32 = u32::MAX - u32::MAX % 1_000_000;
    loop {
        let mut bytes = [0; 4];
        getrandom::fill(&mut bytes).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let draw = u32::from_le_bytes(bytes);
        if draw < LIMIT {
            return Ok(format!("{:06}", draw % 1_000_000));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_six_digits() {
        let codes: Vec<_> = (0..50).map(|_| generate_code().unwrap()).collect();
        assert!(
            codes
                .iter()
                .all(|code| code.len() == 6 && code.bytes().all(|byte| byte.is_ascii_digit()))
        );
        assert!(codes.iter().any(|code| code != &codes[0]));
    }
}
