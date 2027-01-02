//! A panel that the application's own request guard opens: a portal whose customers hold a credential in the session or in
//! a header, and are no users of the session guard, which opens the staff's panel in the same browser. The guard itself
//! runs in every test but the one of `acting_as`.

use std::sync::atomic::{AtomicUsize, Ordering};

use halogen::accounts::{HasAccountDeletion, HasImpersonation, MultiFactorAuthentication, record_login};
use halogen::action::PanelAction;
use halogen::events::{LoggedIn, LoggedOut};
use halogen::form::Form;
use halogen::testing::prelude::*;
use halogen::testing::{FakeMultiFactorAuthenticationProvider, assert_panel_boots, assert_security_event};
use halogen::{
    Action, ActionDefinition, ActionResult, HasTenants, MenuItem, Page, Panel, PanelId, PanelPage, any_user,
};
use laravel::auth::{Access, Auth, Authenticatable, RequestGuard};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::prelude::*;
use laravel::session::Session;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::User;
use support::renderer::Fixture;
use support::tenants::{ANVIL, FORGE, Publication};

/// "password", with the fewest rounds.
const PASSWORD: &str = "$2y$04$/rGE.HeQ77SzipRofmaSX.SlJfeUVEcgQZUQwsXq2Ocp0PsNHQ.Gm";

const CUSTOMER: i64 = 7;
const NEXT: i64 = 6;
const WITHOUT_PASSWORD: i64 = 8;
const BLOCKED: i64 = 9;

#[derive(Clone, Debug, Serialize)]
struct Customer {
    id: i64,
    #[serde(skip)]
    password: Option<PasswordHash>,
}

impl Customer {
    fn find(id: i64) -> Self {
        Self {
            id,
            password: (id != WITHOUT_PASSWORD).then(|| PasswordHash::from(PASSWORD)),
        }
    }
}

impl Authenticatable for Customer {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        self.password.as_ref()
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl HasImpersonation for Customer {
    async fn find_for_impersonation(id: i64) -> laravel::Result<Option<Self>> {
        Ok(Some(Self::find(id)))
    }
}

impl HasAccountDeletion for Customer {
    async fn delete_account(self) -> laravel::Result<()> {
        Ok(())
    }
}

impl HasTenants<Publication> for Customer {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(vec![FORGE])
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.id == FORGE.id)
    }
}

/// Reads the customer's credential from the session or from a header, and counts the requests that ask it.
#[derive(Default)]
struct Customers {
    asked: AtomicUsize,
}

impl RequestGuard for Customers {
    type User = Customer;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<Customer>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if request.header("x-revoked").is_some() {
            request.session()?.forget("customer");
        }
        if request.header("x-unreachable").is_some() {
            return Err(laravel::abort(502));
        }
        let header = request.header("x-customer").and_then(|id| id.parse().ok());
        let id = header.or_else(|| request.session().ok()?.get("customer"));
        Ok(id.map(Customer::find))
    }
}

/// A guard that no provider registers.
struct Unregistered;

impl RequestGuard for Unregistered {
    type User = Customer;

    async fn user(&self, _request: &mut Request) -> laravel::Result<Option<Customer>> {
        Ok(None)
    }
}

struct Portal;

impl PanelId for Portal {
    const ID: &'static str = "portal";
}

struct Profile;

impl PanelPage for Profile {
    type User = Customer;
    const SLUG: &'static str = "profile";

    fn title() -> halogen::i18n::Label {
        "Profile".into()
    }
}

impl Page for Profile {
    type Data = ();

    async fn authorize(_user: &Customer) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

#[derive(Action)]
struct CloseOrders;

impl PanelAction<Customer> for CloseOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.requires_password_confirmation()
    }

    async fn authorize(_user: &Customer) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_user: &Customer, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Closed."))
    }
}

#[laravel::auth::page(login)]
async fn show_login() -> &'static str {
    "Log in to the shop"
}

async fn login(session: Session, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    session.put("customer", id);
    record_login(&session, &Customer::find(id))?;
    Ok(Redirect::intended(show_login, ()))
}

