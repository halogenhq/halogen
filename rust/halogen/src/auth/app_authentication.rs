//! App authentication: time-based codes (TOTP, RFC 6238) from an authenticator app, with recovery
//! codes for a lost device.
//!
//! The secret is 160 bits (RFC 4226 §4), from [`Secret::generate`], and stays encrypted in the
//! user's row. A code is SHA-1, 6 digits and 30 seconds, as every authenticator app reads an
//! `otpauth://` URL, checked one period either side of [`laravel::now`]. A code passes once: its
//! step goes into the user's row through a conditional update, which accepts only a step later than
//! the last one accepted, so that the same code, or an older one, fails afterwards, also on another
//! server and from a request that runs at the same time.

use std::borrow::Cow;
use std::marker::PhantomData;

use laravel::auth::Authenticatable;
use laravel::hash;
use totp_rs::{Algorithm, Builder, Secret, Totp};

use crate::auth::{Challenge, ChallengeInput, MultiFactorAuthenticationProvider, Prepared};
use crate::resource::BoxFuture;

/// The digits of a code, which every authenticator app shows.
const DIGITS: u8 = 6;

/// The seconds that a code lasts.
const PERIOD: u64 = 30;

/// The periods either side of the current one whose codes still pass, for a clock that drifts or a
/// code typed as it turned. There is no opt-out (D12).
const SKEW: u16 = 1;

/// A user whose authenticator app makes the codes of a panel's [`AppAuthentication`], as Filament's
/// `HasAppAuthentication` contract.
///
/// `#[derive(HasAppAuthentication)]` implements it on a `#[model]` user with typed queries of the
/// model. The model needs `app_authentication_secret: Option<Encrypted<String>>` and
/// `app_authentication_last_step: Option<i64>`, both `#[serde(skip)]`, and an `email`, which names
/// the account in the app:
///
/// ```ignore
/// #[model]
/// #[derive(Authenticatable, HasAppAuthentication)]
/// pub struct User {
///     pub id: i64,
///     pub email: String,
///     #[serde(skip)]
///     pub app_authentication_secret: Option<Encrypted<String>>,
///     #[serde(skip)]
///     pub app_authentication_last_step: Option<i64>,
///     // ..
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no authenticator app",
    note = "derive `HasAppAuthentication` on the `#[model]` user, with `app_authentication_secret: Option<Encrypted<String>>` and `app_authentication_last_step: Option<i64>`, both `#[serde(skip)]`"
)]
pub trait HasAppAuthentication: Authenticatable + Sized {
    /// The user's secret, in base32, or `None` while app authentication is off.
    fn app_authentication_secret(&self) -> Option<&str>;

    /// The account's name in the authenticator app, the user's email.
    fn app_authentication_holder_name(&self) -> &str;

    /// Stores `secret`, encrypted, or `None` to turn app authentication off, and forgets the last
    /// accepted step, which belonged to the previous secret.
    fn save_app_authentication_secret(
        &mut self,
        secret: Option<String>,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Records `step` as the last accepted one, and says whether it is later than the one before:
    /// a single update of the user's row, filtered on its last step being null or lower, which
    /// accepts when it changed the row, so that of two requests with the same code one passes.
    fn accept_app_authentication_step(&self, step: i64) -> impl Future<Output = laravel::Result<bool>> + Send;

    /// The user with the ID `id`, read again from the database.
    fn find_for_multi_factor_authentication(id: Self::Id)
    -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// A user whose recovery codes stand in for their authenticator app once each, as Filament's
/// `HasAppAuthenticationRecovery` contract.
///
/// `#[derive(HasAppAuthenticationRecovery)]` implements it on a `#[model]` user, which needs
/// `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>`, `#[serde(skip)]`. The list
/// holds each code's [`hash::make`] hash, encrypted as a whole.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no recovery codes",
    note = "derive `HasAppAuthenticationRecovery` on the `#[model]` user, with `app_authentication_recovery_codes: Option<Encrypted<Vec<String>>>`, `#[serde(skip)]`"
)]
pub trait HasAppAuthenticationRecovery: HasAppAuthentication {
    /// The hashes of the user's unused recovery codes.
    fn app_authentication_recovery_codes(&self) -> Option<&[String]>;

    /// Stores the hashes `codes`, encrypted, or `None` to remove every code.
    fn save_app_authentication_recovery_codes(
        &mut self,
        codes: Option<Vec<String>>,
    ) -> impl Future<Output = laravel::Result<()>> + Send;

