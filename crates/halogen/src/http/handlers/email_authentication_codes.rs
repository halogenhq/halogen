//! The codes that turning email authentication on or off needs, which
//! `POST {panel}/multi-factor-authentication/email/codes` mails.

use laravel::prelude::*;
use laravel::session::Session;

use crate::Panel;
use crate::PanelId;
use crate::auth::Challenge;
use crate::http::PanelUser;
use crate::http::handlers::email_authentication::email;
use crate::http::handlers::multi_factor_challenge::code_sent;

/// Mails the user a code, which replaces the last one, twice a minute at most, as the challenge's
/// "Send a new code" does.
pub(crate) async fn store<U: PanelUser, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    session: Session,
) -> laravel::Result<Redirect> {
    let (provider, _) = email(&panel)?;
    let session_id = session.id();
    let prepared = provider
        .prepare(Challenge::new(&user, &panel.path, &session_id))
        .await?;
    code_sent(&panel, &prepared)?;
    Ok(Redirect::back())
}
