---
title: Package and publish a plugin
description: Package a plugin as a crate for any application's user and panel, embed its assets, discover its settings, test it and publish it.
type: how-to
related:
  - plugins/build
  - plugins/reference
  - testing/extensions
  - extending/custom-elements
  - getting-started/compatibility
prerequisites:
  - plugins/build
---

A published plugin is a crate that any application adds to its panels: its declarations, its settings, its built assets and its tests travel together, and it knows nothing of the application's models. Build and test the feature inside an application with [Build a plugin](build.md) first, then package it as this page does.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element
```

The command creates `packages/maintenance-banner` with a Cargo manifest, the library's declaration and embedded custom-element assets. It prints the path dependency, the provider and the panel registration to add to the application you develop it in, so its configuration and its deployed files are exercised together.

## Make it a plugin of any panel

A maintenance banner depends on the panel's interfaces rather than on Shop's models, so it implements `Plugin<U, P>` for every user and every panel ID:

```rust,standalone_crate {title="packages/maintenance-banner/src/lib.rs"}
# const BUNDLE: laravel::embed::Embedded =
#     laravel::embed!("src/admin/plugins/stock_alerts/dist");
use halogen::{
    AssetModule, CustomElements, HookComponent, Panel, PanelId, Plugin, RenderHook,
};
use laravel::auth::Authenticatable;
use laravel::config::Section;
use serde::Serialize;

const MODULE: &str = "maintenance-banner.js";

/// Settings supplied by each deployment.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    /// An absent message hides the banner.
    #[env("MAINTENANCE_BANNER")]
    pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaintenanceBannerProps {
    pub message: String,
}

pub struct Banner;

impl HookComponent for Banner {
    const COMPONENT: &'static str = "MaintenanceBannerNotice";
    type Props = MaintenanceBannerProps;
}

/// A banner above each signed-in page's heading.
#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    // This version describes the prebuilt assets embedded in the crate.
    const SCHEMA: u32 = 1;
    type Config = MaintenanceBannerConfig;

    fn register(
        &self,
        panel: Panel<U, P>,
        config: &MaintenanceBannerConfig,
    ) -> Panel<U, P> {
        let module =
            AssetModule::embedded::<CustomElements>("maintenance-banner", BUNDLE, MODULE)
                .components([Banner::COMPONENT])
                .stylesheets(["maintenance-banner.css"])
                .schema(1);
        match &config.message {
            Some(message) => panel
                .render_hook::<Banner>(
                    RenderHook::ContentBefore,
                    MaintenanceBannerProps { message: message.clone() },
                )
                .asset_module(module),
            None => panel,
        }
    }
}
# fn main() {}
```

Keep the real `BUNDLE` as `laravel::embed!("dist")` in the crate; the sample's hidden setup supplies files only for compilation. An absent message registers neither the hook nor the module.

## Make it generic over the application's user

A plugin with resources and pages of its own declares them over its own models, and over the application's user through a trait of its own, since it can't name the application's `User`. The declarations are generic in ordinary Rust: the `impl` takes one type parameter bound by the plugin's trait, which its type takes, and the macros carry the parameter and its bounds into everything they generate:

```rust,standalone_crate {title="packages/announcements/src/lib.rs"}
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

/// What the announcements need from the application's user.
pub trait AnnouncementsUser: Authenticatable + Serialize {
    /// Whether the user may publish announcements to the staff.
    fn can_publish_announcements(&self) -> bool;
}

#[model]
pub struct Announcement {
    pub id: i64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The abilities, generic over any user of the plugin's trait.
pub struct AnnouncementPolicy;

impl AnnouncementPolicy {
    pub fn view_any<U: AnnouncementsUser>(_user: &U) -> bool {
        true
    }

    pub fn create<U: AnnouncementsUser>(user: &U) -> bool {
        user.can_publish_announcements()
    }

    pub fn update<U: AnnouncementsUser>(user: &U, _announcement: &Announcement) -> bool {
        user.can_publish_announcements()
    }

    pub fn delete<U: AnnouncementsUser>(user: &U, _announcement: &Announcement) -> bool {
        user.can_publish_announcements()
    }
}

#[halogen::resource(model = Announcement, policy = AnnouncementPolicy)]
impl<U: AnnouncementsUser> AnnouncementResource<U> {
    fn form(form: Form<Announcement>) -> Form<Announcement> {
        form.components((TextInput::new(Announcement::title).required(),))
    }

