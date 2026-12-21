//#region test-and-deploy/set-up-tests/3
use halogen::Panel;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::models::User;

/// Create a fresh application for tests on the shop's seed, reading `.env.testing` or
/// `.env` with the overrides below.
pub fn create() -> Application {
    configure(crate::configure()).create()
}

/// Create one that serves `panel` in place of the shop's, for a test of a resource that
/// the shop's own panel doesn't register.
pub fn create_with(panel: Panel<User>) -> Application {
    configure(crate::configure_with(panel)).create()
}

pub fn configure(app: ApplicationBuilder) -> ApplicationBuilder {
    app.for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_NAME", "Halogen Shop"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            // The URLs that tests compare, whatever the developer's `.env` serves the
            // shop on.
            ("APP_URL", "http://localhost"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("MAIL_MAILER", "log"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
        .seed_once(crate::seeders::database)
}
//#endregion test-and-deploy/set-up-tests/3
