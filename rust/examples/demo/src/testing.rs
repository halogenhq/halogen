use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            // The magazine's name, which `.env.example` gives the panel's brand.
            ("APP_NAME", "The Forge"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            // The URLs that tests compare, whatever the developer's `.env` serves the demo on.
            ("APP_URL", "http://localhost"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("NEWSLETTER_WEBHOOK_SECRET", "newsletter-secret"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}

/// On the magazine's seed, which is written once and copied for each test.
pub fn seeded() -> ApplicationBuilder {
    configure()
        // Encrypts the seed's secrets the same in every process that reads a copy of it.
        .with_env("APP_KEY", "base64:dGhlLWZvcmdlLWNvbmZvcm1hbmNlLWNhc2VzLWtleSE=")
        .seed_once(crate::seeders::database)
}
