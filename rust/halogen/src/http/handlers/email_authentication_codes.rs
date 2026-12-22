use laravel::prelude::*;
use laravel::session::Session;

use crate::PanelId;
use crate::accounts::Challenge;
use crate::http::handlers::email_authentication::email;
use crate::http::handlers::multi_factor_challenge::code_sent;
use crate::{Panel, PanelUser};

pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Redirect> {
    let (provider, _) = email(&panel)?;
    if provider.is_enabled(&user) {
        return Ok(Redirect::back());
    }
    let session_id = session.id();
    let prepared = provider
        .prepare(Challenge::new(&user, &panel.path, &session_id))
        .await?;
    code_sent(&panel, &prepared)?;
    Ok(Redirect::back())
}
