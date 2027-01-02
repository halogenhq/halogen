//! What the panels of an application register in it: the service providers that their plugins bring, once whichever
//! panels add the plugin, what they add to `halogen:prune`, the schedule that runs it, and the files that they share, in
//! each application of a process.

use std::fs;

use halogen::{Panel, PanelId, PanelUser, Plugin, any_user, schema};
use laravel::config::{Config, Env, Section};
use laravel::container::{Inject, Registrar};
use laravel::foundation::{ApplicationBuilder, Providers, ServiceProvider};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

pub mod support;

use support::renderer::Fixture;
use support::{User, Write};

/// The names that the plugin's provider registered, one for each time that it ran.
#[derive(Default)]
struct Links {
    names: Vec<&'static str>,
}

async fn links(links: Inject<Links>) -> String {
    links.names.join(",")
}

#[derive(Clone, Section)]
struct LinksConfig {
    #[env("LINKS_PATH", default = "/links")]
    path: String,
}

struct LinksServiceProvider(&'static str);

impl ServiceProvider for LinksServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.builder::<Links>().names.push(self.0);
        let path = app.config().section::<LinksConfig>().path.clone();
        app.routing().web(move |route| {
            route.get(&path, links);
        });
    }
}

/// A plugin whose provider each panel gives the panel's own value.
struct LinksPlugin(&'static str);

impl<U: PanelUser, P: PanelId> Plugin<U, P> for LinksPlugin {
    const ID: &'static str = "links";
    const SCHEMA: u32 = schema::VERSION;
    type Config = LinksConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(LinksServiceProvider(self.0));
    }

    fn register(&self, panel: Panel<U, P>, _config: &LinksConfig) -> Panel<U, P> {
        panel
    }
}

/// A plugin that always adds another.
#[derive(Default)]
struct Website;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Website {
    const ID: &'static str = "website";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.plugin_with(LinksPlugin("website"))
    }
}

/// A plugin that adds another for a setting, with or without that plugin's provider.
#[derive(Default)]
struct Suite<const BRINGS: bool>;

#[derive(Clone, Default)]
struct SuiteConfig {
    has_links: bool,
}

impl<U: PanelUser, P: PanelId, const BRINGS: bool> Plugin<U, P> for Suite<BRINGS> {
    const ID: &'static str = "suite";
    const SCHEMA: u32 = schema::VERSION;
    type Config = SuiteConfig;

    fn providers(&self, providers: &mut Providers) {
        if BRINGS {
            providers.add(LinksServiceProvider("suite"));
        }
    }

    fn register(&self, panel: Panel<U, P>, config: &SuiteConfig) -> Panel<U, P> {
        if config.has_links {
            panel.plugin_with(LinksPlugin("suite"))
        } else {
            panel
        }
    }
}

fn admin() -> Panel<User> {
    Panel::new(any_user::<User>).renderer::<Fixture>()
}

fn write() -> Panel<User, Write> {
    Panel::new(any_user::<User>)
        .id::<Write>()
        .path("/write")
        .renderer::<Fixture>()
}

fn two_panels<A: PanelId, B: PanelId>(first: Panel<User, A>, second: Panel<User, B>) -> ApplicationBuilder {
    support::configure(first).with_providers(|providers| {
        providers.add(second);
    })
}

fn with_a_plugin_twice() -> Application {
    two_panels(
        admin().plugin_with(LinksPlugin("admin")),
        write().plugin_with(LinksPlugin("write")),
    )
    .with_env("LINKS_PATH", "/old-links")
    .create()
}

#[laravel::test(app = with_a_plugin_twice)]
async fn a_plugin_of_two_panels_registers_its_provider_once_with_the_first_panels_value(app: Application) {
    app.get("/old-links").await.assert_ok().assert_see("admin");
    let registered = app.providers().names().filter(|name| name.contains("Links")).count();
    assert_eq!(registered, 1, "{:?}", app.providers());
}

fn with_a_plugin_of_a_plugin() -> Application {
    support::create(admin().plugin::<Website>())
}

#[laravel::test(app = with_a_plugin_of_a_plugin)]
async fn a_plugin_that_another_adds_brings_its_provider(app: Application) {
    app.get("/links").await.assert_ok().assert_see("website");
}

