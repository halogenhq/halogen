//! The billing hooks, with a provider fixture: The Forge is subscribed and The Anvil isn't. Under a
//! panel that requires a subscription, The Anvil's visits go to its billing page with a toast, its
//! writes run nothing and its JSON requests get a `402`, while its billing page, its logout and the
//! pages that say otherwise stay open. The reference app's publisher doesn't bill itself, so the hooks
//! are tested here.

use std::sync::Mutex;

use halogen::ai::{AiAccess, Mcp, Scope, Tool};
use halogen::api::{Api, ApiAccess};
use halogen::form::{Form, TextInput};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SourcePage, SourceQuery, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{BillingProvider, Page, Panel, PanelPage, Row, Status, any_user};
use laravel::auth::Access;
use laravel::http::{Redirect, Request, Response};
use laravel::prelude::IntoResponse;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::tenants::{ANVIL, FORGE, PUBLISHER, Publication};
use support::{User, boot_report};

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
impl halogen::StoreHooks for PitchResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().update()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().update()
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
impl halogen::StoreHooks for StyleDeskResource {
    fn form(form: Form<Pitch>) -> Form<Pitch> {
        form.components((TextInput::new(Pitch::title).required(),))
    }

    fn table(table: Table<Pitch>) -> Table<Pitch> {
        table.columns((TextColumn::new(Pitch::title),))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().update()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().update()
    }
}

/// The masthead, which needs the publication's subscription as the panel's pages do.
struct Masthead;

impl PanelPage for Masthead {
    type User = User;
    const SLUG: &'static str = "masthead";

    fn title() -> halogen::i18n::Label {
        "Masthead".into()
    }
}

impl Page for Masthead {
    type Data = ();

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

    fn title() -> halogen::i18n::Label {
        "Style guide".into()
    }
}

impl Page for StyleGuide {
    type Data = ();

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
    support::configure(panel())
        .with_services(|app| {
            app.instance(Pitches::default());
        })
        .create()
}

/// The Inertia version of the panel's pages, which an Inertia visit sends.
async fn version(app: &Application) -> String {
    let page = app
        .halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&PUBLISHER)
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
fn a_subscription_that_no_provider_confirms_fails_the_boot() {
    let panel = Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .requires_tenant_subscription()
        .page::<StyleGuide>();
    let report = boot_report(&panel);
    assert!(
        report.contains("the panel and the `style-guide` page say whether"),
        "{report}"
    );
    assert!(report.contains("`.tenant_billing_provider(provider)`"), "{report}");
}

#[test]
fn a_billing_page_that_a_resource_takes_fails_the_boot() {
    let panel = panel().tenant_billing_route_slug("pitches");
    let report = boot_report(&panel);
    assert!(report.contains("its billing page is at `pitches`"), "{report}");
}

#[laravel::test(app = create)]
async fn a_subscribed_tenant_opens_its_pages(app: Application) {
    app.halogen()
        .tenant(&FORGE)
        .index::<PitchResource>()
        .acting_as(&PUBLISHER)
        .await
        .assert_ok();
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&PUBLISHER)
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
        .acting_as(&PUBLISHER)
        .await;
    visit
        .assert_status(303)
        .assert_redirect_to("http://localhost/admin/anvil/billing");
    app.halogen()
        .tenant(&FORGE)
        .page::<Masthead>()
        .acting_as(&PUBLISHER)
        .with_cookies_from(&visit)
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "The Anvil has no active subscription.");
    for path in ["/admin/anvil", "/admin/anvil/masthead", "/admin/anvil/pitches/draft"] {
        app.get(path)
            .acting_as(&PUBLISHER)
            .await
            .assert_redirect_to("http://localhost/admin/anvil/billing");
    }
}

