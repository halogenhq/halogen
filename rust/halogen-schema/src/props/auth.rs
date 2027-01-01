use serde::{Deserialize, Serialize};

use super::SharedProps;
use crate::components::present;
use crate::{Action, Form, Icon};

/// The props of the login page, `Halogen/Auth/Login`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthLoginProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The login form: the panel's login page's, its login, password and "Remember me" unless the page
    /// sets others. Absent with `url` on a panel without a password login, which shows its other buttons
    /// alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<Form>,
    /// Where the form posts. Absent without `form`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The panel's limit in seconds, which logged the user out because they weren't active for as long.
    /// Only until the next login.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout: Option<u64>,
    /// Whether the user's login reached the panel's limit on how long one lasts. Only until the next login.
    #[serde(default, skip_serializing_if = "crate::components::is_false")]
    pub has_expired: bool,
    /// The page that asks for a link to reset a forgotten password, when the panel has one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub request_password_reset_url: Option<Option<String>>,
    /// Where a passkey signs the user in, when the panel offers it: a `GET` answers the WebAuthn
    /// request options as JSON, `{"publicKey": ..}`, and a `POST` takes the assertion as
    /// `credential` with `remember`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub passkey_login_url: Option<Option<String>>,
    /// The sign-up page, when the panel has a registration.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub registration_url: Option<Option<String>>,
    /// The buttons of the providers that the social login offers and the application configured, in
    /// order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub social_providers: Vec<SocialLoginProvider>,
}

/// A provider that the login page offers a button for, as in "Continue with GitHub".
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SocialLoginProvider {
    /// The provider's name, such as `github`.
    pub name: String,
    /// The provider's name on its button, such as `GitHub`.
    pub label: String,
    /// The button's icon.
    pub icon: Option<Icon>,
    /// Where the button leads: the panel's redirect to the provider.
    pub url: String,
}

/// The props of the sign-up page, `Halogen/Auth/Register`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthRegisterProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The sign-up form: the name, the login, the password and its confirmation, unless the page sets
    /// others.
    #[serde(default)]
    pub form: Form,
    /// Where the form posts.
    #[serde(default)]
    pub url: String,
    /// Where those who have an account log in, which the page links to: the panel's login page, or the
    /// panel's own path, where the application's login page takes a guest.
    #[serde(default)]
    pub login_url: String,
}

/// The props of the page that asks for the email address of the account whose password to reset,
/// `Halogen/Auth/RequestPasswordReset`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthRequestPasswordResetProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The form, which asks for the email address unless the page sets other fields.
    #[serde(default)]
    pub form: Form,
    /// Where the form posts.
    #[serde(default)]
    pub url: String,
    /// The login page, which the page links back to.
    #[serde(default)]
    pub login_url: String,
}

/// The props of the page that sets a new password, `Halogen/Auth/ResetPassword`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthResetPasswordProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The form: the email address, read-only, the new password and its confirmation, unless the page
    /// sets other fields.
    #[serde(default)]
    pub form: Form,
    /// Where the form posts, with the token.
    #[serde(default)]
    pub url: String,
    /// The token of the link that opened the page.
    #[serde(default)]
    pub token: String,
    /// The email address that the link was sent to, from the link.
    #[serde(default)]
    pub email: String,
    /// Whether the link no longer works: it was used, replaced or is over an hour old.
    #[serde(default)]
    pub is_expired: bool,
    /// The page that asks for a new link, which an expired link's page offers.
    #[serde(default)]
    pub request_password_reset_url: String,
}

/// The props of the prompt to verify the user's email address, `Halogen/Auth/EmailVerificationPrompt`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthEmailVerificationPromptProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The address that the verification link goes to.
    #[serde(default)]
    pub email: String,
}

/// The props of the second step of a login, `Halogen/Auth/MultiFactorChallenge`, which asks for a
/// code or a passkey once the password passed, or of a session logged in elsewhere that hasn't met
/// the challenge yet.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthMultiFactorChallengeProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// The providers that the user turned on, in the panel's order, which the page offers a choice
    /// between when there are several.
    #[serde(default)]
    pub providers: Vec<MultiFactorChallengeProvider>,
    /// The provider that the challenge asks for, by its ID.
    #[serde(default)]
    pub provider: String,
    /// Where the answer posts, as `{ provider, code }` or `{ recovery_code }`.
    #[serde(default)]
    pub url: String,
    /// Where "Send a new code" posts, when the provider sends its codes, as email authentication does.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub resend_url: Option<Option<String>>,
    /// The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`,
    /// when the provider is a passkey.
    #[serde(default, deserialize_with = "present")]
    pub passkey_options: Option<serde_json::Value>,
    /// Whether the user may answer with one of their recovery codes instead.
    #[serde(default)]
    pub has_recovery: bool,
    /// Whether the user is logged in already, as after a login elsewhere in the application, so that
    /// the page offers to log out rather than to go back to the login page.
    #[serde(default)]
    pub is_logged_in: bool,
    /// The login page, which a user who isn't logged in yet may go back to.
    #[serde(default)]
    pub login_url: String,
}

