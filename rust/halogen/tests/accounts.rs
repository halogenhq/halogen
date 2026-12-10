//! What the reference app has no place for yet: guests who sign up through the panel's registration,
//! which the contributors' portal will offer once a second panel exists (P16), and the misuse of
//! the social login that fails at boot.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use halogen::auth::social::Provider;
use halogen::auth::{HasSocialLogin, NewAccount, Registration};
use halogen::events::Registered;
use halogen::testing::assert_security_event;
use halogen::testing::prelude::*;
use halogen::{Panel, Renderer, any_user, schema};
use laravel::auth::social;
use laravel::auth::{
    Authenticatable, EmailVerification, MustVerifyEmail, RememberToken, UserProvider, VerificationEmail,
};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::http::{Redirect, Request};
use laravel::mail::Address;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use laravel::{event, mail};
use serde::Serialize;
use serde_json::json;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize, Authenticatable, MustVerifyEmail)]
struct User {
    id: i64,
    name: String,
    email: String,
    email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    password: PasswordHash,
    #[serde(skip)]
    remember_token: Option<RememberToken>,
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

/// The users who signed up, which the session guard finds.
static USERS: Mutex<Vec<User>> = Mutex::new(Vec::new());

struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        Ok(USERS.lock().unwrap().iter().find(|user| user.id == *id).cloned())
    }

    async fn find_for_login(&self, login: &str) -> laravel::Result<Option<User>> {
        Ok(USERS.lock().unwrap().iter().find(|user| user.email == login).cloned())
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// The sign-up page, which refuses an address that has an account.
struct Register;

impl Registration for Register {
    type User = User;
    type Data = ();

    async fn register(account: NewAccount<()>, _request: &Request) -> laravel::Result<User> {
        let password = laravel::hash::make(account.password.as_str()).await?;
        let mut users = USERS.lock().unwrap();
        if users.iter().any(|user| user.email == account.login) {
            return Err(InvalidInput::new()
                .with("email", "This email address has an account.")
                .into());
        }
        let user = User {
            id: i64::try_from(users.len()).unwrap() + 1,
            name: account.name,
            email: account.login,
            email_verified_at: None,
            password,
            remember_token: None,
        };
        users.push(user.clone());
        Ok(user)
    }
}

/// The page that verification links open.
#[laravel::auth::page(verify_email)]
async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    verification.verify().await?;
    Ok(Redirect::to("/admin"))
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>().discover(env!("CARGO_CRATE_NAME"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/verify-email/{id}/{hash}", verify);
            });
        })
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .renderer::<Fixture>()
                    .registration::<Register>()
                    .email_verification(),
            );
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_login_page_links_to_the_sign_up_page(app: Application) {
    let page = app.get("/admin/login").await.assert_ok().assert_halogen();
    page.component("Halogen/Auth/Login")
        .equals("registrationUrl", "http://localhost/admin/register");
    let page = app.get("/admin/register").await.assert_ok().assert_halogen();
    page.component("Halogen/Auth/Register")
        .equals("form.components.0.name", "name")
        .equals("loginUrl", "http://localhost/admin/login");
}

#[laravel::test(app = create)]
async fn a_new_user_opens_the_panel_only_once_their_address_is_verified(app: Application) {
    let events = event::fake();
    let mail = mail::fake();

    let signed_up = app
        .post("/admin/register")
        .json(json!({
            "name": "Ann",
            "email": "ann@example.com",
            "password": "a long passphrase",
            "password_confirmation": "a long passphrase",
        }))
        .await;
    signed_up.assert_redirect_to("/admin/verify-email");
    let ann = Users
        .find_for_login("ann@example.com")
        .await
        .unwrap()
        .expect("the user");
    assert!(!ann.has_verified_email());
    assert_security_event::<Registered>(&events, |event| event.actor == json!(ann.id));

    app.get("/admin")
        .with_cookies_from(&signed_up)
        .await
        .assert_redirect_to("/admin/verify-email");
    // The prompt sends the new address its link as it first shows.
    app.get("/admin/verify-email")
        .with_cookies_from(&signed_up)
        .await
        .assert_redirect_to("/admin/verify-email");
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ann@example.com"));
}

#[laravel::test(app = create)]
async fn a_sign_up_needs_the_password_twice_and_a_free_address(app: Application) {
    app.post("/admin/register")
        .json(json!({
            "name": "Bob",
            "email": "bob@example.com",
            "password": "a long passphrase",
            "password_confirmation": "another passphrase",
        }))
        .await
        .assert_invalid(&["password"]);
    assert!(Users.find_for_login("bob@example.com").await.unwrap().is_none());

    let sign_up = || {
        app.post("/admin/register").json(json!({
            "name": "Cy",
            "email": "cy@example.com",
            "password": "a long passphrase",
            "password_confirmation": "a long passphrase",
        }))
    };
    sign_up().await.assert_redirect_to("/admin/verify-email");
    sign_up().await.assert_invalid(&["email"]);
}

/// Nobody signs in through a provider here: only the boot's checks of the social login use it.
impl HasSocialLogin for User {
    async fn find_for_social_login(_profile: &social::User) -> laravel::Result<Option<User>> {
        Ok(None)
    }
}

/// The boot's report of `panel`.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

#[test]
fn the_boot_refuses_a_social_login_without_providers_with_one_twice_or_without_a_login_page() {
    let panel = || Panel::new(any_user::<User>).renderer::<Fixture>();
    let none = boot_report(&panel().social_login([]));
    assert!(none.contains("its social login has no providers"), "{none}");
    let twice = boot_report(&panel().social_login([Provider::github(), Provider::github()]));
    assert!(twice.contains("offers the provider `github` twice"), "{twice}");
    let hidden = boot_report(&panel().without_login().social_login([Provider::github()]));
    assert!(hidden.contains("it has a social login and no login page"), "{hidden}");
    assert_panel_boots(&panel().social_login([Provider::github(), Provider::google()]));
}
