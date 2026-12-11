//! What a plugin adds to the settings of the host's panel, a hostile configuration that the reference
//! app has no place for: a plugin that adds a navigation group, a second factor or a source of the
//! Content Security Policy keeps the host's own, and one that sets a setting of one value that the
//! host or another plugin set fails the boot, which names it.

use std::panic::{AssertUnwindSafe, catch_unwind};

use halogen::auth::{
    Challenge, ChallengeInput, MultiFactorAuthentication, MultiFactorAuthenticationProvider, Prepared,
};
use halogen::csp::Directive;
use halogen::custom::BoxFuture;
use halogen::form::Form;
use halogen::testing::prelude::*;
use halogen::{
    Colors, Density, HasLabel, Icon, NavigationGroup, NavigationItem, Page, Panel, PanelId, PanelPage, PanelUser,
    Plugin, Renderer, any_user, schema,
};
use laravel::auth::{Access, Authenticatable, UserProvider};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::Value;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
struct User {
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

const USER: User = User { id: 1 };

/// The groups of the sidebar.
#[derive(Clone, Copy, HasLabel)]
enum Desk {
    Sales,
    Catalog,
    Marketing,
}

/// A second factor that nobody turned on, whose ID tells the host's from the plugin's.
struct Codes(&'static str);

impl MultiFactorAuthenticationProvider<User> for Codes {
    fn id(&self) -> &'static str {
        self.0
    }

    fn is_enabled(&self, _user: &User) -> bool {
        false
    }

    fn input(&self) -> ChallengeInput {
        ChallengeInput::Code { length: 6 }
    }

    fn find_user<'a>(&'a self, id: i64) -> BoxFuture<'a, Option<User>> {
        Box::pin(async move { Ok(Some(User { id })) })
    }

    fn prepare<'a>(&'a self, _challenge: Challenge<'a, User>) -> BoxFuture<'a, Prepared> {
        Box::pin(async { Ok(Prepared::Ready) })
    }

    fn verify<'a>(&'a self, _challenge: Challenge<'a, User>, _answer: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async { Ok(false) })
    }

    fn disable<'a>(&'a self, _user: &'a mut User) -> BoxFuture<'a, ()> {
        Box::pin(async { Ok(()) })
    }
}

/// The user's profile, where the second factors are listed.
struct Profile;

impl PanelPage for Profile {
    type User = User;
    const SLUG: &'static str = "profile";
}

impl Page for Profile {
    type Data = ();

    const TITLE: &'static str = "Profile";

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A plugin that adds to the host's settings: a group of the host's without an icon, a group of its
/// own with its item, a second factor and its CDN's images.
#[derive(Default)]
struct Extras;

impl Plugin<User> for Extras {
    const ID: &'static str = "extras";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel
            .navigation_group(NavigationGroup::new(Desk::Catalog).collapsible())
            .navigation_group(NavigationGroup::new(Desk::Marketing).icon(Icon::Megaphone))
            .navigation_item(
                NavigationItem::new("Campaigns")
                    .url("/admin/campaigns")
                    .group(Desk::Marketing),
            )
            .multi_factor_authentication_provider(Codes("sms"))
            .content_security_policy(|csp| csp.add(Directive::ImgSrc, ["https://cdn.extras.example"]))
    }
}

/// A theme plugin that sets the density and the colors, which only a host that sets neither leaves
/// it.
#[derive(Default)]
struct Sunset;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Sunset {
    const ID: &'static str = "sunset";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.density(Density::Compact).colors(Colors::new().primary("#e8590c"))
    }
}

/// Another theme plugin, which sets the density too.
#[derive(Default)]
struct Dusk;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Dusk {
    const ID: &'static str = "dusk";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.density(Density::Comfortable)
    }
}

/// A plugin that builds a policy of its own, which drops the host's sources, and sends the reports
/// to its own service.
#[derive(Default)]
struct Reporter;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Reporter {
    const ID: &'static str = "reporter";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.content_security_policy(|_| {
            halogen::csp::ContentSecurityPolicy::default().report_to("https://reports.example/csp")
        })
    }
}

/// The host's panel, with its groups, items, second factor and CDN, and the plugin that adds to them.
fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .profile::<Profile>()
        .navigation_groups([
            NavigationGroup::new(Desk::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Desk::Catalog).icon(Icon::Store),
        ])
        .navigation_item(NavigationItem::new("Orders").url("/admin/orders").group(Desk::Sales))
        .navigation_item(
            NavigationItem::new("Products")
                .url("/admin/products")
                .group(Desk::Catalog),
        )
        .multi_factor_authentication(MultiFactorAuthentication::new().provider(Codes("voice")))
        .content_security_policy(|csp| {
            csp.add(Directive::ImgSrc, ["https://cdn.host.example"])
                .report_to_panel()
        })
        .plugin::<Extras>()
}

