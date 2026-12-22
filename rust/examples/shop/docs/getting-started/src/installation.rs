//! The samples of docs/getting-started/installation.md.

pub mod add_dependencies_command_provider {
    //#region getting-started/installation/2
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            // Keep the existing migrations, authentication, routing and middleware.
            .with_providers(|providers| {
                providers
                    .add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
            })
    }
    //#endregion getting-started/installation/2
}

pub mod define_panel_entry {
    //#region getting-started/installation/4
    use laravel::auth::policy;
    use laravel::config::app::Environment;

    use crate::models::User;

    pub struct AdminPolicy;

    /// Admits verified users in local development and tests. Replace this with the
    /// application's access rule before production deployment.
    #[policy]
    impl AdminPolicy {
        pub fn view_panel(user: &User) -> bool {
            matches!(
                laravel::config().app.env,
                Environment::Local | Environment::Testing
            ) && user.email_verified_at.is_some()
        }
    }
    //#endregion getting-started/installation/4
}

pub mod define_panel_entry_2 {
    //#region getting-started/installation/5
    use laravel::auth::policy;

    use crate::models::{Role, User};

    pub struct AdminPolicy;

    #[policy]
    impl AdminPolicy {
        pub fn view_panel(user: &User) -> bool {
            user.role == Role::Admin
        }
    }
    //#endregion getting-started/installation/5
}

pub mod change_resource {
    //#region getting-started/installation/development-2
    use halogen::form::{Form, TextInput};

    use crate::models::Product;

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }
    //#endregion getting-started/installation/development-2
}