async fn staff_login(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = User::new(WITHOUT_PASSWORD, "Ann");
    auth.login(&user).await?;
    record_login(&session, &user)?;
    Ok(Redirect::to("/admin"))
}

async fn orders(Authenticated(customer): Authenticated<Customer>) -> String {
    format!("Orders of {}", customer.id)
}

fn panel() -> Panel<Customer, Portal> {
    Panel::new(async |customer: &Customer| Ok(Access::from(customer.id != BLOCKED)))
        .id::<Portal>()
        .path("/portal")
        .renderer::<Fixture>()
        .guard::<Customers>()
        .without_login()
        .profile::<Profile>()
        .account_deletion()
        .user_menu_items([MenuItem::action::<CloseOrders>()])
        .authenticated_routes(|route| {
            route.get("/orders", orders);
            route.post("/orders", orders);
        })
}

fn configure(portal: Panel<Customer, Portal>) -> ApplicationBuilder {
    support::configure(Panel::new(any_user::<User>).renderer::<Fixture>())
        .with_services(|app| {
            app.instance(Customers::default());
        })
        .with_auth(|auth, _| {
            auth.discover(env!("CARGO_CRATE_NAME"));
        })
        .with_routing(|routing, _| {
            routing.web(|route: &mut Router| {
                route.get("/login", show_login);
                route.post("/login/{id}", login);
                route.post("/staff-login", staff_login);
            });
        })
        .with_providers(|providers| {
            providers.add(portal);
        })
}

fn create() -> Application {
    configure(panel()).create()
}

async fn reload(app: &Application, request: TestRequest) -> TestRequest {
    request
        .header("x-inertia", "true")
        .header(
            "x-inertia-version",
            app.halogen::<Customer>().panel::<Portal>().asset_version().await,
        )
        .header("x-inertia-partial-component", "Orders")
        .header("x-inertia-partial-data", "orders")
}

fn close_orders(app: &Application) -> TestRequest {
    app.post("/portal/user-menu/actions/close-orders")
        .header("accept", "application/json")
        .json(json!({}))
}

fn boot_report(panel: &Panel<Customer, Portal>) -> String {
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_panel_boots(panel)))
        .expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

#[laravel::test(app = create)]
async fn a_guest_logs_in_on_the_applications_page_and_comes_back(app: Application) {
    let guest = app.get("/portal/orders").await;
    guest.assert_redirect_to("/login");
    let customer = app.post(format!("/login/{CUSTOMER}")).with_cookies_from(&guest).await;
    customer.assert_redirect_to("/portal/orders");
    app.get("/portal/orders")
        .with_cookies_from(&customer)
        .await
        .assert_ok()
        .assert_see("Orders of 7");
    app.get("/portal/orders")
        .header("x-customer", BLOCKED.to_string())
        .await
        .assert_forbidden();

    // An Inertia visit loads the page in full, which the application then takes to its login.
    app.get("/portal/orders")
        .header("x-inertia", "true")
        .header(
            "x-inertia-version",
            app.halogen::<Customer>().panel::<Portal>().asset_version().await,
        )
        .await
        .assert_status(409)
        .assert_header_contains("x-inertia-location", "/portal/orders");
}

#[laravel::test(app = create)]
async fn a_user_of_the_session_guard_is_a_guest(app: Application) {
    let staff = app.post("/staff-login").await;
    app.get("/portal/orders")
        .with_cookies_from(&staff)
        .await
        .assert_redirect_to("/login");

    // Their login confirms nothing for the customer with their ID.
    close_orders(&app)
        .header("x-customer", WITHOUT_PASSWORD.to_string())
        .with_cookies_from(&staff)
        .await
        .assert_status(423);
}