    fn table(table: Table<Announcement>) -> Table<Announcement> {
        table.columns((TextColumn::new(Announcement::title).searchable(),))
    }
}

/// The staff's announcements, in any panel of any user of the plugin's trait.
#[derive(Default)]
pub struct Announcements;

impl<U: AnnouncementsUser, P: PanelId> Plugin<U, P> for Announcements {
    const ID: &'static str = "announcements";
    const SCHEMA: u32 = halogen::schema::VERSION;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.resource::<AnnouncementResource<U>>()
    }
}
# fn main() {}
```

`#[halogen::resource]` declares `pub struct AnnouncementResource<U: AnnouncementsUser>` and implements `Resource<U>` for it under the `impl`'s bounds. The application writes no macro: it implements the trait for its user, `impl announcements::AnnouncementsUser for User`, and adds `.plugin::<Announcements>()` to its panel. `#[halogen::page]` and `#[halogen::relation_manager]` take a generic `impl` the same way, as `impl<U: AnnouncementsUser> AnnouncementSettingsPage<U>`.

The policy's methods are generic functions, which laravel-rust's `Ability` takes for any user; `#[policy]` refuses a generic `impl`, so the policy is a plain one. A mistake in the generic `impl`, such as a form field over another model's column, is a compile error in the plugin's own code, where its author reads it. Such a resource takes no `user` argument, and its `export` and `import` are a compile error, since a queue restores a queued job by its type; its actions run in the request.

## Package the browser assets

Implement the banner using Shared's [custom-element guide](../../shared/custom-elements.md). Register `MaintenanceBannerNotice`, matching the typed hook declaration and the module's manifest. Include the declared CSS file and all relative imports in `dist`.

One browser contract can serve several backend packages. Keep their plugin ID, configuration names, component names and schema version aligned when you publish another edition's package.

## Discover the plugin's settings

The library supplies a provider that discovers its configuration:

```rust,standalone_crate {title="packages/maintenance-banner/src/lib.rs"}
use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;

/// The application registers this provider in `with_providers`.
pub struct MaintenanceBannerServiceProvider;

impl ServiceProvider for MaintenanceBannerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
# fn main() {}
```

The application registers the provider, then the plugin on each panel. A missing required setting fails startup with the section's name. Discovery belongs to the provider; `Plugin::register` receives the resolved values. A plugin with models adds its migrations in the same provider, with `app.migrations().add(migrations())`, as laravel-rust's [packages guide](https://laravel.com/rust/docs/0.x/packages#migrations) documents.

## Ship the bundle in the crate

Commit the embedded output and include it in the Cargo archive. An explicit package include list must cover the source, `dist`, the README and the license. Inspect the archive with `cargo package --list` before publishing.

Plain JavaScript elements ship as they are. Built renderer components must include every emitted chunk and keep the shared import map's externals. Publish an npm package when consumers need its frontend exports, with compatible core and renderer peer dependencies.

## Pin the schema version

Declare the bundle's schema number as a literal in `SCHEMA` and in every module. A mismatch stops boot:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

A dependency declaration selects the compatible Halogen releases:

```toml {title="packages/maintenance-banner/Cargo.toml"}
[dependencies]
halogen = "0.2"
```

The schema version is an integer apart from the crate's version. Recompiling a crate against another contract doesn't rewrite its prebuilt browser assets, so rebuild and verify them before declaring another schema.

## Test the crate

The crate tests itself without an application of its own, through `halogen::testing`:

- `assert_plugin_conforms::<U, P, R>()` boots the plugin in an admin panel of its own and checks its schema versions, its asset modules' components and the round-trip of its resources' and render hooks' schemas, once for each renderer the plugin claims.
- `assert_plugin_conforms_in::<P, R, _, _>(panel)` runs the same checks in a panel of another ID, with a tenant, or with the application's resources that a plugin generic over them needs.
- `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds the application of the crate's feature tests on an in-memory SQLite database, with `FixtureUser` as the user, which the tests implement the plugin's user trait for.

[Test server extensions and stores](../testing/extensions.md#test-a-plugin-crate) shows each of them. Run the tests on SQLite and PostgreSQL in CI, with the dependency versions you support. Validate serialized props against their `.schema.json`; browser behavior uses [frontend conformance](../../shared/frontend-conformance.md).

## Publish

Validate the package before uploading it:

```shell
cargo publish --dry-run
cargo publish
```

The README covers installation, the provider and panel registration, the settings, schema compatibility, the supported renderers and, for a plugin generic over the user, the trait an application implements. Keep the plugin ID stable and say which backend editions have packages. [Install and configure a plugin](install.md) is the consumer's side.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- Explanation: [Plugins](index.md)
