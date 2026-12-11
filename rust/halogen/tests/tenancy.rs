//! The rules of a panel with tenants that a fixture states more plainly than the reference app:
//! two publications and a user in one of them, so that a tenant that doesn't exist and one that the
//! user doesn't belong to are both a `404`, the panel's own path leads to the user's default tenant,
//! and a user without a tenant goes to the page that registers one, or gets a `403` in a panel that
//! has none.

use halogen::form::Form;
use halogen::macro_support::HasKey;
use halogen::testing::prelude::*;
use halogen::{HasTenants, Page, Panel, PanelId, PanelPage, Renderer, Tenant, any_user, schema};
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
/// A writer who belongs to no publication yet.
const NEWCOMER: User = User { id: 2 };

/// A publication, found by its slug, its route key.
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
        Ok(match self.id {
            1 => vec![FORGE],
            _ => Vec::new(),
        })
    }

    async fn can_access_tenant(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(self.tenants().await?.iter().any(|tenant| tenant.id == publication.id))
    }
}

/// The masthead of the publication that the URL names.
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

/// The page that registers a publication.
struct RegisterPublication;

impl PanelPage for RegisterPublication {
    type User = User;
    const SLUG: &'static str = "new";
}

impl Page for RegisterPublication {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Register publication".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// The contributors' panel, which has no page that registers a publication.
pub struct Write;

impl PanelId for Write {
    const ID: &'static str = "write";
}

fn admin() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .tenant_registration::<RegisterPublication>()
        .page::<Masthead>()
}

fn write() -> Panel<User, Write> {
    Panel::new(any_user::<User>)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .tenant_route_prefix("publication")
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
            providers.add(admin());
            providers.add(write());
        })
        .create()
}

#[test]
fn each_panel_boots() {
    assert_panel_boots(&admin());
    assert_panel_boots(&write());
}

#[laravel::test(app = create)]
async fn a_tenant_answers_its_members_under_its_slug(app: Application) {
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.halogen()
        .panel::<Write>()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.get("/write/publication/forge/masthead")
        .acting_as(&EDITOR)
        .await
        .assert_ok();
}

#[laravel::test(app = create)]
async fn a_tenant_of_others_or_none_is_not_found(app: Application) {
    for path in ["/admin/anvil", "/admin/anvil/masthead", "/admin/gone/masthead"] {
        app.get(path).acting_as(&EDITOR).await.assert_not_found();
    }
    app.get("/write/publication/anvil/masthead")
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
}

#[laravel::test(app = create)]
async fn the_panels_path_leads_to_the_default_tenant(app: Application) {
    app.get("/admin")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("/admin/forge");
    app.get("/write")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("/write/publication/forge");
}

#[laravel::test(app = create)]
async fn a_user_without_a_tenant_registers_one_or_is_forbidden(app: Application) {
    app.get("/admin")
        .acting_as(&NEWCOMER)
        .await
        .assert_redirect_to("/admin/new");
    app.get("/admin/new").acting_as(&NEWCOMER).await.assert_ok();
    app.get("/write").acting_as(&NEWCOMER).await.assert_forbidden();
}

#[laravel::test(app = create)]
async fn a_guest_logs_in_before_the_tenant_is_looked_up(app: Application) {
    app.get("/admin/anvil/masthead")
        .await
        .assert_redirect_to("/admin/login");
}
