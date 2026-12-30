#!/usr/bin/env bash
# Run in a Rust application: the email verification that `halogen:install --ai` needs, as in
# docs/users/registration.md#email-verification.
set -euo pipefail

sed -i -e 's/^use laravel::auth::{Authenticatable, /&MustVerifyEmail, /' -e 's/^#\[derive(Authenticatable)\]$/#[derive(Authenticatable, MustVerifyEmail)]/' src/models/user.rs
grep 'derive(Authenticatable, MustVerifyEmail)' src/models/user.rs
sed -i 's|^    route\.get("/", welcome::show);$|&\n    route.get("/verify-email/{id}/{hash}", verify);|' src/routes/web.rs
grep verify-email src/routes/web.rs
cat >>src/routes/web.rs <<'RUST'

#[laravel::auth::page(verify_email)]
pub async fn verify(
    verification: laravel::auth::EmailVerification<crate::models::User>,
) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::to("/"))
}
RUST