#[laravel::test(app = create)]
async fn a_resource_that_needs_no_subscription_stays_open_to_an_unsubscribed_tenant(app: Application) {
    app.halogen()
        .tenant(&ANVIL)
        .index::<StyleDeskResource>()
        .acting_as(&PUBLISHER)
        .await
        .assert_ok();
    app.get("/admin/anvil/pitches")
        .acting_as(&PUBLISHER)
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
        .acting_as(&PUBLISHER)
        .await
        .assert_status(303)
        .assert_redirect_to("http://localhost/admin/anvil/billing");
    assert_eq!(titles(&app).await, ["draft"]);
    app.halogen()
        .tenant(&ANVIL)
        .update_raw::<PitchResource>("draft", json!({ "title": "renamed" }))
        .header("accept", "application/json")
        .acting_as(&PUBLISHER)
        .await
        .assert_status(402);
    assert_eq!(titles(&app).await, ["draft"]);
    app.halogen()
        .tenant(&FORGE)
        .update_raw::<PitchResource>("draft", json!({ "title": "renamed" }))
        .acting_as(&PUBLISHER)
        .await
        .assert_redirect();
    assert_eq!(titles(&app).await, ["renamed"]);
}

#[laravel::test(app = create)]
async fn the_billing_page_and_the_pages_that_say_so_stay_open(app: Application) {
    app.get("/admin/anvil/billing")
        .acting_as(&PUBLISHER)
        .await
        .assert_redirect_to("https://billing.example.com/portal/anvil");
    app.get("/admin/anvil/billing")
        .header("x-inertia", "true")
        .header("x-inertia-version", version(&app).await)
        .acting_as(&PUBLISHER)
        .await
        .assert_status(409)
        .assert_header("x-inertia-location", "https://billing.example.com/portal/anvil");
    app.halogen()
        .tenant(&ANVIL)
        .page::<StyleGuide>()
        .acting_as(&PUBLISHER)
        .await
        .assert_ok();
    app.post("/admin/anvil/logout")
        .acting_as(&PUBLISHER)
        .await
        .assert_redirect();
}

/// The panel with its programs, which only a tenant's subscription opens.
fn create_with_programs() -> Application {
    support::configure(panel().access_tokens::<AccessTokens>().mcp(Mcp::new()).api(Api::new()))
        .with_services(|app| {
            app.instance(Pitches::default());
        })
        .create()
}

#[laravel::test(app = create_with_programs)]
async fn the_api_s_document_says_what_needs_a_subscription(app: Application) {
    let api = app.halogen().tenant(&FORGE).api(&PUBLISHER);
    let document = api.openapi().await.json();
    let paths = document["paths"].as_object().unwrap();
    let is_gated = |path: &str| -> Vec<bool> {
        let operations = paths[path].as_object().unwrap().values();
        operations
            .filter_map(|operation| operation.get("responses"))
            .map(|responses| responses.get("402").is_some())
            .collect()
    };
    assert_eq!(is_gated("/pitches/{key}"), [true, true]);
    assert_eq!(is_gated("/style-desk/{key}"), [false, false]);
}

#[laravel::test(app = create_with_programs)]
async fn an_unsubscribed_tenants_programs_get_a_402(app: Application) {
    pitch(&app, "draft").await;
    let api = |tenant| {
        app.halogen()
            .tenant(tenant)
            .api(&PUBLISHER)
            .scopes([Scope::Read, Scope::Write])
    };
    let anvil = api(&ANVIL);
    anvil.index::<PitchResource>().await.assert_status(402);
    anvil.get::<PitchResource>("draft").await.assert_status(402);
    anvil
        .patch::<PitchResource>("draft", json!({ "title": "renamed" }))
        .header("if-match", "*")
        .await
        .assert_status(402);
    assert_eq!(titles(&app).await, ["draft"]);
    anvil.index::<StyleDeskResource>().await.assert_ok();
    api(&FORGE).index::<PitchResource>().await.assert_ok();

    let mcp = |tenant| {
        app.halogen()
            .tenant(tenant)
            .mcp(&PUBLISHER)
            .scopes([Scope::Read, Scope::Write])
    };
    let pitches = json!({ "resource": "pitches" });
    mcp(&ANVIL)
        .tool(Tool::ListRecords, pitches.clone())
        .await
        .assert_tool_error("subscription_required");
    mcp(&ANVIL)
        .tool(Tool::ListRecords, json!({ "resource": "style-desk" }))
        .await
        .assert_ok();
    mcp(&FORGE).tool(Tool::ListRecords, pitches).await.assert_ok();
}
