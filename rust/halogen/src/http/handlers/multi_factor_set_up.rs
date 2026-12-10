//! The page where a user whom the panel requires multi-factor authentication of turns a provider on,
//! `GET {panel}/multi-factor-authentication/set-up`, which `EnsureMultiFactorAuthenticationIsEnabled`
//! sends them to, as Filament's `SetUpRequiredMultiFactorAuthentication`.

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;

use crate::Panel;
use crate::PanelId;
use crate::http::PanelUser;
use crate::http::handlers::multi_factor_challenge::multi_factor_authentication;
use crate::schema::PageComponent;

/// The page, with the profile's multi-factor section alone. Once the user has a provider on, it
/// offers to continue to the page they asked for, or else the panel's home.
pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Page> {
    let mfa = multi_factor_authentication(&panel)?;
    let continue_url = mfa
        .is_enabled(&user)
        .then(|| session.pull::<String>("url.intended").unwrap_or_else(|| panel.url("")));
    Ok(inertia::render(
        PageComponent::AuthSetUpRequiredMultiFactorAuthentication,
        props! {
            multiFactorAuthentication => mfa.state(&user).await?,
            continueUrl => continue_url,
        },
    )
    .without_ssr())
}