fn configure() -> ApplicationBuilder {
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
}

fn create() -> Application {
    configure().create()
}

/// The report that `panel` fails to boot with.
fn boot_report(panel: &Panel<User>) -> String {
    let panic = catch_unwind(AssertUnwindSafe(|| assert_panel_boots(panel))).expect_err("the panel boots");
    *panic.downcast::<String>().expect("the report")
}

/// The sidebar's group of `label`.
fn group<'a>(page: &'a AssertableHalogenPage, label: &str) -> &'a Value {
    page.prop("panel.navigation")
        .and_then(Value::as_array)
        .and_then(|groups| groups.iter().find(|group| group["label"] == label))
        .unwrap_or_else(|| panic!("expected the sidebar's group `{label}`"))
}

#[test]
fn a_panel_whose_plugin_adds_to_its_settings_boots() {
    assert_panel_boots(&panel());
}

#[laravel::test(app = create)]
async fn a_plugins_navigation_group_keeps_the_hosts_groups_and_their_icons(app: Application) {
    let page = app
        .halogen()
        .page::<Profile>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen();
    let labels: Vec<&str> = page
        .prop("panel.navigation")
        .and_then(Value::as_array)
        .expect("the panel shares its navigation")
        .iter()
        .filter_map(|group| group["label"].as_str())
        .collect();
    assert_eq!(labels, ["Sales", "Catalog", "Marketing"]);
    assert_eq!(group(&page, "Sales")["icon"], "shopping-cart");
    let catalog = group(&page, "Catalog");
    assert_eq!(catalog["icon"], "store", "the host's icon stays");
    assert_eq!(catalog["collapsible"], true, "the plugin's setting joins it");
    assert_eq!(catalog["items"][0]["label"], "Products");
    let marketing = group(&page, "Marketing");
    assert_eq!(marketing["icon"], "megaphone");
    assert_eq!(marketing["items"][0]["label"], "Campaigns");
}

#[laravel::test(app = create)]
async fn a_plugins_second_factor_joins_the_hosts(app: Application) {
    app.halogen()
        .page::<Profile>()
        .acting_as(&USER)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("multiFactorAuthentication.providers.0.id", "voice")
        .equals("multiFactorAuthentication.providers.1.id", "sms")
        .missing("multiFactorAuthentication.providers.2");
}

#[laravel::test(app = create)]
async fn a_plugins_source_joins_the_hosts_policy(app: Application) {
    let login = app.get("/admin/login").await;
    login.assert_ok();
    let policy = login.header("content-security-policy").expect("the panel's policy");
    let images = policy
        .split(';')
        .map(str::trim)
        .find(|directive| directive.starts_with("img-src"))
        .expect("an img-src");
    assert!(images.contains("https://cdn.host.example"), "{policy}");
    assert!(images.contains("https://cdn.extras.example"), "{policy}");
    assert!(
        policy.contains("/admin/csp-reports"),
        "the host's reports stay: {policy}"
    );
}

#[test]
fn a_plugin_that_sets_what_the_host_set_is_named_in_the_boot_report() {
    let report = boot_report(&panel().density(Density::Compact).plugin::<Sunset>());
    assert!(
        report.contains("the `sunset` plugin: it sets `density`, which the panel sets as well"),
        "{report}"
    );
    assert!(
        !report.contains("`colors`"),
        "the host leaves the colors to the plugin: {report}"
    );

    let report = boot_report(&panel().colors(Colors::new().primary("#3654d5")).plugin::<Sunset>());
    assert!(
        report.contains("the `sunset` plugin: it sets `colors`, which the panel sets as well"),
        "{report}"
    );

    let report = boot_report(&panel().plugin::<Sunset>().plugin::<Dusk>());
    assert!(
        report.contains("the `dusk` plugin: it sets `density`, which the `sunset` plugin sets as well"),
        "{report}"
    );

    assert_panel_boots(&panel().plugin::<Sunset>());
}

#[test]
fn a_plugin_that_replaces_the_hosts_policy_is_named_in_the_boot_report() {
    let report = boot_report(&panel().plugin::<Reporter>());
    assert!(
        report.contains("the `reporter` plugin: its `content_security_policy` drops a source that an earlier call"),
        "{report}"
    );
    assert!(
        report.contains(
            "the `reporter` plugin: it sets `ContentSecurityPolicy::report_to`, which the panel sets as well"
        ),
        "{report}"
    );
}

#[test]
fn two_second_factors_of_one_id_fail_the_boot_whoever_adds_them() {
    let report = boot_report(&panel().multi_factor_authentication_provider(Codes("sms")));
    assert!(report.contains("two providers with the ID `sms`"), "{report}");
}
