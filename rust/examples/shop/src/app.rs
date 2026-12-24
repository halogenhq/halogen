use halogen::Panel;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::models::User;
use crate::{admin, http};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    configure_with(admin::panel())
}

/// The shop with `panel` in place of its own.
pub fn configure_with(panel: Panel<User>) -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        //#region users-and-access/registration/email-verification-3
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            auth.discover("halogen");
        })
        //#endregion users-and-access/registration/email-verification-3
        .with_routing(|routing, _| {
            routing.web(http::routes).health("/up");
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
}

pub fn create() -> Application {
    configure().create()
}
