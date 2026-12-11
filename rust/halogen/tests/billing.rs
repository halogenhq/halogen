//! The billing hooks, with a provider fixture: The Forge is subscribed and The Anvil isn't. Under a
//! panel that requires a subscription, The Anvil's visits go to its billing page with a toast, its
//! writes run nothing and its JSON requests get a `402`, while its billing page, its logout and the
//! pages that say otherwise stay open. The reference app's publisher doesn't bill itself, so the hooks
//! are tested here.

use std::sync::Mutex;

use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{BillingProvider, HasTenants, Page, Panel, PanelPage, Renderer, Row, Status, Tenant, any_user, schema};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::hash::PasswordHash;
use laravel::http::{Redirect, Request, Response};
use laravel::prelude::IntoResponse;
use laravel::routing::RouteModel;
use laravel::testing::prelude::*;
use laravel::url::RouteParam;
use serde::Serialize;
use serde_json::json;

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

/// An editor of both publications.
const EDITOR: User = User { id: 1 };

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

impl halogen::macro_support::HasKey for Publication {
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
        Ok(vec![FORGE, ANVIL])
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(true)
    }
}

/// The publisher's subscriptions, which The Forge holds and The Anvil doesn't, and its billing portal
/// on another site.
struct Subscriptions;

impl BillingProvider<Publication> for Subscriptions {
    async fn billing(&self, publication: &Publication, _request: &Request) -> laravel::Result<Response> {
        Ok(Redirect::to(format!("https://billing.example.com/portal/{}", publication.slug)).into_response())
    }

    async fn is_subscribed(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.slug == FORGE.slug)
    }
}

/// A pitch for a publication, whose title is its key.
#[derive(Debug, Clone, PartialEq, Serialize, Row)]
pub struct Pitch {
    #[row(key)]
    title: String,
}

/// The pitches, in memory.
#[derive(Default)]
pub struct Pitches {
    pitches: Mutex<Vec<Pitch>>,
}

impl halogen::table::TableSource<User> for Pitches {
    type Row = Pitch;

    const SORTABLE: &'static [&'static str] = &["title"];

    async fn records(&self, _query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<Pitch>> {
        let rows = self.pitches.lock().unwrap().clone();
        let total = rows.len() as u64;
        Ok(SourcePage {
            rows,
            total: Some(total),
        })
    }
}

impl RecordStore<User> for Pitches {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Pitch>> {
        Ok(self
            .pitches
            .lock()
            .unwrap()
            .iter()
            .find(|pitch| pitch.title == key)
            .cloned())
    }

    async fn update(
        &self,
        key: &str,
        _version: Option<&str>,
        data: halogen::form::FormData<Pitch>,
        _user: &User,
    ) -> laravel::Result<Stored<Pitch>> {
        let mut pitches = self.pitches.lock().unwrap();
        let pitch = pitches
            .iter_mut()
            .find(|pitch| pitch.title == key)
            .ok_or_else(|| laravel::abort(404))?;
        if let Some(title) = data.get(Pitch::title) {
            pitch.title = title;
        }
        Ok(Stored::Saved(pitch.clone()))
    }
}

/// Everyone writes pitches.
pub struct PitchPolicy;

impl PitchPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _pitch: &Pitch) -> bool {
        true
    }

    pub fn delete(_user: &User, _pitch: &Pitch) -> bool {
        false
    }
}

#[halogen::resource(store = Pitches, policy = PitchPolicy, user = User, slug = "pitches", without_create_page)]
impl PitchResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }
}

/// The pitches as the style desk reads them, which a publication reads whatever its subscription.
#[halogen::resource(
    store = Pitches,
    policy = PitchPolicy,
    user = User,
    slug = "style-desk",
    without_create_page,
    requires_tenant_subscription = false
)]
impl StyleDeskResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }
}

/// The masthead, which needs the publication's subscription as the panel's pages do.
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

/// The style guide, which every publication reads, subscribed or not.
struct StyleGuide;

impl PanelPage for StyleGuide {
    type User = User;
    const SLUG: &'static str = "style-guide";
}

impl Page for StyleGuide {
    type Data = ();

    fn title() -> halogen::i18n::Label {
        "Style guide".into()
    }
    const REQUIRES_TENANT_SUBSCRIPTION: Option<bool> = Some(false);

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
        .tenant_billing_provider(Subscriptions)
        .requires_tenant_subscription()
        .page::<Masthead>()
        .page::<StyleGuide>()
        .resource::<PitchResource>()
        .resource::<StyleDeskResource>()
}

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
            app.instance(Pitches::default());
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
        .create()
}

/// The Inertia version of the panel's pages, which an Inertia visit sends.
async fn version(app: &Application) -> String {
    let page = app
        .halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_halogen();
    page.page().version.clone()
}