#[laravel::test(app = create)]
async fn a_user_whom_the_guard_lets_in_is_on_the_trail_once_a_session(app: Application) {
    let events = laravel::event::fake();
    let orders = |id: i64| app.get("/portal/orders").header("x-customer", id.to_string());

    let first = orders(CUSTOMER).await;
    orders(CUSTOMER).with_cookies_from(&first).await.assert_ok();
    orders(BLOCKED).with_cookies_from(&first).await.assert_forbidden();
    let next = orders(NEXT).with_cookies_from(&first).await;
    orders(NEXT).with_cookies_from(&next).await.assert_ok();

    let logged_in = events.dispatched::<LoggedIn>();
    let actors: Vec<_> = logged_in.iter().map(|login| &login.actor).collect();
    assert_eq!(actors, [&json!(CUSTOMER), &json!(NEXT)]);
    assert!(logged_in.iter().all(|login| login.panel == "/portal"));
}

#[laravel::test(app = create)]
async fn a_reload_asks_the_guard_and_a_revoked_credential_ends_there(app: Application) {
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    reload(&app, app.get("/portal/orders"))
        .await
        .with_cookies_from(&customer)
        .await
        .assert_ok()
        .assert_see("Orders of 7");

    // What the guard writes is kept, though a reload writes nothing of its own.
    let revoked = reload(&app, app.get("/portal/orders"))
        .await
        .header("x-revoked", "1")
        .with_cookies_from(&customer)
        .await;
    revoked
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    app.get("/portal/orders")
        .with_cookies_from(&customer)
        .await
        .assert_redirect_to("/login");
}

#[laravel::test(app = create)]
async fn an_expired_write_keeps_its_page_and_a_forged_one_is_refused(app: Application) {
    let save = || app.post("/portal/orders").header("sec-fetch-site", "cross-site");
    save()
        .header("x-inertia", "true")
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    save()
        .header("accept", "application/json")
        .header("x-customer", "7")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "CSRF token mismatch." }));
    // As the session guard's panel answers it.
    app.post("/admin/logout")
        .header("sec-fetch-site", "cross-site")
        .header("accept", "application/json")
        .acting_as(&User::new(CUSTOMER, "Ann"))
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "CSRF token mismatch." }));
    app.post("/portal/orders").header("x-customer", "7").await.assert_ok();
}

