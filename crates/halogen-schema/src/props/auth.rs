//! The props of the login pages.

use serde::{Deserialize, Serialize};
#[cfg(test)]
use ts_rs::TS;

use super::SharedProps;

/// The props of the login page, `Halogen/Auth/Login`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthLoginProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// Whether the panel lets users reset a forgotten password.
    #[serde(default)]
    pub can_reset_password: bool,
}

/// The props of the page that asks for the login of the account whose password to reset,
/// `Halogen/Auth/RequestPasswordReset`: the shared ones alone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(deny_unknown_fields)]
pub struct AuthRequestPasswordResetProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
}

/// The props of the page that sets a new password, `Halogen/Auth/ResetPassword`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthResetPasswordProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// The token of the link that opened the page.
    #[serde(default)]
    pub token: String,
    /// The login of the account that the link resets, from the link.
    #[serde(default)]
    pub login: String,
    /// Whether the link no longer works: it was used, replaced or is over an hour old.
    #[serde(default)]
    pub is_expired: bool,
}

/// The props of the prompt to verify the user's email address, `Halogen/Auth/EmailVerificationPrompt`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(deny_unknown_fields)]
pub struct AuthEmailVerificationPromptProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// The address that the verification link goes to.
    #[serde(default)]
    pub email: String,
}
