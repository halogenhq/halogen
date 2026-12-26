#!/usr/bin/env bash
# Run in the application of follow.sh: generates a User resource, compiles the other generators' output beside it and
# tests both.
set -euo pipefail

# The email verification that `halogen:install --ai` needs, as in docs/users/registration.md#email-verification.
laravel make:halogen-resource User
# The tests of the resource need a policy that lets them in.
sed -i 's/^        false$/        true/' src/policies/user.rs
sed -i '/^#\[ignore = /d' tests/users_resource.rs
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

# One build runs the rest.
cargo build
while read -r command; do
  # shellcheck disable=SC2086
  target/debug/my-app $command </dev/null
done <<'COMMANDS'
halogen:install --notifications --saved-views --activity-log --discussions --collaboration --imports --ai
make:halogen-exporter User
make:halogen-importer User
make:halogen-dashboard Sales
make:halogen-dashboard Home --home
make:halogen-widget SalesOverview
make:halogen-widget SalesChart --chart
make:halogen-widget UsersOverview --model User
make:halogen-widget UsersChart --chart --model User
make:halogen-widget RecentUsers --table --resource UserResource
make:halogen-page Reports
make:halogen-page Newsletter --form
make:halogen-page Usage --read-only
make:halogen-cluster Website
make:halogen-plugin Notices --element
make:halogen-panel Write
make:halogen-resource User --panel Write
make:halogen-dashboard Desk --home --panel Write
COMMANDS

# The first run writes the snapshot for review. The second checks it, as in docs/getting-started/quickstart.md.
cargo clippy --all-targets -- -D warnings
cargo test || test -s tests/snapshots/users.user.json
cargo test
