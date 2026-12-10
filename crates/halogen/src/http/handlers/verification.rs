//! The panel's email verification prompt, which [`Panel::email_verification`] adds, and the
//! resending of its link through laravel-rust's `EmailVerification`. The link opens the application's
//! page marked `#[laravel::auth::page(verify_email)]`.

use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::mail::Address;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::Session;

use crate::PanelId;
use crate::http::handlers::dashboard;
use crate::http::{PanelUser, throttle};
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};

/// The session key that asks the prompt to send a link as it shows, which a save of the user's
/// profile puts, since the save may have changed the address.
pub(crate) const SEND_LINK: &str = "halogen.verification.send_link";

/// Links that one user may ask for, as in Filament's `EmailVerificationPrompt`.
const RESEND_LIMIT: Limit = Limit::per_minute(2);

/// The typed half of the panel's email verification, which [`Panel::email_verification`] captures
/// where the user type's bounds hold.
pub(crate) struct Verification<U> {
    /// Adds the prompt's routes to the group of logged-in users.
    pub(crate) routes: fn(&mut Router),
    pub(crate) is_verified: fn(&U) -> bool,
}

impl<U> Verification<U> {
    pub(crate) fn new<I: PanelId>() -> Self
    where
        U: PanelUser + MustVerifyEmail,
        for<'a> &'a U: Into<Address>,
    {
        Self {
            routes: routes::<U, I>,
            is_verified: U::has_verified_email,
        }
    }
}

impl<U> Clone for Verification<U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<U> Copy for Verification<U> {}

fn routes<U, I: PanelId>(route: &mut Router)
where
    U: PanelUser + MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    route.get("/verify-email", notice::<U, I>);
    route.post("/verify-email", resend::<U, I>);
}

/// The prompt to verify the user's email address, `GET {panel}/verify-email`. A verified user goes on
/// to the page they asked for. After a save of the profile, it sends a link first.
pub(crate) async fn notice<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    verification: EmailVerification<U>,
    session: Session,
) -> laravel::Result<Response>
where
    U: PanelUser + MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show::<U, I>, ()).into_response());
    }
    if session.pull::<bool>(SEND_LINK).unwrap_or_default() {
        verification.send_link(&user).await?;
        sent(&panel)?;
        return Ok(Redirect::to(panel.url("/verify-email")).into_response());
    }
    Ok(inertia::render(
        PageComponent::AuthEmailVerificationPrompt,
        props! { email => user.email_for_verification() },
    )
    .without_ssr()
    .into_response())
}

/// Sends the user a new link, `POST {panel}/verify-email`, twice a minute at most. A verified user
/// goes on to the page they asked for.
pub(crate) async fn resend<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    verification: EmailVerification<U>,
) -> laravel::Result<Redirect>
where
    U: PanelUser + MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show::<U, I>, ()));
    }
    let id = serde_json::to_value(user.auth_id())?;
    throttle(
        &panel,
        &format!("halogen.verification:{}|{id}", panel.path),
        RESEND_LIMIT,
    )
    .await?;
    verification.send_link(&user).await?;
    sent(&panel)?;
    Ok(Redirect::back())
}

fn sent<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<()> {
    Notification::new(panel.trans("auth.email_verification.sent", &[]))
        .status(Status::Success)
        .send()
}