fn suite<const BRINGS: bool>(has_links: bool) -> Application {
    support::configure(admin().plugin::<Suite<BRINGS>>())
        .with_config(move |config, _| {
            config.set(SuiteConfig { has_links });
        })
        .create()
}

#[laravel::test]
async fn a_plugin_added_under_a_setting_needs_its_provider_from_the_plugin_that_adds_it() {
    suite::<true>(true).boot().await.unwrap();
    suite::<false>(false).boot().await.unwrap();
    let error = suite::<false>(true).boot().await.unwrap_err().to_string();
    assert!(
        error.contains(
            "the plugin `links` is added under a setting, which is read after the service providers are known, so its \
             `LinksServiceProvider` isn't registered: add it in the `providers` of the plugin that adds `links`, \
             whatever the setting says"
        ),
        "{error}"
    );
}

/// A plugin that keeps the deliveries of a webhook.
struct Deliveries {
    is_locked: bool,
}

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Deliveries {
    const ID: &'static str = "deliveries";
    const SCHEMA: u32 = schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let is_locked = self.is_locked;
        panel.on_prune("webhook deliveries", move || async move {
            if is_locked {
                return Err(laravel::Error::msg("the table is locked"));
            }
            Ok(3)
        })
    }
}

fn with_deliveries() -> Application {
    two_panels(
        admin().plugin_with(Deliveries { is_locked: true }),
        write().plugin_with(Deliveries { is_locked: false }),
    )
    .create()
}

#[laravel::test(app = with_deliveries)]
async fn a_prune_runs_the_part_of_a_plugin_and_the_rest_when_one_fails(app: Application) {
    app.command("halogen:prune")
        .await
        .assert_failed()
        .assert_error_output_contains(
            "The webhook deliveries of the panel at `/admin` couldn't be deleted, as the error log reports.",
        )
        .assert_error_output_contains("Deleted 3 webhook deliveries of the panel at `/write`.");
}

async fn prunes_at(app: &Application, time: &str) -> usize {
    app.travel_to(time.parse::<Timestamp>().unwrap());
    let run = app.command("schedule:run").await;
    run.assert_successful();
    run.error_output().matches("halogen:prune").count()
}

#[laravel::test]
async fn the_panels_of_an_application_schedule_one_prune_an_hour() {
    let app = two_panels(admin(), write()).create();
    assert_eq!(prunes_at(&app, "2026-10-05T12:00:00Z").await, 0);
    assert_eq!(prunes_at(&app, "2026-10-05T12:30:00Z").await, 1);
    assert_eq!(prunes_at(&app, "2026-10-05T13:30:00Z").await, 1);
}

#[laravel::test]
async fn a_prune_that_the_application_schedules_stands_for_the_panels() {
    let app = two_panels(admin(), write())
        .with_schedule(|schedule, _| {
            schedule.command("halogen:prune").hourly();
        })
        .create();
    assert_eq!(prunes_at(&app, "2026-10-05T12:00:00Z").await, 1);
    assert_eq!(prunes_at(&app, "2026-10-05T12:30:00Z").await, 0);
    assert_eq!(prunes_at(&app, "2026-10-05T13:00:00Z").await, 1);
}

#[laravel::test]
async fn each_application_of_a_process_serves_the_files_that_its_panels_share() {
    let base = std::env::temp_dir().join(format!("halogen-shared-files-{}", std::process::id()));
    fs::create_dir_all(base.join("public/build")).unwrap();
    fs::write(base.join("public/build/theme.css"), "body { color: teal }").unwrap();
    let application = || {
        two_panels(admin().theme("/build/theme.css"), write().theme("/build/theme.css"))
            .with_env("APP_BASE_PATH", base.to_string_lossy())
            .create()
    };
    for app in [application(), application()] {
        app.get("/admin/login").await.assert_ok();
        app.get("/write/login").await.assert_ok();
        app.get("/build/theme.css").await.assert_ok().assert_see("teal");
        app.get("/vendor/halogen-fixture/app.css").await.assert_ok();
    }
    fs::remove_dir_all(base).unwrap();
}