    /// Whether `code` is one of the user's unused recovery codes, which it spends: the user's row is
    /// read again with `lock_for_update` inside a transaction, and saved without the code's hash, so
    /// that of two requests with the same code one passes.
    fn consume_app_authentication_recovery_code<'a>(
        &'a self,
        code: &'a str,
    ) -> impl Future<Output = laravel::Result<bool>> + Send + 'a;
}

/// The hashes of `codes` that remain once `code` is spent, or `None` when no hash matches it. The
/// code that `#[derive(HasAppAuthenticationRecovery)]` generates saves them.
pub async fn remaining_recovery_codes(codes: Option<&[String]>, code: &str) -> Option<Vec<String>> {
    let codes = codes?;
    let code = code.trim();
    if code.is_empty() {
        return None;
    }
    for (index, hash) in codes.iter().enumerate() {
        if hash::check(code, hash).await {
            let mut remaining = codes.to_vec();
            remaining.remove(index);
            return Some(remaining);
        }
    }
    None
}

/// The recovery codes' functions of a user type that has them, which
/// [`recoverable`](AppAuthentication::recoverable) keeps, as a panel's app authentication doesn't
/// require them of its user type.
struct Recovery<U> {
    codes: for<'a> fn(&'a U) -> Option<&'a [String]>,
    save: for<'a> fn(&'a mut U, Option<Vec<String>>) -> BoxFuture<'a, ()>,
    consume: for<'a> fn(&'a U, &'a str) -> BoxFuture<'a, bool>,
}

/// A panel's app authentication: codes from an authenticator app, such as 1Password or Google
/// Authenticator, which the user sets up on their profile by scanning a QR code.
///
/// ```ignore
/// AppAuthentication::new().recoverable().recovery_code_count(10)
/// ```
pub struct AppAuthentication<U> {
    recovery: Option<Recovery<U>>,
    recovery_code_count: usize,
    regenerable_recovery_codes: bool,
    brand_name: Option<Cow<'static, str>>,
    user: PhantomData<fn() -> U>,
}

impl<U> std::fmt::Debug for AppAuthentication<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AppAuthentication")
            .field("recovery_code_count", &self.recovery_code_count)
            .field("regenerable_recovery_codes", &self.regenerable_recovery_codes)
            .finish_non_exhaustive()
    }
}

impl<U: HasAppAuthentication> Default for AppAuthentication<U> {
    fn default() -> Self {
        Self::new()
    }
}

impl<U: HasAppAuthentication> AppAuthentication<U> {
    /// App authentication without recovery codes, named in the app by the panel's brand.
    pub fn new() -> Self {
        Self {
            recovery: None,
            recovery_code_count: 8,
            regenerable_recovery_codes: true,
            brand_name: None,
            user: PhantomData,
        }
    }

    /// Gives the user recovery codes as they set app authentication up, each of which passes the
    /// challenge once in place of a code, for a user who lost their device.
    pub fn recoverable(mut self) -> Self
    where
        U: HasAppAuthenticationRecovery,
    {
        self.recovery = Some(Recovery {
            codes: U::app_authentication_recovery_codes,
            save: |user, codes| Box::pin(user.save_app_authentication_recovery_codes(codes)),
            consume: |user, code| Box::pin(user.consume_app_authentication_recovery_code(code)),
        });
        self
    }

    /// Gives the user `count` recovery codes rather than 8.
    pub fn recovery_code_count(mut self, count: usize) -> Self {
        self.recovery_code_count = count;
        self
    }

    /// Keeps the user from replacing their recovery codes with new ones, as Filament's
    /// `regenerableRecoveryCodes(false)`.
    pub fn without_recovery_code_regeneration(mut self) -> Self {
        self.regenerable_recovery_codes = false;
        self
    }

    /// Names the account's issuer in the authenticator app, rather than the panel's brand.
    pub fn brand_name(mut self, brand_name: impl Into<Cow<'static, str>>) -> Self {
        self.brand_name = Some(brand_name.into());
        self
    }

    /// Whether the user gets recovery codes.
    pub fn is_recoverable(&self) -> bool {
        self.recovery.is_some()
    }

    /// Whether the user may replace their recovery codes with new ones.
    pub fn can_regenerate_recovery_codes(&self) -> bool {
        self.recovery.is_some() && self.regenerable_recovery_codes
    }

    /// A new secret, in base32, which the user's app reads from [`url`](Self::url) before they
    /// confirm it with a code.
    pub fn generate_secret() -> String {
        Secret::generate().to_base32()
    }

