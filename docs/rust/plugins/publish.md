---
title: Package and publish a plugin
description: Package a plugin as a crate for any application's user and panel, embed its assets, test it in CI and publish it.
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

A published plugin is a crate that any application adds to its panels. Its declarations, its settings, its built assets, its tests and its CI travel together, and it knows nothing of the application's models. The application installs it with `cargo add` and one line on each panel, with no service provider to register. Build and test the feature inside an application with [Build a plugin](build.md) first, then package it as this page does.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

The command writes `packages/halogen-maintenance-banner`, a crate that publishes as it is:

| File | Holds |
|---|---|
| `Cargo.toml` | The name, description, `rust-version`, `license = "MIT OR Apache-2.0"`, the repository, `keywords = ["halogen", "halogen-plugin"]`, `categories`, the `include` list with `dist`, and the docs.rs metadata |
| `src/lib.rs` | The plugin, its config section and the `config` hook that discovers it, its `VERSION`, and its embedded asset module |
| `dist/` | The asset module, which the crate embeds |
| `tests/plugin.rs` | The conformance check and a feature test on Halogen's plugin harness |
| `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE` | The install section and compatibility table, the changelog in Keep a Changelog's format, and both licences |
| `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/dependabot.yml` | The checks of each pull request, the release on a version's tag, and weekly updates of the crate's, the workflows' and npm's dependencies |
| `package.json` | A private package with the scripts that build or test the frontend |

It prints the `cargo add --path packages/halogen-maintenance-banner` command and the `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()` line that add it to the application you develop it in, so its settings and its embedded files run together. Publish the crate from a repository of its own, where its workflows run. Without `--repository`, the command reminds you to set the manifest's `repository`, which crates.io links to.

## Name the crate

An official plugin is `halogen-<name>`, owned on crates.io by a `github:halogenhq:<team>` team. A community plugin is `<vendor>-halogen-<name>`, which `--vendor acme` writes as `acme-halogen-maintenance-banner`; it takes `halogen-<name>` only when the name is specific, and no name suggests that a plugin is official.

The plugin's `ID` and the namespace of its embedded files are the crate's name without `halogen-`: `maintenance-banner` for `halogen-maintenance-banner`, and `acme-halogen-maintenance-banner` for the vendor's crate. Two crates of different names never share `/vendor/{namespace}/`.

## Make it a plugin of any panel

A maintenance banner depends on the panel's interfaces rather than on Shop's models, so it implements `Plugin<U, P>` for every user and every panel ID:

```rust,standalone_crate {title="packages/halogen-maintenance-banner/src/lib.rs"}
# const BUNDLE: laravel::embed::Embedded =
#     laravel::embed!("src/admin/plugins/stock_alerts/dist");
use halogen::{
    AssetModule, CustomElements, HookComponent, Panel, PanelId, Plugin, RenderHook,
};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env, Section};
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
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = MaintenanceBannerConfig;

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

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

Keep the real `BUNDLE` as `laravel::embed!("dist")` in the crate; the sample's hidden setup supplies files only for compilation. An absent message registers neither the hook nor the module. `VERSION` gives `halogen:doctor` the crate's version, which a bug report on the plugin starts from.

## Make it generic over the application's user

A plugin with resources and pages of its own declares them over its own models, and over the application's user through a trait of its own, since it can't name the application's `User`. The declarations are generic in ordinary Rust: the `impl` takes one type parameter bound by the plugin's trait, which its type takes, and the macros carry the parameter and its bounds into everything they generate:

```rust,standalone_crate {title="packages/halogen-announcements/src/lib.rs"}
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

`#[halogen::resource]` declares `pub struct AnnouncementResource<U: AnnouncementsUser>` and implements `Resource<U>` for it under the `impl`'s bounds. The application writes no macro: it implements the trait for its user, `impl halogen_announcements::AnnouncementsUser for User`, and adds `.plugin::<Announcements>()` to its panel. `#[halogen::page]` and `#[halogen::relation_manager]` take a generic `impl` the same way, as `impl<U: AnnouncementsUser> AnnouncementSettingsPage<U>`.

