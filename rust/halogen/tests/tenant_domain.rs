//! Tenant domains, with a fixture of two publications, each on a host of its own under
//! `{tenant}.example.com`, and an editor of The Forge alone: a host whose tenant doesn't exist or
//! that the user doesn't belong to is a `404`, the panel's own path leads to the default tenant's
//! host, and the panel's own pages stay on `APP_URL`'s host.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::form::Form;
use halogen::macro_support::HasKey;
use halogen::testing::prelude::*;
use halogen::{HasTenants, Page, Panel, PanelPage, Renderer, Tenant, any_user, schema};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::routing::RouteModel;
use laravel::testing::prelude::*;
use laravel::url::RouteParam;
use serde::Serialize;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
pub struct User {
    id: i64,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// An editor of The Forge alone.
const EDITOR: User = User { id: 1 };

/// A publication, found by its slug, its route key, which names its host.
#[derive(Debug, Clone, Serialize)]
pub struct Publication {
    id: i64,
    slug: &'static str,
    name: &'static str,
}

const FORGE: Publication = Publication {
    id: 1,
    slug: "forge",
    name: "The Forge",
};
const ANVIL: Publication = Publication {
    id: 2,
    slug: "anvil",
    name: "The Anvil",
};

impl RouteModel for Publication {
    const PARAMETER: &'static str = "tenant";
    type Key = String;

    async fn find(slug: String) -> laravel::Result<Option<Self>> {
        Ok([FORGE, ANVIL].into_iter().find(|publication| publication.slug == slug))
    }
}

impl RouteParam for Publication {
    fn to_route_param(&self) -> String {
        self.slug.to_owned()
    }
}

impl HasKey for Publication {
    type Key = i64;

    const KEY_COLUMN: &'static str = "id";
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.to_owned()
    }
}

impl HasTenants<Publication> for User {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Ok(vec![FORGE])
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.id == FORGE.id)
    }
}

/// The masthead of the publication that the host names.
struct Masthead;

impl PanelPage for Masthead {
    type User = User;
    const SLUG: &'static str = "masthead";
}

impl Page for Masthead {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Masthead".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .tenant_domain("{tenant}.example.com")
        .page::<Masthead>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
        .create()
}

/// The boot report of `panel`, which must fail to boot.
fn report(panel: &Panel<User>) -> String {
    *catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel)))
        .expect_err("the panel boots")
        .downcast::<String>()
        .expect("the report")
}

#[test]
fn a_panel_with_tenant_domains_boots() {
    assert_panel_boots(&panel());
}

#[test]
fn a_tenant_domain_is_a_host_with_one_tenant_label() {
    let report = report(&panel().tenant_domain("https://{tenant}.example.com"));
    assert!(
        report.contains("its tenant domain `https://{tenant}.example.com` isn't a host with one `{tenant}` label"),
        "{report}"
    );
}

#[test]
fn a_tenant_domain_takes_nothing_that_shapes_a_path() {
    let report = report(&panel().tenant_route_prefix("publication"));
    assert!(
        report.contains("where `tenant_route_prefix` has no path to shape"),
        "{report}"
    );
}

#[test]
fn a_tenant_domain_needs_tenants() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant_domain("{tenant}.example.com");
    let report = report(&panel);
    assert!(report.contains("it sets `tenant_domain` without tenants"), "{report}");
}

#[laravel::test(app = create)]
async fn a_tenant_answers_its_members_on_its_host(app: Application) {
    app.get("http://forge.example.com/admin/masthead")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.path", "/admin")
        .equals("panel.tenant.name", "The Forge")
        .equals("panel.tenant.url", "http://forge.example.com/admin");
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
}

#[laravel::test(app = create)]
async fn a_host_of_others_or_none_is_not_found(app: Application) {
    for url in [
        "http://anvil.example.com/admin",
        "http://anvil.example.com/admin/masthead",
        "http://gone.example.com/admin/masthead",
    ] {
        app.get(url).acting_as(&EDITOR).await.assert_not_found();
    }
}

#[laravel::test(app = create)]
async fn a_tenants_pages_answer_on_its_host_alone(app: Application) {
    app.get("/admin/masthead").acting_as(&EDITOR).await.assert_not_found();
    app.get("/admin/forge/masthead")
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn the_panels_path_leads_to_the_default_tenants_host(app: Application) {
    app.get("/admin")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("http://forge.example.com/admin");
}

#[laravel::test(app = create)]
async fn an_inertia_visit_reaches_the_default_tenants_host_in_full(app: Application) {
    let version = app
        .halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .page()
        .version
        .clone();
    app.get("/admin")
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .acting_as(&EDITOR)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://forge.example.com/admin");
}

#[laravel::test(app = create)]
async fn a_guest_logs_in_on_the_panels_own_host(app: Application) {
    app.get("http://forge.example.com/admin/masthead")
        .await
        .assert_redirect_to("http://localhost/admin/login");
}

#[laravel::test(app = create)]
async fn an_inertia_visit_leaves_a_tenants_host_for_the_login_in_full(app: Application) {
    let version = app
        .halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen()
        .page()
        .version
        .clone();
    app.get("http://forge.example.com/admin/masthead")
        .header("x-inertia", "true")
        .header("x-inertia-version", version.clone())
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://localhost/admin/login");
    app.post("http://forge.example.com/admin/logout")
        .header("x-inertia", "true")
        .header("x-inertia-version", version)
        .acting_as(&EDITOR)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "http://localhost/admin/login");
}