    /// The `otpauth://` URL of `secret` for `user`, which the set-up shows as a QR code: the account
    /// is the user's [holder name](HasAppAuthentication::app_authentication_holder_name), and the
    /// issuer this provider's brand name, or else `panel_brand`.
    ///
    /// # Errors
    ///
    /// Fails for a secret that isn't base32, or a name with a `:`, which the URL can't hold.
    pub fn url(&self, user: &U, secret: &str, panel_brand: &str) -> laravel::Result<String> {
        let issuer = self.brand_name.as_deref().unwrap_or(panel_brand);
        let totp = totp(secret, Some((issuer, user.app_authentication_holder_name())))?;
        totp.to_url().map_err(|error| laravel::Error::msg(error.to_string()))
    }

    /// The step at which `code` matches `secret` now, if it does: the set-up checks the code that
    /// confirms a secret before it saves the secret, then [accepts](HasAppAuthentication::accept_app_authentication_step)
    /// the step, so that the code doesn't pass a challenge too.
    ///
    /// # Errors
    ///
    /// Fails for a secret that isn't base32.
    pub fn matching_step(secret: &str, code: &str) -> laravel::Result<Option<i64>> {
        matching_step_at(secret, code, laravel::now().timestamp())
    }

    /// The code of `secret` at `time`, as the user's app shows it, which tests type into the
    /// challenge.
    ///
    /// # Errors
    ///
    /// Fails for a secret that isn't base32.
    pub fn code_at(secret: &str, time: laravel::time::Timestamp) -> laravel::Result<String> {
        let time = u64::try_from(time.as_second()).map_err(|error| laravel::Error::msg(error.to_string()))?;
        Ok(totp(secret, None)?.generate(time).to_string())
    }

    /// Whether `code` is the user's code now and later than the last one they used, which it
    /// spends.
    ///
    /// # Errors
    ///
    /// Fails when the user's row can't be written.
    pub async fn verify_code(&self, user: &U, code: &str) -> laravel::Result<bool> {
        let Some(secret) = user.app_authentication_secret() else {
            return Ok(false);
        };
        match Self::matching_step(secret, code)? {
            Some(step) => user.accept_app_authentication_step(step).await,
            None => Ok(false),
        }
    }

    /// New recovery codes, as the user copies them: ten letters and digits, a dash, and ten more.
    pub fn generate_recovery_codes(&self) -> Vec<String> {
        (0..self.recovery_code_count)
            .map(|_| format!("{}-{}", laravel::str::random(10), laravel::str::random(10)))
            .collect()
    }

    /// Stores the hashes of `codes` as the user's recovery codes, in place of any they had. Does
    /// nothing without [`recoverable`](Self::recoverable).
    ///
    /// # Errors
    ///
    /// Fails when a code can't be hashed or the user's row can't be written.
    pub async fn save_recovery_codes(&self, user: &mut U, codes: &[String]) -> laravel::Result<()> {
        let Some(recovery) = &self.recovery else {
            return Ok(());
        };
        let mut hashes = Vec::with_capacity(codes.len());
        for code in codes {
            hashes.push(hash::make(code).await?.into_string());
        }
        (recovery.save)(user, Some(hashes)).await
    }

    /// How many unused recovery codes the user has.
    pub fn remaining_recovery_codes(&self, user: &U) -> usize {
        self.recovery
            .as_ref()
            .and_then(|recovery| (recovery.codes)(user))
            .map_or(0, <[String]>::len)
    }

    /// Whether `code` is one of the user's unused recovery codes, which it spends.
    ///
    /// # Errors
    ///
    /// Fails when the user's row can't be read or written.
    pub async fn verify_recovery_code(&self, user: &U, code: &str) -> laravel::Result<bool> {
        match &self.recovery {
            Some(recovery) => (recovery.consume)(user, code).await,
            None => Ok(false),
        }
    }
}

impl<U: HasAppAuthentication> MultiFactorAuthenticationProvider<U> for AppAuthentication<U> {
    fn id(&self) -> &'static str {
        "app"
    }

    fn is_enabled(&self, user: &U) -> bool {
        user.app_authentication_secret()
            .is_some_and(|secret| !secret.is_empty())
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code { length: DIGITS }
    }

    fn find_user<'a>(&'a self, id: U::Id) -> BoxFuture<'a, Option<U>> {
        Box::pin(U::find_for_multi_factor_authentication(id))
    }

    fn prepare<'a>(&'a self, _: Challenge<'a, U>) -> BoxFuture<'a, Prepared> {
        Box::pin(async { Ok(Prepared::Ready) })
    }

    fn verify<'a>(&'a self, challenge: Challenge<'a, U>, answer: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(self.verify_code(challenge.user, answer))
    }

    fn disable<'a>(&'a self, user: &'a mut U) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            user.save_app_authentication_secret(None).await?;
            if let Some(recovery) = &self.recovery {
                (recovery.save)(user, None).await?;
            }
            Ok(())
        })
    }
}

