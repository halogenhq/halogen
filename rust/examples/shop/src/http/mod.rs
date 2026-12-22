//! The shop's own routes beside the panel: its front door, which is the panel, and the
//! page that email verification links open.

pub mod middleware;

use laravel::auth::EmailVerification;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", home);
    route
        .get("/verify-email/{id}/{hash}", verify)
        .middleware(Throttle::per_minute(6));
}

/// The shop has no storefront here: its address leads to the panel.
pub async fn home() -> Redirect {
    Redirect::to("/admin")
}

/// The page that verification links open, which the panel's `email_verification` and the
/// profile's new addresses send. It brings the user back to the panel page they asked
/// for.
#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(home, ()))
}
