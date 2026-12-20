//! Tenant domains, with a fixture of two publications, each on a host of its own under
//! `{tenant}.example.com`, and an editor of The Forge alone: a host whose tenant doesn't exist or
//! that the user doesn't belong to is a `404`, the panel's own path leads to the default tenant's
//! host, and the panel's own pages stay on `APP_URL`'s host.

use halogen::form::Form;
use halogen::testing::prelude::*;
use halogen::{Page, Panel, PanelPage, any_user};
use laravel::auth::Access;
use laravel::testing::prelude::*;

#[path = "support/pitches.rs"]
mod pitches;
pub mod support;
use pitches::{PitchResource, Pitches};

use support::renderer::Fixture;
use support::tenants::{FORGE, PUBLISHER, Publication};
use support::{EDITOR, User, Write, boot_report};

/// The masthead of the publication that the host names.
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

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .tenant::<Publication>()
        .tenant_domain("{tenant}.example.com")
        .page::<Masthead>()
}

fn create() -> Application {
    support::configure(panel().resource::<PitchResource>())
        .with_services(|app| {
            app.instance(Pitches::default());
        })
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Write>()
                    .path("/write")
                    .renderer::<Fixture>()
                    .tenant::<Publication>()
                    .tenant_route_prefix("publication")
                    .page::<Masthead>(),
            );
        })
        .create()
}

#[test]
fn a_tenant_domain_is_a_host_with_one_tenant_label() {
    let report = boot_report(&panel().tenant_domain("https://{tenant}.example.com"));
    assert!(
        report.contains("its tenant domain `https://{tenant}.example.com` isn't a host with one `{tenant}` label"),
        "{report}"
    );
}

#[test]
fn a_tenant_domain_takes_nothing_that_shapes_a_path() {
    let report = boot_report(&panel().tenant_route_prefix("publication"));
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
    let report = boot_report(&panel);
    assert!(report.contains("it sets `tenant_domain` without tenants"), "{report}");
}

#[laravel::test(app = create)]
async fn a_path_prefix_applies_only_to_the_panel_that_sets_it(app: Application) {
    app.get("/write")
        .acting_as(&EDITOR)
        .await
        .assert_redirect_to("/write/publication/forge");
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
    app.get("/write/publication/anvil/masthead")
        .acting_as(&EDITOR)
        .await
        .assert_not_found();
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
async fn a_page_loads_its_messages_from_the_host_that_it_is_on(app: Application) {
    for (url, user) in [
        ("http://forge.example.com/admin/masthead", Some(&EDITOR)),
        ("http://localhost/admin/login", None),
    ] {
        let page = match user {
            Some(user) => app.get(url).acting_as(user).await,
            None => app.get(url).await,
        };
        let page = page.assert_ok().assert_halogen();
        let catalog = page
            .prop("panel.catalogUrl")
            .and_then(|url| url.as_str())
            .expect("a URL")
            .to_owned();
        let host = &url[..url.find("/admin").expect("the panel's path")];
        app.get(format!("{host}{catalog}"))
            .await
            .assert_ok()
            .assert_header("cache-control", "public, max-age=31536000, immutable");
    }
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

#[laravel::test(app = create)]
async fn the_host_limits_a_publishers_list_to_one_title(app: Application) {
    for (host, own, other) in [
        ("forge", "forge-pitch", "anvil-pitch"),
        ("anvil", "anvil-pitch", "forge-pitch"),
    ] {
        app.get(format!("http://{host}.example.com/admin/pitches"))
            .acting_as(&PUBLISHER)
            .await
            .assert_ok()
            .assert_halogen()
            .assert_count_table_records(1)
            .assert_can_see_table_records([own])
            .assert_can_not_see_table_records([other]);
    }
}