The policy's methods are generic functions, which laravel-rust's `Ability` takes for any user; `#[policy]` refuses a generic `impl`, so the policy is a plain one. A mistake in the generic `impl`, such as a form field over another model's column, is a compile error in the plugin's own code, where its author reads it. Such a resource takes no `user` argument, and its `export` and `import` are a compile error, since a queue restores a queued job by its type; its actions run in the request.

The plugin's models can't relate to the application's: a resource generic over the user refuses a column of another model, and a plugin that follows the application's records reads them through a trait that the application implements for its resource, as it does for its user.

## Package the browser assets

With `--element`, the crate's components are custom elements: plain ES modules in `dist` that import no framework, so the plugin runs under every renderer and needs no build. Implement the banner using Shared's [custom-element guide](../../shared/custom-elements.md). Register `MaintenanceBannerNotice`, matching the typed hook declaration and the module's manifest, and include the declared CSS file and every relative import in `dist`. `tests/elements.test.ts` runs the elements against the element contract with `@halogenhq/conformance/plugin`'s `runPluginElements`, as [Frontend conformance](../../shared/frontend-conformance.md) describes, and `npm test` runs it.

Without `--element`, the module holds components of the panel's renderer. The crate takes the renderer's own build from its `extensions.vite.config` template as `vite.config.ts`, which bundles `resources/js/maintenance-banner.ts` into `dist/maintenance-banner.js` and leaves the import map's specifiers to the panel; `npm run build` rebuilds it. The command prints the `cargo add` that gives the crate the panel's renderer, and the `npm install` of the build's packages.

`package.json` is private: the crate carries its bundle, so an application installs the plugin with no Node. Publish an npm package only when an application's own frontend imports from the plugin, with compatible core and renderer peer dependencies, in step with the crate's releases.

One browser contract can serve several backend packages. Keep their plugin ID, configuration names, component names and schema version aligned when you publish another edition's package.

## Discover the plugin's settings

A plugin crate's config sections live in its own crate, where the application's discovery doesn't look, so the plugin discovers them in its `config` hook with `config.discover(env!("CARGO_CRATE_NAME"), env)`, as the banner above does. The panel calls `config` before the application's config files run, so the application can still change a section's values in its own `with_config`. A missing required setting fails startup with the section's name, and `register` and `boot` receive the resolved values.

