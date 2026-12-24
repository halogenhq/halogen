use laravel::auth::{EmailVerification, MustVerifyEmail, VerificationEmail};
use laravel::axum::extract::FromRequestParts;
use laravel::cookie::EncryptCookies;
use laravel::http::MiddlewareGroup;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, props};
use laravel::mail::{self, Address};
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::{Session, StartSession};

use crate::accounts::user_param;
use crate::hash::sha256_hex;
use crate::http::handlers::dashboard;
use crate::http::throttle;
use crate::mail::Reader;
use crate::panel::AnyPanel;
use crate::resource::BoxFuture;
use crate::schema::PageComponent;
use crate::{Notification, Panel, Status};
use crate::{PanelId, PanelUser};

// A save of the user's profile may have changed the address.
pub(crate) const SEND_LINK: &str = "halogen.verification.send_link";

const RESEND_LIMIT: Limit = Limit::per_minute(2);

const OPEN_LIMIT: Limit = Limit::per_minute(6);

// As long as `VerificationEmail` says that its link works.
const LINK_MINUTES: i64 = 60;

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
    route.get("/verify-email/verify", verify::<U, I>);
}

pub(crate) async fn notice<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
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
        send_link::<U, I>(&user).await?;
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
    send_link::<U, I>(&user).await?;
    sent(&panel)?;
    Ok(Redirect::back())
}

#[laravel::query]
pub(crate) struct VerificationLink {
    hash: Option<String>,
}

// Says the same of every link that doesn't work, whether it's altered, late, of another user or of an address that the
// user no longer has. One that does work goes on to the application's page marked `verify_email`, since Laravel's own
// `EmailVerification::verify` alone reaches the application's user provider.
pub(crate) async fn verify<U, I: PanelId>(
    panel: Inject<Panel<U, I>>,
    Authenticated(user): Authenticated<U>,
    verification: EmailVerification<U>,
    Query(link): Query<VerificationLink>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect>
where
    U: PanelUser + MustVerifyEmail,
{
    let id = serde_json::to_value(user.auth_id())?;
    throttle(
        &panel,
        &format!("halogen.verification.open:{}|{id}", panel.path),
        OPEN_LIMIT,
    )
    .await?;
    if !request.has_valid_signature() || link.hash != Some(hash_of::<U, I>(&user)?) {
        Notification::new(panel.trans("auth.email_verification.expired", &[]))
            .status(Status::Danger)
            .send()?;
        return Ok(Redirect::to(panel.url("/verify-email")));
    }
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show::<U, I>, ()));
    }
    // The application's page may serve several panels, so this one is where it goes on to.
    if !session.has("url.intended") {
        session.put("url.intended", laravel::url::route(dashboard::show::<U, I>, ())?);
    }
    Ok(Redirect::to(verification.url(&user)?))
}

// Binds a link to the panel, the user and the address that it was sent to, and names none of them.
fn hash_of<U: PanelUser + MustVerifyEmail, I: PanelId>(user: &U) -> laravel::Result<String> {
    let id = user_param(user)?;
    Ok(sha256_hex([I::ID, &id, user.email_for_verification()].join("\0")))
}

// As `EmailVerification::send_link`, in the user's language and with the panel's own link.
async fn send_link<U, I: PanelId>(user: &U) -> laravel::Result<()>
where
    U: PanelUser + MustVerifyEmail,
    for<'a> &'a U: Into<Address>,
{
    let url = laravel::url::temporary_signed_route(
        verify::<U, I>,
        LINK_MINUTES.minutes(),
        [("hash", hash_of::<U, I>(user)?)],
    )?;
    let reader = Reader::of(user).await?;
    mail::to(user)
        .locale(&reader.locale)
        .queue(VerificationEmail { url })
        .await
}

// Opens one of Laravel's own links, as the user type of the panel that verifies addresses.
pub(crate) type VerifyPage = fn(Request) -> BoxFuture<'static, Response>;

// The first panel's, since the application has one session guard.
#[derive(Debug, Default)]
pub(crate) struct VerifyPages(pub(crate) Option<VerifyPage>);

// Laravel refuses to start without a page marked `verify_email` once the users derive `MustVerifyEmail`. An application
// that has none of its own takes this one with `auth.discover("halogen")`. A marked handler has no type parameters.
#[laravel::auth::page(verify_email)]
pub(crate) async fn page(pages: Inject<VerifyPages>, request: Request) -> laravel::Result<Response> {
    match pages.0 {
        Some(verify) => verify(request).await,
        None => Err(laravel::abort(404)),
    }
}

pub(crate) fn verify_page_route(route: &mut Router) {
    route.get("/halogen/verify-email/{id}/{hash}", page).middleware(
        MiddlewareGroup::new()
            .with(EncryptCookies::default())
            .with(StartSession)
            .with(Throttle::per_minute(6).bucket("halogen.verify-email")),
    );
}

pub(crate) fn verify_page<U: PanelUser + MustVerifyEmail, I: PanelId>(
    request: Request,
) -> BoxFuture<'static, Response> {
    Box::pin(async move {
        let (mut parts, _) = request.into_http().into_parts();
        let verification = EmailVerification::<U>::from_request_parts(&mut parts, &()).await?;
        verification.verify().await?;
        Ok(Redirect::intended(dashboard::show::<U, I>, ()).into_response())
    })
}

fn sent<U: PanelUser>(panel: &AnyPanel<U>) -> laravel::Result<()> {
    Notification::new(panel.trans("auth.email_verification.sent", &[]))
        .status(Status::Success)
        .send()
}