/// The step at which `code` matches `secret` at `time`, or the step before or after it.
fn matching_step_at(secret: &str, code: &str, time: laravel::time::Timestamp) -> laravel::Result<Option<i64>> {
    let time = u64::try_from(time.as_second()).unwrap_or_default();
    let step = totp(secret, None)?.check(code.trim(), time);
    Ok(step.and_then(|step| i64::try_from(step).ok()))
}

/// The TOTP of `secret`, a base32 string, with the issuer and the account of its URL.
fn totp(secret: &str, names: Option<(&str, &str)>) -> laravel::Result<Totp> {
    let secret = Secret::try_from_base32(secret).map_err(|error| laravel::Error::msg(error.to_string()))?;
    let builder = Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(DIGITS)
        .with_skew(SKEW)
        .with_step_duration(PERIOD)
        .with_secret(secret);
    let builder = match names {
        Some((issuer, account)) => builder.with_issuer(Some(issuer)).with_account_name(account),
        None => builder,
    };
    builder.build().map_err(|error| laravel::Error::msg(error.to_string()))
}

#[cfg(test)]
mod tests {
    use laravel::time::Timestamp;

    use super::*;

    /// RFC 6238's SHA-1 seed, `12345678901234567890`, in base32.
    const RFC_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

    #[test]
    fn a_generated_secret_has_160_bits() {
        let secret = Secret::try_from_base32(Secret::generate().to_base32()).unwrap();
        assert_eq!(secret.as_bytes().len(), 20);
    }

    #[test]
    fn codes_follow_rfc_6238() {
        // RFC 6238, Appendix B: 94287082 at 59 s and 07081804 at 1111111109 s, in 8 digits, so the
        // 6-digit codes are their last six.
        let at = |seconds| Timestamp::from_second(seconds).unwrap();
        type App = AppAuthentication<Never>;
        assert_eq!(App::code_at(RFC_SECRET, at(59)).unwrap(), "287082");
        assert_eq!(App::code_at(RFC_SECRET, at(1_111_111_109)).unwrap(), "081804");
    }

    #[test]
    fn a_code_matches_its_step_and_the_ones_beside_it() {
        type App = AppAuthentication<Never>;
        let at = |step: i64| Timestamp::from_second(step * 30).unwrap();
        let now = at(57_000_000);
        let matching = |step| matching_step_at(RFC_SECRET, &App::code_at(RFC_SECRET, at(step)).unwrap(), now).unwrap();
        assert_eq!(matching(57_000_000), Some(57_000_000));
        assert_eq!(matching(56_999_999), Some(56_999_999));
        assert_eq!(matching(57_000_001), Some(57_000_001));
        assert_eq!(matching(56_999_998), None);
        assert_eq!(matching_step_at(RFC_SECRET, "12345", now).unwrap(), None);
    }

    #[test]
    fn the_url_names_the_brand_and_the_account() {
        let app = AppAuthentication::<Never>::new().brand_name("The Forge");
        let url = app.url(&Never, RFC_SECRET, "Admin").unwrap();
        assert!(
            url.starts_with("otpauth://totp/The%20Forge:editor%40example.com?"),
            "{url}"
        );
        assert!(url.contains("secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"), "{url}");
        assert!(url.contains("issuer=The%20Forge"), "{url}");
    }

    #[test]
    fn recovery_codes_are_two_runs_of_ten() {
        let codes = AppAuthentication::<Never>::new()
            .recovery_code_count(3)
            .generate_recovery_codes();
        assert_eq!(codes.len(), 3);
        assert!(codes.iter().all(|code| code.len() == 21 && code.as_bytes()[10] == b'-'));
        assert_ne!(codes[0], codes[1]);
    }

    /// A user type for the pure parts, which never reach the database.
    #[derive(Clone)]
    struct Never;

    impl Authenticatable for Never {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            0
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    impl HasAppAuthentication for Never {
        fn app_authentication_secret(&self) -> Option<&str> {
            Some(RFC_SECRET)
        }

        fn app_authentication_holder_name(&self) -> &str {
            "editor@example.com"
        }

        async fn save_app_authentication_secret(&mut self, _: Option<String>) -> laravel::Result<()> {
            unreachable!()
        }

        async fn accept_app_authentication_step(&self, _: i64) -> laravel::Result<bool> {
            unreachable!()
        }

        async fn find_for_multi_factor_authentication(_: i64) -> laravel::Result<Option<Self>> {
            unreachable!()
        }
    }
}
