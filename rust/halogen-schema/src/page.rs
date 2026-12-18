use std::fmt;

use serde::{Deserialize, Serialize};

/// A page of the panel that every renderer provides, which serializes as its Inertia component's
/// name, such as `Halogen/Resources/Index`, and has its props type, such as `ResourcesIndexProps`.
/// A host's custom page keeps the name it registers, which is none of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PageComponent {
    /// The login form.
    #[serde(rename = "Halogen/Auth/Login")]
    AuthLogin,
    /// The form that asks for the email address of the account whose password to reset.
    #[serde(rename = "Halogen/Auth/RequestPasswordReset")]
    AuthRequestPasswordReset,
    /// The form that sets a new password, which the reset link opens.
    #[serde(rename = "Halogen/Auth/ResetPassword")]
    AuthResetPassword,
    /// The form where guests sign up.
    #[serde(rename = "Halogen/Auth/Register")]
    AuthRegister,
    /// The prompt to verify the user's email address.
    #[serde(rename = "Halogen/Auth/EmailVerificationPrompt")]
    AuthEmailVerificationPrompt,
    /// The second step of a login, which asks for a code or a passkey.
    #[serde(rename = "Halogen/Auth/MultiFactorChallenge")]
    AuthMultiFactorChallenge,
    /// The page that a user whom the panel requires multi-factor authentication of sets it up on.
    #[serde(rename = "Halogen/Auth/SetUpRequiredMultiFactorAuthentication")]
    AuthSetUpRequiredMultiFactorAuthentication,
    /// The page where a logged-in user confirms it's them, with their password or their second factor,
    /// before an action that requires it.
    #[serde(rename = "Halogen/Auth/ConfirmPassword")]
    AuthConfirmPassword,
    /// The panel's home page, with its dashboard's widgets.
    #[serde(rename = "Halogen/Dashboard")]
    Dashboard,
    /// The page of a visit that failed, such as to a record that doesn't exist.
    #[serde(rename = "Halogen/Error")]
    Error,
    /// A schema page, such as the panel's settings.
    #[serde(rename = "Halogen/Pages/Show")]
    PagesShow,
    /// A resource's list.
    #[serde(rename = "Halogen/Resources/Index")]
    ResourcesIndex,
    /// A resource's create page.
    #[serde(rename = "Halogen/Resources/Create")]
    ResourcesCreate,
    /// A record's edit page.
    #[serde(rename = "Halogen/Resources/Edit")]
    ResourcesEdit,
    /// A record's View page.
    #[serde(rename = "Halogen/Resources/View")]
    ResourcesView,
    /// A record's page of its related records, where one of its relation managers shows alone.
    #[serde(rename = "Halogen/Resources/Related")]
    ResourcesRelated,
    /// The panel's activity log, as a table that filters, searches and expands its entries.
    #[serde(rename = "Halogen/Activity/Index")]
    ActivityIndex,
    /// The consent page, where a logged-in user lets an MCP client act as them.
    #[serde(rename = "Halogen/OAuth/Authorize")]
    OauthAuthorize,
    /// The screens that the assistant composed and the users saved.
    #[serde(rename = "Halogen/Screens/Index")]
    ScreensIndex,
    /// A screen, a saved one or one of a conversation.
    #[serde(rename = "Halogen/Screens/Show")]
    ScreensShow,
}

impl PageComponent {
    /// Every page, in the order of the enum, as a renderer must provide them.
    pub const ALL: [Self; 20] = [
        Self::AuthLogin,
        Self::AuthRequestPasswordReset,
        Self::AuthResetPassword,
        Self::AuthRegister,
        Self::AuthEmailVerificationPrompt,
        Self::AuthMultiFactorChallenge,
        Self::AuthSetUpRequiredMultiFactorAuthentication,
        Self::AuthConfirmPassword,
        Self::Dashboard,
        Self::Error,
        Self::PagesShow,
        Self::ResourcesIndex,
        Self::ResourcesCreate,
        Self::ResourcesEdit,
        Self::ResourcesView,
        Self::ResourcesRelated,
        Self::ActivityIndex,
        Self::OauthAuthorize,
        Self::ScreensIndex,
        Self::ScreensShow,
    ];

    /// The Inertia component's name, such as `Halogen/Resources/Index`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AuthLogin => "Halogen/Auth/Login",
            Self::AuthRequestPasswordReset => "Halogen/Auth/RequestPasswordReset",
            Self::AuthResetPassword => "Halogen/Auth/ResetPassword",
            Self::AuthRegister => "Halogen/Auth/Register",
            Self::AuthEmailVerificationPrompt => "Halogen/Auth/EmailVerificationPrompt",
            Self::AuthMultiFactorChallenge => "Halogen/Auth/MultiFactorChallenge",
            Self::AuthSetUpRequiredMultiFactorAuthentication => "Halogen/Auth/SetUpRequiredMultiFactorAuthentication",
            Self::AuthConfirmPassword => "Halogen/Auth/ConfirmPassword",
            Self::Dashboard => "Halogen/Dashboard",
            Self::Error => "Halogen/Error",
            Self::PagesShow => "Halogen/Pages/Show",
            Self::ResourcesIndex => "Halogen/Resources/Index",
            Self::ResourcesCreate => "Halogen/Resources/Create",
            Self::ResourcesEdit => "Halogen/Resources/Edit",
            Self::ResourcesView => "Halogen/Resources/View",
            Self::ResourcesRelated => "Halogen/Resources/Related",
            Self::ActivityIndex => "Halogen/Activity/Index",
            Self::OauthAuthorize => "Halogen/OAuth/Authorize",
            Self::ScreensIndex => "Halogen/Screens/Index",
            Self::ScreensShow => "Halogen/Screens/Show",
        }
    }
}

impl fmt::Display for PageComponent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The name that a page renders under, as `inertia::render(PageComponent::ResourcesIndex, ..)`
/// takes it.
impl From<PageComponent> for String {
    fn from(page: PageComponent) -> Self {
        page.as_str().to_owned()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::tests::round_trip;

    #[test]
    fn a_page_serializes_as_its_component_name() {
        for page in PageComponent::ALL {
            assert_eq!(round_trip(page), json!(page.as_str()));
            assert_eq!(String::from(page), page.to_string());
        }
        assert!(serde_json::from_value::<PageComponent>(json!("Reports/Show")).is_err());
    }
}
