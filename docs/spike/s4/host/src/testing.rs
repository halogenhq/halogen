use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

/// Tests run on numbered copies of `<DATABASE_URL>_s4`, so they never rebuild the demo app's copies.
pub fn configure() -> ApplicationBuilder {
    let url = std::env::var("DATABASE_URL").expect("export DATABASE_URL, such as postgres://127.0.0.1/halogen_demo");
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .with_env("DATABASE_URL", format!("{url}_s4"))
        .refresh_database()
}
