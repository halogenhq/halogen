use laravel::auth::EmailVerification;
use laravel::prelude::*;

use crate::http::handlers::welcome;
use crate::models::User;

/// The page that verification links open, which the panel's `email_verification` sends. It brings the
/// user back to the panel page they asked for.
#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::intended(welcome::show, ()))
}
