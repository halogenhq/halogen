---
title: Test server extensions and stores
description: Check plugins in any panel, test a plugin crate without an application of its own, and check component props and record stores.
type: how-to
related:
  - testing/index
  - plugins/publish
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Check the contracts your server extensions implement before you test what they do. A plugin conforms in each panel it supports, a custom component receives the props its schema describes, and a record store pages, searches and writes as the panel expects. Set up [feature tests](set-up.md) first; a plugin crate, which has no application of its own, gets one from Halogen.

## Check a plugin

`assert_plugin_conforms::<U, P, R>()` boots the plugin `P`, built with its `Default`, in an `Admin` panel of its own, without tenants, with the renderer `R` and the plugin's default config section. It fails when the plugin or one of its asset modules was built for another schema version, when the panel's boot check reports a problem, such as a component that no asset module lists, and when the schema of a resource or a render hook doesn't read back as the types the renderer is generated from. It needs no application, so it runs as a plain `#[test]`:

```rust,no_run,test_harness {title="tests/stock_alerts_plugin.rs"}
use app::admin::plugins::StockAlerts;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen_react::React;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, StockAlerts, React>();
}
```

With the `contract-checks` feature, the check also validates the props that the panel sets once on each component of the plugin's asset modules, on its resources and its render hooks, against the component's `resources/js/halogen/<name>.schema.json`. It reads the schemas in the crate that the plugin's `MANIFEST_DIR` names, or else in the crate whose tests run, so a plugin crate's schemas are checked in your application's tests as in the crate's own. A failure names the component, its owner, the JSON pointer and the rule. Props that a hook computes with `props_with` exist only in a request: a feature test reads them from the page's `renderHookProps`.

Run it once for each renderer the plugin claims. It doesn't run the plugin's async `boot` or its `services`, and doesn't read the application's public files: [`assert_panel_boots`](smoke-tests.md) checks the application's configured panel, with the values its `plugin_with` calls set, which a feature test boots.

## Check a plugin in a panel of its own ID and tenant

`assert_plugin_conforms_in::<P, R, _, _>(panel)` runs the same checks in the panel that the test builds: a panel of any ID, with a tenant, and with the resources and pages that a plugin generic over your resource or page needs beside it. Under a tenant the boot check also asks each of the plugin's resources whose records they are, so a resource without a tenant ownership fails there:

```rust,no_run,test_harness {title="tests/maintenance_banner.rs"}
# mod maintenance_banner {
#     use halogen::{Panel, PanelId, Plugin, schema};
#     use laravel::auth::Authenticatable;
#     use serde::Serialize;
#     #[derive(Default)]
#     pub struct MaintenanceBanner;
#     impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
#         const ID: &'static str = "maintenance-banner";
#         const SCHEMA: u32 = schema::VERSION;
#         type Config = ();
#         fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
#             panel
#         }
#     }
# }
use app::models::User;
use halogen::testing::assert_plugin_conforms_in;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use maintenance_banner::MaintenanceBanner;

/// The panel of the store's suppliers, beside the admin panel.
struct Suppliers;

impl PanelId for Suppliers {
    const ID: &'static str = "suppliers";
}

#[test]
fn the_banner_conforms_in_the_suppliers_panel() {
    let panel = Panel::new(any_user::<User>).id::<Suppliers>().path("/suppliers");
    assert_plugin_conforms_in::<MaintenanceBanner, React, _, _>(panel);
}
```

The maintenance banner is a plugin of any panel, `Plugin<U, P>` for every `P: PanelId`. A plugin of one panel's ID, such as Shop's Stock alerts, which implements `Plugin<User>` for the admin panel alone, compiles only in a panel of that ID. Add `.tenant::<T>()` to the panel to check a plugin that a panel with tenants installs.

## Test a plugin crate

A plugin generic over the application's user, as [Package and publish a plugin](../plugins/publish.md#make-it-generic-over-the-applications-user) builds it, has no user model to test with. `halogen::testing::FixtureUser` stands in, and each request names one with `acting_as`. A plugin whose user trait asks something of the user implements that trait for `FixtureUser`, as an application implements it for its own `User`, in the crate's unit tests under `src/`: Rust's orphan rule refuses the implementation in `tests/`, where both the trait and the type belong to other crates. A plugin bounded by `Authenticatable + Serialize` alone, as the maintenance banner is, tests from `tests/`.

`plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds the application of a plugin crate's tests, as laravel-rust's [packages guide](https://laravel.com/rust/docs/0.x/packages#testing-packages) builds a package's: the `testing` environment, the panel as its provider, the session guard over fixture users and `refresh_database` on an in-memory SQLite database. The panel runs the plugin's `config` and `services` as an application's panel does, so each test migrates afresh from the migrations that your plugin's `services` adds. Enable laravel-rust's `database-sqlite` feature in the crate's dev-dependencies. The function returns the `ApplicationBuilder`, so a test adds what its plugin needs, and a crate that tests on PostgreSQL too replaces `DATABASE_URL` with `with_env`:

```rust,no_run,test_harness {title="tests/common/mod.rs"}
# mod maintenance_banner {
#     use halogen::{Panel, PanelId, Plugin, schema};
#     use laravel::auth::Authenticatable;
#     use serde::Serialize;
#     #[derive(Default)]
#     pub struct MaintenanceBanner;
#     impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
#         const ID: &'static str = "maintenance-banner";
#         const SCHEMA: u32 = schema::VERSION;
#         type Config = ();
#         fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
#             panel
#         }
#     }
# }
use halogen::testing::{FixtureUser, plugin_app};
use halogen::{Panel, any_user};
use halogen_react::React;
use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use maintenance_banner::MaintenanceBanner;

pub fn configure() -> ApplicationBuilder {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<MaintenanceBanner>();
    plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
}

pub fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn the_banner_shows_above_the_dashboard(app: Application) {
    app.get("/admin")
        .acting_as(&FixtureUser::new(1, "Ada"))
        .await
        .assert_ok();
}
```

The fixture user's provider finds no user by its key, so every request names its user with `acting_as`, and no test signs in with a password. A test of a value the application configures in code adds the plugin with `plugin_with` instead.

## Check a custom component's props

With `contract-checks`, `assert_custom_props(&panel, component, schema)` validates serialized static props against the component's `.schema.json`. It visits resources, schema pages and render hooks, including plugins. Failures name the location, JSON pointer and rule; an unused component also fails.

Request-computed hook props, custom page props and widget content are outside this static check. Test those through the endpoint that supplies them. Generate TypeScript from the same schema with `json2ts`.

```rust,no_run,test_harness {title="tests/components.rs"}
use halogen::testing::assert_custom_props;

#[test]
fn the_stock_stepper_receives_what_its_schema_describes() {
    let schema = std::fs::read_to_string("resources/js/halogen/stock-stepper.schema.json")
        .expect("the stepper's schema");
    assert_custom_props(&app::admin::panel(), "StockStepper", &schema);
}
```

```text
the props of `StockStepper` aren't what its schema describes:
- ProductResource, at `/step`: "1" is not of type "integer" (/properties/step/type)
```

## Check a record store

Build `StoreFixtures` with visible keys, search results, a tied sort and an unreachable key. Writable stores also need create and update data. Populate the service fake before calling `assert_store_conforms::<S, User>(&app, fixtures).await?`.

The assertion checks stable pages of two, totals, search, key tiebreaks, reachable records and supported writes. Writable stores must refuse stale versions as `Stored::Stale`. Run tenant-aware stores inside scope and add cross-tenant resource requests; model-based isolation assertions can't inspect store rows.

```rust,no_run,test_harness {title="tests/rate_cards.rs"}
use app::models::User;
use halogen::testing::prelude::*;
use serde::Serialize;

#[derive(halogen::Row, Serialize, Clone)]
pub struct RateCard {
    #[row(key)]
    pub service: String,
    pub zone: String,
}

pub fn fixtures(admin: &User) -> StoreFixtures<'_, User, RateCard> {
    StoreFixtures::new(admin, ["dhl-express", "ups-ground", "usps-priority"])
        .search("ground", ["ups-ground"])
        .sort(RateCard::zone)
        .outside("fedex-freight")
}
```

## Check a renderer

Renderer authors call `assert_renderer_conforms::<R>()`, imported by name. It checks the ID, schema version, bundle files, manifest, shared modules, generator stubs and stylesheet package path. The package path check doesn't read npm files.

Frontend drawing and element behavior belong to the [shared conformance guide](../../shared/frontend-conformance.md), which covers corpus, element, accessibility and browser checks.

```rust,no_run,test_harness {title="tests/contract.rs"}
use halogen_react::React;

#[test]
fn the_renderer_keeps_the_contract() {
    halogen::testing::assert_renderer_conforms::<React>();
}
```

## See also

- How-to: [Package and publish a plugin](../plugins/publish.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Reference: [Testing helpers and assertions](reference.md)