#[laravel::test(app = create)]
async fn a_held_request_never_reaches_the_guard(app: Application) -> laravel::Result<()> {
    // As `halogen:down` holds the panels, which refuses the test's cache store.
    let held = json!({ "secret": null, "retry": null, "refresh": null });
    laravel::cache::put("halogen.maintenance", held, 1.minutes()).await?;
    app.get("/portal/orders")
        .header("x-customer", "7")
        .await
        .assert_status(503);
    let guard = laravel::resolve::<Customers>().await?;
    assert_eq!(guard.asked.load(Ordering::SeqCst), 0);
    laravel::cache::forget("halogen.maintenance").await?;
    app.get("/portal/orders").header("x-customer", "7").await.assert_ok();
    assert_eq!(guard.asked.load(Ordering::SeqCst), 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_guards_own_error_answers_the_request(app: Application) {
    for request in [app.get("/portal/orders"), app.post("/portal/orders")] {
        request
            .header("x-unreachable", "1")
            .header("x-customer", "7")
            .await
            .assert_status(502);
    }
}

#[laravel::test(app = create)]
async fn a_logout_ends_the_session_and_leads_to_the_applications_login(app: Application) {
    let events = laravel::event::fake();
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    let left = app.post("/portal/logout").with_cookies_from(&customer).await;
    left.assert_redirect_to("/portal").assert_session_missing("customer");
    assert_security_event(&events, |event: &LoggedOut| {
        event.panel == "/portal" && event.actor == json!(CUSTOMER)
    });
    app.get("/portal/orders")
        .with_cookies_from(&left)
        .await
        .assert_redirect_to("/login");

    // The session holds no credential of this one's.
    let left = app.post("/portal/logout").header("x-customer", "7").await;
    left.assert_redirect_to("/portal");
    app.get("/portal/orders")
        .with_cookies_from(&left)
        .header("x-customer", "7")
        .await
        .assert_ok();
}

#[laravel::test(app = create)]
async fn a_user_confirms_with_their_password_or_their_recent_login(app: Application) {
    let close = || close_orders(&app);
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    close().with_cookies_from(&customer).await.assert_status(423);
    app.post("/portal/confirm-password")
        .json(json!({ "password": "wrong" }))
        .with_cookies_from(&customer)
        .await
        .assert_unprocessable();
    let confirmed = app
        .post("/portal/confirm-password")
        .json(json!({ "password": "password" }))
        .with_cookies_from(&customer)
        .await;
    confirmed.assert_status(201);
    let closed = close().with_cookies_from(&confirmed).await;
    assert_ne!(closed.status(), 423, "{}", closed.text());

    let recent = app.post(format!("/login/{WITHOUT_PASSWORD}")).await;
    let closed = close().with_cookies_from(&recent).await;
    assert_ne!(closed.status(), 423, "{}", closed.text());
    close()
        .header("x-customer", WITHOUT_PASSWORD.to_string())
        .await
        .assert_status(423);
}

#[laravel::test(app = create)]
async fn the_profile_leaves_out_the_password_and_the_devices(app: Application) {
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    let profile = app.get("/portal/profile").with_cookies_from(&customer).await;
    profile
        .assert_ok()
        .assert_halogen()
        .equals("withoutPasswordLogin", true)
        .missing("devices");
    for request in [
        app.put("/portal/password")
            .json(json!({ "current_password": "password", "password": "secret-1234", "password_confirmation": "secret-1234" })),
        app.delete("/portal/devices").json(json!({ "password": "password" })),
    ] {
        let refused = request.with_cookies_from(&customer).await;
        assert!([404, 405].contains(&refused.status().as_u16()), "{}", refused.status());
    }
}

#[laravel::test(app = create)]
async fn acting_as_logs_a_user_in_without_the_guard(app: Application) -> laravel::Result<()> {
    app.get("/portal/orders")
        .acting_as(&Customer::find(CUSTOMER))
        .await
        .assert_ok()
        .assert_see("Orders of 7");
    let guard = laravel::resolve::<Customers>().await?;
    assert_eq!(guard.asked.load(Ordering::SeqCst), 0);
    Ok(())
}

fn with_second_factor() -> Application {
    let sms = FakeMultiFactorAuthenticationProvider::new("sms");
    sms.enable(&Customer::find(CUSTOMER));
    sms.enable(&Customer::find(NEXT));
    configure(panel().multi_factor_authentication(MultiFactorAuthentication::new().provider(sms))).create()
}

const CHALLENGE: &str = "/portal/multi-factor-authentication/challenge";

#[laravel::test(app = with_second_factor)]
async fn the_next_user_inherits_nothing_from_the_session(app: Application) {
    let orders = |id: i64| app.get("/portal/orders").header("x-customer", id.to_string());
    let pass = |id: i64, path: &str| {
        app.post(path)
            .header("x-customer", id.to_string())
            .json(json!({ "provider": "sms", "code": "123456" }))
    };
    let close = |id: i64| close_orders(&app).header("x-customer", id.to_string());

    let asked = orders(CUSTOMER).await;
    asked.assert_redirect_to(CHALLENGE);
    let passed = pass(CUSTOMER, CHALLENGE).with_cookies_from(&asked).await;
    passed.assert_redirect_to("/portal/orders");
    let confirmed = pass(CUSTOMER, "/portal/confirm-password")
        .with_cookies_from(&passed)
        .await;
    confirmed.assert_status(201);
    let closed = close(CUSTOMER).with_cookies_from(&confirmed).await;
    assert_ne!(closed.status(), 423, "{}", closed.text());

    let asked = orders(NEXT)
        .with_cookies_from(&confirmed)
        .with_session(json!({
            "halogen.multi_factor_authentication.app_secret": { "secret": "of the customer before" },
            "halogen.password_confirmation.return": "/portal/profile",
        }))
        .await;
    asked
        .assert_redirect_to(CHALLENGE)
        .assert_session_missing("halogen.multi_factor_authentication.app_secret")
        .assert_session_missing("halogen.password_confirmation.return");
    assert_ne!(asked.session("_token"), confirmed.session("_token"));
    let passed = pass(NEXT, CHALLENGE).with_cookies_from(&asked).await;
    passed.assert_redirect_to("/portal/orders");
    close(NEXT).with_cookies_from(&passed).await.assert_status(423);
    orders(CUSTOMER)
        .with_cookies_from(&passed)
        .await
        .assert_redirect_to(CHALLENGE);
}

#[laravel::test(app = with_second_factor)]
async fn a_second_factor_follows_the_guard(app: Application) {
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    let asked = app.get("/portal/orders").with_cookies_from(&customer).await;
    asked.assert_redirect_to(CHALLENGE);
    app.get(CHALLENGE).with_cookies_from(&asked).await.assert_ok();
    let passed = app
        .post(CHALLENGE)
        .json(json!({ "provider": "sms", "code": "123456" }))
        .with_cookies_from(&asked)
        .await;
    passed.assert_redirect_to("/portal/orders");
    app.get("/portal/orders").with_cookies_from(&passed).await.assert_ok();
    // The pass is the customer's alone, whatever credential the browser holds next.
    app.get("/portal/orders")
        .with_cookies_from(&passed)
        .header("x-customer", WITHOUT_PASSWORD.to_string())
        .await
        .assert_ok();
    app.get(CHALLENGE).await.assert_redirect_to("/portal");
}

fn with_tenants() -> Application {
    configure(panel().tenant::<Publication>()).create()
}

#[laravel::test(app = with_tenants)]
async fn a_tenant_is_open_to_its_members(app: Application) {
    let member = |path: String| app.get(path).header("x-customer", "7");
    member("/portal".to_owned())
        .await
        .assert_redirect_to(format!("/portal/{}", FORGE.slug));
    member(format!("/portal/{}/profile", FORGE.slug)).await.assert_ok();
    member(format!("/portal/{}/profile", ANVIL.slug))
        .await
        .assert_not_found();
    app.get(format!("/portal/{}/profile", FORGE.slug))
        .await
        .assert_redirect_to("/login");
}

#[laravel::test(app = create)]
async fn the_staffs_impersonation_says_nothing_of_a_customer(app: Application) {
    let customer = app.post(format!("/login/{CUSTOMER}")).await;
    app.get("/portal/orders")
        .with_cookies_from(&customer)
        .impersonated_by(&User::new(CUSTOMER, "Ann"))
        .await
        .assert_ok();
    app.get("/portal/profile")
        .with_cookies_from(&customer)
        .impersonated_by(&User::new(CUSTOMER, "Ann"))
        .await
        .assert_ok()
        .assert_halogen()
        .missing("auth.impersonation")
        .has("accountDeletion")
        .missing("accountDeletion.denial");
}

#[test]
fn the_boot_refuses_what_needs_the_session_guard() {
    assert_panel_boots(&panel());
    let login = boot_report(&panel().login::<halogen::accounts::PanelLogin<Customer>>());
    assert!(
        login.contains("it has `guard` and a login page") && login.contains("add `without_login()`"),
        "{login}"
    );
    for (panel, setter) in [
        (panel().impersonation(), "impersonation"),
        (panel().idle_timeout(15.minutes()), "idle_timeout"),
        (panel().login_lifetime(8.hours()), "login_lifetime"),
        (panel().without_password_login(), "without_password_login"),
    ] {
        let report = boot_report(&panel);
        assert!(
            report.contains(&format!(
                "it has `guard` and `{setter}`, which needs Laravel's session guard: drop one of the two"
            )),
            "{report}"
        );
    }
}

fn with_an_unregistered_guard() -> Application {
    configure(panel().guard::<Unregistered>()).create()
}

#[laravel::test(app = with_an_unregistered_guard)]
#[should_panic(expected = "register it as a service, such as with `#[singleton]`")]
async fn the_boot_refuses_a_guard_that_no_one_registers(_app: Application) {}
