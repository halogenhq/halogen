use halogen_webhooks::spatie_laravel_webhook_client;
use laravel::foundation::{ApplicationBuilder, Providers};
use laravel::{Application, inertia, model};

use crate::admin;
use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::{routes, write};

laravel::db::migrations!(fn migrations = "database/migrations");

/// What the application registers beside its panels, for a test that builds the panels its own way.
pub fn providers() -> Providers {
    let mut providers = Providers::default();
    providers.add(spatie_laravel_webhook_client::service_provider());
    providers
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            auth.discover("halogen");
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).health("/up");
        })
        .with_middleware(|middleware, _| {
            // Behind a load balancer, the visitor's scheme, host and address arrive in its forwarded headers.
            if let Ok(proxies) = std::env::var("TRUSTED_PROXIES") {
                middleware.trust_proxies(proxies.split(','));
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_providers(|registered| {
            *registered = providers();
            registered.add(admin::panel());
            registered.add(write::panel());
        })
        .with_config(|config, _| {
            admin::backup::configure(config);
            admin::permissions::configure(config);
        })
        .with_services(admin::photos::register)
}

pub fn create() -> Application {
    configure().create()
}