/// Puts a pitch titled `title` among the pitches.
async fn pitch(app: &Application, title: &str) {
    app.resolve::<Pitches>().await.pitches.lock().unwrap().push(Pitch {
        title: title.to_owned(),
    });
}

/// The titles of the pitches.
async fn titles(app: &Application) -> Vec<String> {
    let store = app.resolve::<Pitches>().await;
    let pitches = store.pitches.lock().unwrap();
    pitches.iter().map(|pitch| pitch.title.clone()).collect()
}

#[test]
fn the_panel_boots_with_its_billing() {
    assert_panel_boots(&panel());
}

#[test]
fn a_subscription_that_no_provider_confirms_fails_the_boot() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .requires_tenant_subscription()
        .page::<StyleGuide>();
    let report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_panel_boots(&panel)))
        .expect_err("the panel boots")
        .downcast::<String>()
        .expect("the report");
    assert!(
        report.contains("the panel and the `style-guide` page say whether"),
        "{report}"
    );
    assert!(report.contains("`.tenant_billing_provider(provider)`"), "{report}");
}

#[test]
fn a_billing_page_that_a_resource_takes_fails_the_boot() {
    let panel = panel().tenant_billing_route_slug("pitches");
    let report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_panel_boots(&panel)))
        .expect_err("the panel boots")
        .downcast::<String>()
        .expect("the report");
    assert!(report.contains("its billing page is at `pitches`"), "{report}");
}

#[laravel::test(app = create)]
async fn a_subscribed_tenant_opens_its_pages(app: Application) {
    app.halogen()
        .tenant(&FORGE)
        .index::<PitchResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("panel.tenant.menu.billing.label", "Billing")
        .equals("panel.tenant.menu.billing.url", "http://localhost/admin/forge/billing");
}

#[laravel::test(app = create)]
async fn an_unsubscribed_tenants_visit_goes_to_its_billing_with_a_toast(app: Application) {
    let version = version(&app).await;
    let visit = app
        .halogen()
        .tenant(&ANVIL)
        .index::<PitchResource>()
        .header("x-inertia", "true")
        .header("x-inertia-version", &version)
        .acting_as(&EDITOR)
        .await;
    visit
        .assert_status(303)
        .assert_redirect_to("http://localhost/admin/anvil/billing");
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&EDITOR)
        .with_cookies_from(&visit)
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "The Anvil has no active subscription.");
    for path in ["/admin/anvil", "/admin/anvil/masthead", "/admin/anvil/pitches/draft"] {
        app.get(path)
            .acting_as(&EDITOR)
            .await
            .assert_redirect_to("http://localhost/admin/anvil/billing");
    }
}

#[laravel::test(app = create)]
async fn a_resource_that_needs_no_subscription_stays_open_to_an_unsubscribed_tenant(app: Application) {
    app.halogen()
        .tenant(&ANVIL)
        .index::<StyleDeskResource>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.get("/admin/anvil/pitches")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("http://localhost/admin/anvil/billing");
}

#[laravel::test(app = create)]
async fn an_unsubscribed_tenants_write_runs_nothing(app: Application) {
    pitch(&app, "draft").await;
    let edit_page = app.halogen().tenant(&ANVIL).edit_url::<PitchResource>("draft");
    app.halogen()
        .tenant(&ANVIL)
        .update_raw::<PitchResource>("draft", json!({ "title": "renamed" }))
        .submitted_from(&edit_page)
        .acting_as(&EDITOR)
        .await
        .assert_status(303)
        .assert_redirect_to("http://localhost/admin/anvil/billing");
    assert_eq!(titles(&app).await, ["draft"]);
    app.halogen()
        .tenant(&ANVIL)
        .update_raw::<PitchResource>("draft", json!({ "title": "renamed" }))
        .header("accept", "application/json")
        .acting_as(&EDITOR)
        .await
        .assert_status(402);
    assert_eq!(titles(&app).await, ["draft"]);
    app.halogen()
        .tenant(&FORGE)
        .update_raw::<PitchResource>("draft", json!({ "title": "renamed" }))
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
    assert_eq!(titles(&app).await, ["renamed"]);
}

#[laravel::test(app = create)]
async fn the_billing_page_and_the_pages_that_say_so_stay_open(app: Application) {
    app.get("/admin/anvil/billing")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("https://billing.example.com/portal/anvil");
    app.get("/admin/anvil/billing")
        .header("x-inertia", "true")
        .header("x-inertia-version", version(&app).await)
        .acting_as(&EDITOR)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "https://billing.example.com/portal/anvil");
    app.halogen()
        .tenant(&ANVIL)
        .page::<StyleGuide>()
        .acting_as(&EDITOR)
        .await
        .assert_ok();
    app.post("/admin/anvil/logout")
        .acting_as(&EDITOR)
        .await
        .assert_redirect();
}
