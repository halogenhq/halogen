use laravel::auth::{EmailVerification, MustVerifyEmail, VerificationEmail};
use laravel::inertia::{self, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::Session;

use crate::http::handlers::dashboard;
use crate::http::throttle;
use crate::mail::Reader;
use crate::panel::AnyPanel;
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

// A save of the user's profile may have changed the address.
pub(crate) const SEND_LINK: &str = "halogen.verification.send_link";

const RESEND_LIMIT: Limit = Limit::per_minute(2);

pub(crate) struct Verification<U> {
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
        send_link(&verification, &user).await?;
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
    send_link(&verification, &user).await?;
    sent(&panel)?;
    Ok(Redirect::back())
}

// As `EmailVerification::send_link`, in the user's language.
async fn send_link<U>(verification: &EmailVerification<U>, user: &U) -> laravel::Result<()>
where
    U: PanelUser + MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    let url = verification.url(user)?;
    let reader = Reader::of(user).await?;
    mail::to(user)
        .locale(&reader.locale)
        .queue(VerificationEmail { url })
        .await
}

fn sent<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<()> {
    Notification::new(panel.trans("auth.email_verification.sent", &[]))
        .status(Status::Success)
        .send()
}