What the plugin brings to the application beyond its panels goes in its `services` hook. The announcements plugin above has a model, so its crate implements `services` too: it adds the crate's migrations with `app.migrations().add(migrations())`, and `app.discover(env!("CARGO_CRATE_NAME"))` registers its listeners, commands and services, as laravel-rust's [packages guide](https://laravel.com/rust/docs/0.x/packages#migrations) documents for a package. The application's `migrate` runs them among its own.

The panel calls both hooks once for the plugin's ID, however many of the application's panels add it, so the application registers no provider of the plugin's. [Plugin registration and lifecycle](reference.md#installation) gives the hooks' order and signatures.

## Ship the bundle in the crate

Commit the embedded output and include it in the Cargo archive. The generated `include` list covers the source, `dist`, the README, the changelog and the licences; add `database` when the plugin ships migrations, and `resources` when its components' `.schema.json` files travel with it. Inspect the archive before publishing:

```shell
cargo package --list
```

Built renderer components must include every emitted chunk and keep the shared import map's externals.

## Build the crate on its own

Halogen enables laravel-rust's `database` feature and leaves the database driver to the application, as laravel-rust's packages guide has a package do, and that feature compiles only beside a driver. Inside an application, the application's driver completes it. A plugin crate built alone has no application, so each check of it names a driver, as Halogen's own CI does:

```shell
cargo clippy --all-targets --features laravel-rust/database-sqlite -- -D warnings
```

The generated manifest gives the tests SQLite's and PostgreSQL's drivers in its dev-dependencies, and docs.rs SQLite's:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", default-features = false }
laravel-rust = { version = "0.3", default-features = false }

[dev-dependencies]
halogen = { version = "0.2", default-features = false, features = ["contract-checks"] }
laravel-rust = { version = "0.3", default-features = false, features = ["database-sqlite", "database-postgres"] }

[package.metadata.docs.rs]
features = ["laravel-rust/database-sqlite"]
```

`default-features = false` leaves Halogen's optional features, such as Excel workbooks and passkeys, to the application.

## Pin the schema version

Declare the bundle's schema number as a literal in `SCHEMA` and in every module. A mismatch stops boot:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

The dependency on `halogen` selects the compatible Halogen releases, and the README's compatibility table states them for readers:

```md {title="README.md"}
| halogen | halogen-maintenance-banner |
|---|---|
| 0.2 | 0.1 |
```

The schema version is an integer apart from the crate's version. Recompiling a crate against another contract doesn't rewrite its prebuilt browser assets, so rebuild and verify them before declaring another schema.

## Test the crate

The crate tests itself without an application of its own, through `halogen::testing`:

- `assert_plugin_conforms::<U, P, R>()` boots the plugin in an admin panel of its own and checks its schema versions, its asset modules' components and the round-trip of its resources' and render hooks' schemas, once for each renderer the plugin claims.
- `assert_plugin_conforms_in::<P, R, _, _>(panel)` runs the same checks in a panel of another ID, with a tenant, or with the application's resources that a plugin generic over them needs.
- `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds the application of the crate's feature tests on an in-memory SQLite database, with `FixtureUser` as the user. The panel runs the plugin's `config` and `services` as an application's does, so each test migrates the plugin's own tables.

The generated `tests/plugin.rs` runs both on the plugin as the command wrote it, and on the database that `DATABASE_URL` names when it's set. A plugin generic over the user implements its user trait for `FixtureUser` in the crate's own unit tests, under `src/`: Rust's orphan rule refuses that implementation in `tests/`, where both the trait and the type belong to other crates. [Test server extensions and stores](../testing/extensions.md#test-a-plugin-crate) shows each helper. Validate serialized props against their `.schema.json`; browser behaviour uses [frontend conformance](../../shared/frontend-conformance.md).

## Check each change in CI

The generated `ci.yml` runs on each pull request, on `main` and each week:

| Job | Checks |
|---|---|
| `lint` | `cargo fmt` and clippy, with SQLite's driver |
| `test` | The tests on SQLite and on PostgreSQL, the conformance check among them |
| `package` | The bundle: rebuilt from its sources with `git diff --exit-code -- dist` for a renderer's module, or the element cases for custom elements; then `cargo package --list` holds it, and `cargo package` builds the packaged crate |
| `semver` | A pull request's public API against its base branch's, with `cargo-semver-checks` |
| `audit` | RustSec's advisories, with `cargo audit` |
| `zizmor` | The workflows themselves, for injections and excess permissions |

Each action is pinned to a commit, and Dependabot proposes their updates after a week's cooldown.

## Publish

A version's tag, such as `v0.1.0`, runs `release.yml`, which publishes to crates.io through trusted publishing: the workflow exchanges its OIDC token for a short-lived crates.io token with `rust-lang/crates-io-auth-action`, in a `release` environment. crates.io creates a crate only from an API token, so publish the first release by hand, then name the repository, `release.yml` and the `release` environment as the crate's trusted publisher in its settings on crates.io:

```shell
cargo publish --dry-run --features laravel-rust/database-sqlite
cargo publish --features laravel-rust/database-sqlite
```

An npm package of the plugin publishes with `npm publish --provenance` from the same workflow, which needs its `id-token: write` permission.

The README covers installation, the panel registration with the plugin's setters, the settings and their environment variables, the compatibility table, the supported renderers and, for a plugin generic over the user, the trait an application implements. Record each release in `CHANGELOG.md`, keep the plugin ID stable and say which backend editions have packages. [Install and configure a plugin](install.md) is the consumer's side.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Customize the generators](../extending/generators.md)
- Reference: [Asset modules](../extending/asset-modules.md)