/// The props of the confirm page, `Halogen/Auth/ConfirmPassword`, which an action that requires a
/// password confirmation leads to: it asks for the user's password, or for their second factor when
/// they turned one on.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthConfirmPasswordProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// How the user confirms it's them.
    #[serde(flatten)]
    pub confirmation: PasswordConfirmation,
}

/// How a user confirms it's them: with their password, or with their second factor when they turned one
/// on. The confirm page has it among its props, and answers it alone to a request that expects JSON and
/// isn't an Inertia visit, which the dialog over an action that asks for a confirmation makes.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PasswordConfirmation {
    /// Where the answer posts, as `{ password }`, or `{ provider, code }` or `{ recovery_code }` for a
    /// second factor. A wrong one's error names the field that it sent. A right one gets a `201`
    /// without a body when the request expects JSON and isn't an Inertia visit, and a redirect
    /// otherwise.
    #[serde(default)]
    pub url: String,
    /// The second factors that the user turned on, in the panel's order, which the page asks for
    /// instead of the password, and offers a choice between when there are several. None asks for the
    /// password.
    #[serde(default)]
    pub providers: Vec<MultiFactorChallengeProvider>,
    /// The second factor that the page asks for, by its ID, when the user has one.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub provider: Option<Option<String>>,
    /// Where "Send a new code" posts, when the provider sends its codes, as email authentication does.
    /// It answers as `url` does, with a `202`.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub resend_url: Option<Option<String>>,
    /// The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`,
    /// when the provider is a passkey.
    #[serde(default, deserialize_with = "present")]
    pub passkey_options: Option<serde_json::Value>,
    /// The page that the user returns to without confirming: the one the action ran from.
    #[serde(default)]
    pub cancel_url: String,
    /// Whether the user has a password, which the page asks for without a second factor. False for every
    /// user of a panel without a password login. With neither, the page offers to log in again, since a
    /// recent login then confirms it's them.
    pub has_password: bool,
    /// Whether the user may answer with one of their recovery codes instead.
    pub has_recovery: bool,
}

/// Whether the user confirmed it's them within the panel's timeout, from
/// `GET {passwordConfirmationUrl}/status`. The renderer asks before it runs an action that requires
/// it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PasswordConfirmationStatus {
    /// Whether an action that requires a confirmation runs without another.
    pub confirmed: bool,
}

/// How long the user stays logged in, from `GET {path}/idle` on a panel with an `idleTimeout` or a
/// `loginSecondsLeft`. Asking isn't an activity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IdleStatus {
    /// The whole seconds until the login ends if the user does nothing. Absent on a panel without an
    /// `idleTimeout`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_left: Option<u64>,
    /// The whole seconds until the login ends, whatever the user does. Absent on a panel without such a
    /// limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub login_seconds_left: Option<u64>,
}

/// A provider of a multi-factor challenge, as the page offers it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultiFactorChallengeProvider {
    /// The provider's ID, which the answer names.
    pub id: String,
    /// What the choice between providers calls it, such as "Authenticator app".
    pub label: String,
    /// What the user answers it with.
    pub input: MultiFactorChallengeInput,
}

/// What the user answers a provider's challenge with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum MultiFactorChallengeInput {
    /// A code of `length` digits.
    Code {
        /// How many digits the code has.
        length: u8,
    },
    /// An assertion of one of the user's passkeys.
    Passkey,
}

/// The props of the page that a user whom the panel requires multi-factor authentication of sees
/// until they turn a provider on, `Halogen/Auth/SetUpRequiredMultiFactorAuthentication`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthSetUpRequiredMultiFactorAuthenticationProps {
    /// The props that every page shares.
    #[serde(flatten)]
    pub shared: SharedProps,
    /// Each provider's state for the user, with its buttons, as the profile shows them.
    #[serde(default)]
    pub multi_factor_authentication: MultiFactorAuthenticationState,
    /// Where "Continue" leads once a provider is on: the page that the user asked for, or else the
    /// panel's home. None while the user has no provider on.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "serde_with::rust::double_option"
    )]
    pub continue_url: Option<Option<String>>,
}

