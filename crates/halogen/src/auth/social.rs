//! Social login, which [`Panel::social_login`](crate::Panel::social_login) adds: the login page offers
//! a button for each [`Provider`] whose OAuth client the application configured, which logs the user
//! in through `laravel::auth::social`.

use std::borrow::Cow;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::social;
use laravel::routing::Router;

use crate::http::PanelUser;
use crate::i18n::Label;
use crate::panel::AnyPanel;
use crate::schema::{self, Icon};

/// A provider that the login page offers, by its name in `laravel::auth::social`, such as `github`,
/// as Filament's `Provider::make('github')`:
///
/// ```ignore
/// Panel::new(AdminPolicy::view_panel).social_login([Provider::github(), Provider::new("gitlab").label("GitLab")])
/// ```
///
/// Its button shows only once the provider's client ID and secret are set, such as `GITHUB_CLIENT_ID`
/// and `GITHUB_CLIENT_SECRET`. The provider sends the user back to `{panel}/auth/{name}/callback`,
/// which the provider's `*_REDIRECT_URI` names, such as `GITHUB_REDIRECT_URI=/admin/auth/github/callback`.
#[derive(Debug, Clone)]
pub struct Provider {
    pub(crate) name: Cow<'static, str>,
    label: ProviderLabel,
    icon: Option<Icon>,
    pub(crate) scopes: Vec<String>,
}

/// The name on a provider's button.
#[derive(Debug, Clone)]
enum ProviderLabel {
    /// The provider's name in `laravel::auth::social`.
    Name,
    /// A message of the panel's catalog, for the providers that Halogen names.
    Panel(&'static str),
    /// The host's.
    Host(Label),
}

impl Provider {
    /// A provider registered in `laravel::auth::social` under `name`, such as one that the application
    /// adds with `app.social().extend("gitlab", ..)`, labelled with its name until
    /// [`label`](Self::label) sets another.
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            label: ProviderLabel::Name,
            icon: None,
            scopes: Vec::new(),
        }
    }

    /// GitHub, `laravel::auth::social::Provider::GITHUB`.
    pub fn github() -> Self {
        Self::builtin(social::Provider::GITHUB, "auth.social.providers.github")
    }

    /// Google, `laravel::auth::social::Provider::GOOGLE`.
    pub fn google() -> Self {
        Self::builtin(social::Provider::GOOGLE, "auth.social.providers.google")
    }

    /// Microsoft, `laravel::auth::social::Provider::MICROSOFT`.
    pub fn microsoft() -> Self {
        Self::builtin(social::Provider::MICROSOFT, "auth.social.providers.microsoft")
    }

    fn builtin(provider: social::Provider, key: &'static str) -> Self {
        Self {
            label: ProviderLabel::Panel(key),
            ..Self::new(provider.as_str().to_owned())
        }
    }

    /// The provider's name on its button, as in "Continue with GitHub": words, or a key of the host's
    /// catalog.
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = ProviderLabel::Host(label.into());
        self
    }

    /// The icon on its button.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Asks the provider for these scopes besides its defaults, the user's profile and email address.
    pub fn scopes<S: Into<String>>(mut self, scopes: impl IntoIterator<Item = S>) -> Self {
        self.scopes.extend(scopes.into_iter().map(Into::into));
        self
    }

    /// The provider's name, such as `github`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether the application set the provider's client ID and secret.
    pub(crate) fn is_configured(&self) -> bool {
        laravel::config().social.client(&self.name).is_some()
    }

    /// The button that `panel`'s login page shows, which leads to `url`.
    pub(crate) fn to_schema<U: PanelUser>(
        &self,
        panel: &AnyPanel<U>,
        url: String,
    ) -> schema::props::SocialLoginProvider {
        let label = match &self.label {
            ProviderLabel::Name => self.name.to_string(),
            ProviderLabel::Panel(key) => panel.trans(key, &[]),
            ProviderLabel::Host(label) => label.text(),
        };
        schema::props::SocialLoginProvider {
            name: self.name.to_string(),
            label,
            icon: self.icon,
            url,
        }
    }
}

/// A user who logs in to the panel through a provider: the host's account linking, which
/// [`Panel::social_login`](crate::Panel::social_login) calls with the profile that the provider sent
/// back.
///
/// It finds the user linked to the provider's ID for them, or links an existing one, or creates one,
/// as laravel-rust's social login guide shows, or returns `None` to refuse the login. Link by email address
/// only through [`verified_email`](social::User::verified_email). The panel checks its access rule
/// after it, and asks for the user's second factor when they turned one on.
///
/// ```ignore
/// impl HasSocialLogin for User {
///     async fn find_for_social_login(profile: &social::User) -> laravel::Result<Option<Self>> {
///         let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;
///         if linked.is_some() {
///             return Ok(linked);
///         }
///         let Some(email) = profile.verified_email() else { return Ok(None) };
///         let Some(mut user) = User::first_where(User::email.eq(email)).await? else { return Ok(None) };
///         user.update().provider(Some(profile.provider.clone())).provider_id(Some(profile.id.clone())).await?;
///         Ok(Some(user))
///     }
/// }
/// ```
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't log in through a provider",
    note = "implement `halogen::auth::HasSocialLogin` for `{Self}`, which links the provider's profile to a user"
)]
pub trait HasSocialLogin: PanelUser + Sized {
    /// The user whom `profile` logs in, or `None` to refuse the login.
    fn find_for_social_login(profile: &social::User) -> impl Future<Output = laravel::Result<Option<Self>>> + Send;
}

/// A panel's social login, which [`Panel::social_login`](crate::Panel::social_login) captures where
/// the user type's bound holds.
#[derive(Clone)]
pub(crate) struct SocialLogin {
    /// The providers, in the order of their buttons.
    pub(crate) providers: Arc<[Provider]>,
    /// The redirect's and the callback's guest routes.
    pub(crate) routes: fn(&mut Router),
}
