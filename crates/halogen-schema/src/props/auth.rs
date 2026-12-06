//! The props of the login pages.

use serde::{Deserialize, Serialize};
#[cfg(test)]
use ts_rs::TS;

use super::SharedProps;
use crate::Form;

/// The props of the login page, `Halogen/Auth/Login`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthLoginProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// The login form: the panel's login page's, its login, password and "Remember me" unless the page
    /// sets others.
    #[serde(default)]
    pub form: Form,
    /// Where the form posts.
    #[serde(default)]
    pub url: String,
    /// The page that asks for a link to reset a forgotten password, when the panel has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_password_reset_url: Option<String>,
}

/// The props of the page that asks for the login of the account whose password to reset,
/// `Halogen/Auth/RequestPasswordReset`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthRequestPasswordResetProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// The form, which asks for the login unless the page sets other fields.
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
#[cfg_attr(test, derive(TS))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AuthResetPasswordProps {
    /// The props that every page shares, which the TypeScript leaves to Inertia's `sharedPageProps`.
    #[serde(flatten)]
    #[cfg_attr(test, ts(skip))]
    pub shared: SharedProps,
    /// The form: the login, read-only, the new password and its confirmation, unless the page sets
    /// other fields.
    #[serde(default)]
    pub form: Form,
    /// Where the form posts, with the token.
    #[serde(default)]
    pub url: String,
    /// The token of the link that opened the page.
    #[serde(default)]
    pub token: String,
    /// The login of the account that the link resets, from the link.
    #[serde(default)]
    pub login: String,
    /// Whether the link no longer works: it was used, replaced or is over an hour old.
    #[serde(default)]
    pub is_expired: bool,
    /// The page that asks for a new link, which an expired link's page offers.
    #[serde(default)]
    pub request_password_reset_url: String,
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