/// The profile's section that deletes the user's account, which a recent confirmation of the user's
/// password or second factor comes before.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AccountDeletionState {
    /// The profile's own URL, where a `DELETE` deletes the account, then logs the user out and leads to
    /// the login page.
    pub url: String,
    /// Why the user may not delete their account, which the section shows in place of its button: the
    /// policy's reason, or that the user acts as another. Absent when they may.
    pub denial: Option<String>,
}

/// The profile's section of the devices that the user is logged in on.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DevicesState {
    /// The devices, this one first and then the last active. At most 50. Absent when the panel can't
    /// tell them, such as when the sessions aren't in the database.
    pub items: Option<Vec<Device>>,
    /// Where a `DELETE` with the user's `password` logs out every device but this one. Absent for a
    /// user without a password.
    pub logout_url: Option<String>,
    /// How many devices `items` leaves out.
    pub more: Option<u64>,
}

/// A session that the user is logged in with.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Device {
    /// The browser's name, such as `Firefox`, by the rules of `conformance/vectors/user-agents.json`.
    /// Absent when they name none.
    pub browser: Option<String>,
    /// The address of the session's last request.
    pub ip_address: Option<String>,
    /// Whether the session is the one that asks.
    pub is_current: bool,
    /// What the device is. Absent when its user agent doesn't say.
    pub kind: Option<DeviceKind>,
    /// When the user last opened a page or saved something with it, as an RFC 3339 instant. What a page
    /// loads by itself doesn't count.
    pub last_active_at: String,
    /// The operating system's name, such as `Windows`, by the same rules. Absent when they name none.
    pub system: Option<String>,
}

/// A computer, or a phone or a tablet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeviceKind {
    /// A computer.
    Desktop,
    /// A phone or a tablet.
    Mobile,
}

/// The user's multi-factor authentication, by provider, which the profile's section and the set-up
/// page show and change. A provider that the panel doesn't offer is left out.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultiFactorAuthenticationState {
    /// Codes from an authenticator app.
    pub app: Option<AppAuthenticationState>,
    /// Codes by email.
    pub email: Option<EmailAuthenticationState>,
    /// The user's passkeys.
    pub passkeys: Option<Vec<RegisteredPasskey>>,
    /// The host's and the plugins' own providers, in the panel's order, each with the actions that
    /// manage it for the user.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub providers: Vec<MultiFactorAuthenticationProviderState>,
    /// Whether the panel requires the user to keep a provider on.
    #[serde(default)]
    pub is_required: bool,
    /// The confirm page, which a user who hasn't confirmed it's them recently passes before they change
    /// a factor.
    pub confirm_url: String,
}

/// A provider of the host's or a plugin's own, such as codes by text message, as the user has it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MultiFactorAuthenticationProviderState {
    /// The provider's ID among the panel's providers, which its actions' URLs name.
    pub id: String,
    /// The provider's name, as the choice between providers shows it.
    pub label: String,
    /// Whether the user turned the provider on.
    pub is_enabled: bool,
    /// The actions that the user may run on the provider, such as setting it up or turning it off,
    /// which `POST {panel}/multi-factor-authentication/{id}/actions/{action}` runs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
}

/// The user's app authentication.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppAuthenticationState {
    /// Whether the user set an authenticator app up.
    pub is_enabled: bool,
    /// Whether the set-up gives recovery codes.
    pub is_recoverable: bool,
    /// Whether the user may replace their recovery codes with new ones.
    pub can_regenerate_recovery_codes: bool,
    /// How many unused recovery codes the user has.
    pub recovery_codes_remaining: u32,
    /// How many digits the app's codes have.
    pub code_length: u8,
}

/// The user's email authentication.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EmailAuthenticationState {
    /// Whether the user turned codes by email on.
    pub is_enabled: bool,
    /// How many digits the mailed codes have.
    pub code_length: u8,
}

/// A new secret for the user's authenticator app, which `GET {panel}/multi-factor-authentication/app/create`
/// answers, and which the set-up shows as a QR code of its URL until a code confirms it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppAuthenticationSecret {
    /// The secret, in base32, which the user may type into the app.
    pub secret: String,
    /// Its `otpauth://` URL, which the QR code holds.
    pub url: String,
}

/// A passkey that the user registered.
#[serde_with::skip_serializing_none]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegisteredPasskey {
    /// The credential's ID, which removing it names.
    pub id: String,
    /// What the user called it.
    pub name: String,
    /// When the user registered it, as an RFC 3339 instant.
    pub created_at: String,
    /// When it last passed a challenge.
    pub last_used_at: Option<String>,
}
