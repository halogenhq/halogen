use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::session::Session;

use crate::PanelId;
use crate::accounts::confirmation;
use crate::http::handlers::multi_factor_challenge::multi_factor_authentication;
use crate::icon_nodes;
use crate::schema::PageComponent;
use crate::{Panel, PanelUser};

pub(crate) async fn show<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Page> {
    let mfa = multi_factor_authentication(&panel)?;
    let continue_url = mfa
        .is_enabled(&user)
        .then(|| session.pull::<String>("url.intended").unwrap_or_else(|| panel.url("")));
    let state = mfa.state(&user, panel.root_url(confirmation::PATH)).await?;
    Ok(inertia::render(
        PageComponent::AuthSetUpRequiredMultiFactorAuthentication,
        props! {
            iconNodes => icon_nodes::of(&state),
            multiFactorAuthentication => state,
            continueUrl => continue_url,
        },
    )
    .without_ssr())
}
