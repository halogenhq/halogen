//! The preview scenes of docs/users, and of the access that a user gives to programs.

mod common;

use std::process::ExitCode;

use app::admin::resources::OrderResource;
use app::models::User;
use app::policies::AdminPolicy;
use common::{Parts, Scene, action_scene, form_scene, run};
use halogen::accounts::{Login, Registration};
use halogen::action::Actions;
use halogen::form::Form;
use halogen::testing::prelude::*;
use halogen::{Page, Panel, any_user};
use halogen_react::React;
use laravel::model;
use laravel::testing::prelude::*;
use serde_json::Value;
use users_and_access::login::log_in_by_username::User as UsernameUser;
use users_and_access::{index, login, password_reset, profile, registration};

fn main() -> ExitCode {
    run(
        |region| {
            region.starts_with("integrations/")
                || (region.starts_with("users-and-access/")
                    && !["authorization/", "impersonation/", "tenant-pages/"]
                        .iter()
                        .any(|page| {
                            region["users-and-access/".len()..].starts_with(page)
                        }))
        },
        scenes(),
    )
}

fn scenes() -> Vec<(&'static str, Scene)> {
    vec![
        (
            "integrations/access/4",
            form_scene(integrations::access::let_users_create_tokens::components(
                Form::new(),
            )),
        ),
        (
            "users-and-access/index/1",
            account_scene(index::configure_account_area::panel, "/admin/login"),
        ),
        (
            "users-and-access/index/panel-access-2",
            account_scene(index::declare_admission_ability_2::panel, "/admin/login"),
        ),
        ("users-and-access/login/login-field", username_scene()),
        (
            "users-and-access/login/without-revealable-passwords",
            account_scene(login::hide_reveal_button::panel, "/admin/login"),
        ),
        (
            "users-and-access/login/customize-auth-pages-1",
            account_scene(
                login_panel::<login::lay_out_login_form::TeamLogin>,
                "/admin/login",
            ),
        ),
        (
            "users-and-access/login/customize-auth-pages-3",
            account_scene(
                login_panel::<login::arrange_supplied_fields::TeamLogin>,
                "/admin/login",
            ),
        ),
        (
            "users-and-access/login/customize-auth-pages-4",
            account_scene(
                login_panel::<login::check_request_credentials::TeamLogin>,
                "/admin/login",
            ),
        ),
        (
            "users-and-access/login/customize-auth-pages-5",
            account_scene(
                login_panel::<login::collect_extra_input::TeamLogin>,
                "/admin/login",
            ),
        ),
        (
            "users-and-access/registration/2",
            account_scene(
                registration_panel::<
                    registration::generate_registration_page::RegisterPage,
                >,
                "/admin/register",
            ),
        ),
        (
            "users-and-access/registration/4",
            account_scene(
                registration_panel::<
                    registration::collect_additional_requirements::RegisterPage,
                >,
                "/admin/register",
            ),
        ),
        (
            "users-and-access/password-reset/password-reset",
            account_scene(
                password_reset::enable_recovery_pages::panel,
                "/admin/forgot-password",
            ),
        ),
        (
            "users-and-access/password-reset/request-page",
            account_scene(
                password_reset::register_recovery_pages::panel,
                "/admin/forgot-password",
            ),
        ),
        (
            "users-and-access/password-reset/reset-page",
            account_scene(
                password_reset::register_recovery_pages::panel,
                "/admin/reset-password/token?email=admin%40example.com",
            ),
        ),
        (
            "users-and-access/profile/profile-page",
            form_scene(
                <profile::write_profile_page::ProfilePage as Page>::components(
                    Form::new(),
                ),
            ),
        ),
        (
            "users-and-access/profile/2",
            form_scene(
                <profile::generate_account_page::ProfilePage as Page>::components(
                    Form::new(),
                ),
            ),
        ),
        (
            "users-and-access/profile/password-confirmation-1",
            action_scene(
                Actions::<OrderResource>::new()
                    .add::<profile::protect_action::CancelOrder>(),
            ),
        ),
    ]
}

/// An account page's sample: the form that `panel` answers a guest with at `url`.
fn account_scene(panel: fn() -> Panel<User>, url: &'static str) -> Scene {
    guest_scene(move || app::testing::create_with(panel()), url)
}

/// The login form of a panel whose user model logs in by its username. Only the form is
/// asked for, so the app has no database.
fn username_scene() -> Scene {
    guest_scene(
        || {
            Application::configure()
                .for_testing(env!("CARGO_MANIFEST_DIR"))
                .with_envs([
                    ("APP_ENV", "testing"),
                    ("APP_URL", "http://localhost"),
                    ("CACHE_STORE", "memory"),
                    ("SESSION_DRIVER", "memory"),
                ])
                .with_auth(|auth, _| {
                    auth.session::<model::Users<UsernameUser>>();
                })
                // The target links Shop's verification page, which needs its route.
                .with_routing(|routing, _| {
                    routing.web(app::http::routes);
                })
                .with_providers(|providers| {
                    providers
                        .add(Panel::new(any_user::<UsernameUser>).renderer::<React>());
                })
                .create()
        },
        "/admin/login",
    )
}

/// The form that the app of `create` answers a guest with at `url`.
fn guest_scene(
    create: impl FnOnce() -> Application + Send + 'static,
    url: &'static str,
) -> Scene {
    Scene::Page(Box::new(move |_| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(async {
            let app = create();
            app.scope(async || {
                let page = app.get(url).await.assert_halogen();
                let form = page.prop("form").cloned().unwrap_or(Value::Null);
                Ok(Parts::from_iter([("form".to_owned(), form)]))
            })
            .await
        })
    }))
}

fn login_panel<L: Login<User = User>>() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .login::<L>()
}

fn registration_panel<R: Registration<User = User>>() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .registration::<R>()
}
