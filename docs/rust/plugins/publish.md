---
title: Package and publish a plugin
description: Package a plugin as a crate for any application's user and panel, with its assets, tables and tests, then publish and list it.
type: how-to
related:
  - plugins/build
  - plugins/reference
  - testing/extensions
  - extending/asset-modules
  - getting-started/compatibility
prerequisites:
  - plugins
filament: Plugins
roadmap: [P65]
---

A published plugin is a crate that any application adds to its panels with `cargo add` and one line on each panel. Its declarations, settings, tables, built assets, tests and CI travel together, and it names none of the application's models. Build and test the feature inside an application with [Build a plugin](build.md) first, then package it as this page does.

## Generate the crate

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

The command writes `packages/halogen-maintenance-banner`, a crate that publishes as it is:

| File | Holds |
|---|---|
| `Cargo.toml` | The name, description, `rust-version`, `license = "MIT OR Apache-2.0"`, the repository, `keywords = ["halogen", "halogen-plugin"]`, `categories`, the `include` list and the docs.rs metadata |
| `src/lib.rs` | The plugin, its config section and the `config` hook that discovers it, its `VERSION` and `MANIFEST_DIR`, and its embedded asset module |
| `dist/` | The asset module, which the crate embeds |
| `resources/js/halogen/` | With `--element`, the JSON Schema of the notice's props |
| `tests/plugin.rs` | The conformance check and a feature test on Halogen's plugin harness |
| `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE` | The install section and compatibility table, the changelog in Keep a Changelog's format, and both licences |
| `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `.github/dependabot.yml` | The checks of each pull request, the release on a version's tag, and weekly updates of the crate's, the workflows' and npm's dependencies |
| `package.json` | A private package with the scripts that build or test the frontend |

A plugin that keeps records adds `--migration`, which writes its table with the rest:

```shell
laravel make:halogen-plugin LinkChecker --crate --element --migration
```

| File | Holds |
|---|---|
| `database/migrations/<timestamp>_create_link_checker_table.rs` | The plugin's table, named as `make:migration` names a migration, with a collation that branches on the engine |
| `build.rs` | The line that makes Cargo compile the crate again when a migration is added or renamed |
| `src/lib.rs` | The `migrations!` declaration and the `services` hook that registers them |
| `Cargo.toml` | `/database` and `/build.rs` in `include`, and MySQL's driver beside SQLite's and PostgreSQL's in the tests' dev-dependencies |
| `.github/workflows/ci.yml` | The tests on SQLite, PostgreSQL, MySQL and MariaDB |

The command prints the `cargo add --path packages/halogen-maintenance-banner` command and the `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()` line that add it to the application you develop it in, so its settings, its tables and its embedded files run together. Publish the crate from a repository of its own, where its workflows run. Without `--repository`, the command reminds you to set the manifest's `repository`, which crates.io links to.

## Lay out the crate

A plugin with tables, a stylesheet and props schemas fills every directory of the generated crate. The Forge's [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/README.md) has every part:

```text
halogen-redirects/
├── Cargo.toml
├── build.rs                      the migrations directory, watched by Cargo
├── src/
│   ├── lib.rs                    the plugin, its config section and its hooks
│   ├── model.rs, resource.rs     its model, resource and policy
│   └── tests/                    its own tests and their fixture migrations
├── database/migrations/          the plugin's tables
├── css/redirects.css             the stylesheet's source
├── dist/                         the modules and the compiled stylesheet, embedded
├── resources/js/halogen/         its components' props schemas and generated types
├── tests/elements.test.ts        its custom elements against the element contract
├── package.json
├── README.md, CHANGELOG.md
└── LICENSE-MIT, LICENSE-APACHE
```

Each directory has its section below: the tables in [Ship the plugin's tables](#ship-the-plugins-tables), the stylesheet in [Style the plugin's elements](#style-the-plugins-elements), and the schemas in [Test the crate](#test-the-crate).

## Name the crate

An official plugin is `halogen-<name>`, owned on crates.io by a `github:halogenhq:<team>` team. A community plugin is `<vendor>-halogen-<name>`, which `--vendor acme` writes as `acme-halogen-maintenance-banner`. It takes `halogen-<name>` only when the name is specific, and no name suggests that a plugin is official.

The plugin's `ID` and the namespace of its embedded files are the crate's name without `halogen-`: `maintenance-banner` for `halogen-maintenance-banner`, and `acme-halogen-maintenance-banner` for the vendor's crate. Two crates of different names never share `/vendor/{namespace}/`.

## Version the crate and its bundle

The crate follows Semantic Versioning, and its `VERSION` is `Some(env!("CARGO_PKG_VERSION"))`, which `halogen:doctor` reports beside the plugin's ID, so a bug report starts from it. Record each release in `CHANGELOG.md`, and keep the plugin's ID across releases.

The schema version that the bundle was built for is a separate integer. Declare it as a literal in `SCHEMA` and in every module's `.schema(..)`. A mismatch stops the boot:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Recompiling a crate against another contract doesn't rewrite its prebuilt browser assets, so rebuild and verify them before declaring another schema. The dependency on `halogen` selects the compatible Halogen releases, and the README's compatibility table states them for readers:

```md {title="README.md"}
| halogen | halogen-maintenance-banner |
|---|---|
| 0.2 | 0.1 |
```

## Make it a plugin of any panel

A maintenance banner depends on the panel's interfaces rather than on an application's models, so it implements `Plugin<U, P>` for every user and every panel ID:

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
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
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

Keep the real `BUNDLE` as `laravel::embed!("dist")` in the crate; the sample's hidden setup supplies files only for compilation. An absent message registers neither the hook nor the module. `MANIFEST_DIR` tells the conformance check where the crate's props schemas are, in an application's tests as in the crate's own.

## Make it generic over the application's user

A plugin with resources and pages of its own declares them over its own models, and over the application's user through a trait of its own, since it can't name the application's `User`. The declarations are generic in ordinary Rust: the `impl` takes one type parameter bound by the plugin's trait, which its type takes, and the macros carry the parameter and its bounds into everything they generate:

```rust,standalone_crate {title="packages/halogen-announcements/src/lib.rs"}
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Panel, PanelId, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

laravel::db::migrations!(fn migrations = "database/migrations");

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

    fn services(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.resource::<AnnouncementResource<U>>()
    }
}
# fn main() {}
```

`#[halogen::resource]` declares `pub struct AnnouncementResource<U: AnnouncementsUser>` and implements `Resource<U>` for it under the `impl`'s bounds. The application writes no macro: it implements the trait for its user, `impl halogen_announcements::AnnouncementsUser for User`, and adds `.plugin::<Announcements>()` to its panel. `#[halogen::page]` and `#[halogen::relation_manager]` take a generic `impl` the same way, as `impl<U: AnnouncementsUser> AnnouncementSettingsPage<U>`.

The policy's methods are generic functions, which laravel-rust's `Ability` takes for any user. `#[policy]` refuses a generic `impl`, so the policy is a plain one. A mistake in the generic `impl`, such as a form field over another model's column, is a compile error in the plugin's own code, where its author reads it. Such a resource takes no `user` argument, and its `export` and `import` are a compile error, since a queue restores a queued job by its type; its actions run in the request.

A plugin that follows the application's records reads them through a trait that the application implements for its resource, as it does for its user, and keeps a record's key in a plain column of its own table. The Redirects plugin keeps a post's key in `post_id` and reads the application's posts through its `PostLinks` trait.

## Ship the plugin's tables

The plugin adds its migrations in its `services` hook, as laravel-rust's [packages guide](https://laravel.com/rust/docs/0.x/packages#migrations) has a package do, and `--migration` writes both. Each migration is a file of `database/migrations/`, named as the application's are, so the application's `migrate` runs them among its own in file-name order:

```rust,standalone_crate {title="packages/halogen-announcements/database/migrations/2026_12_01_090000_create_announcements_table.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("announcements", |table| {
            table.id();
            table.string("title");
            table.timestamps();
        })
        .await
}
# fn main() {}
```

`laravel::db::migrations!` reads the directory as the crate compiles, so a `build.rs` at the crate's root makes Cargo compile it again when a migration is added or renamed:

```rust,standalone_crate {title="packages/halogen-announcements/build.rs"}
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
```

The manifest's `include` list carries `/database` and `/build.rs`. The crate names no database driver: its models and migrations compile against the application's, as Halogen's own do, so the plugin's tables run on whichever of PostgreSQL, MySQL, MariaDB and SQLite the application uses. The schema builder writes each engine's SQL. Where an engine behaves differently, branch on `tx.driver()`, as laravel-rust's guide to [supporting several databases](https://laravel.com/rust/docs/0.x/migrations#supporting-several-databases) shows: the generated migration and the Redirects plugin give a name or a path the `utf8mb4_bin` collation on MySQL and MariaDB, whose default collations ignore case and accents, so `/Rust` and `/rust` stay two links on every engine. The generated CI tests such a crate on all four engines, as [Check each change in CI](#check-each-change-in-ci) sets out.

A plugin's migration knows only the plugin's tables, so a key of the application's record stays a plain column there, such as Redirects' nullable `post_id`. The application that wants the database to keep that key honest adds the foreign key in a migration of its own, named after the plugin's so that it runs later. The Forge adds Redirects' this way:

```rust,standalone_crate {title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"}
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("redirects", |table| {
            table
                .foreign(["post_id"])
                .references("posts", ["id"])
                .cascade_on_delete();
        })
        .await
}
# fn main() {}
```

The plugin's README gives that migration to the applications that install it, and the plugin's own tests run it against their fixture table. SQLite rebuilds a table to add a foreign key, which the schema builder does for you.

## Discover the plugin's settings

A plugin crate's config sections live in its own crate, where the application's discovery doesn't look, so the plugin discovers them in its `config` hook with `config.discover(env!("CARGO_CRATE_NAME"), env)`, as the banner above does. The panel calls `config` before the application's config files run, so the application can still change a section's values in its own `with_config`. A missing required setting fails startup with the section's name, and `register` and `boot` receive the resolved values.

Beyond its migrations, the `services` hook registers what else the plugin brings to the application: `app.discover(env!("CARGO_CRATE_NAME"))` registers the crate's listeners, commands and services. The panel calls `config` and `services` once for the plugin's ID, however many of the application's panels add it, so the application registers no provider of the plugin's. [Plugin registration and lifecycle](reference.md#installation) gives the hooks' order and signatures.

## Package the browser assets

With `--element`, the crate's components are custom elements: plain ES modules in `dist` that import no framework, so the plugin runs under every renderer and needs no build. Implement the banner using Shared's [custom-element guide](../../shared/custom-elements.md). Register `MaintenanceBannerNotice`, matching the typed hook declaration and the module's manifest, and include the declared CSS file and every relative import in `dist`.

Without `--element`, the module holds components of the panel's renderer. The crate takes the renderer's own build from its `extensions.vite.config` template as `vite.config.ts`, which bundles `resources/js/maintenance-banner.ts` into `dist/maintenance-banner.js` and leaves the import map's specifiers to the panel; `npm run build` rebuilds it. The command prints the `cargo add` that gives the crate the panel's renderer, and the `npm install` of the build's packages. Built renderer components include every emitted chunk and keep the shared import map's externals.

`package.json` is private: the crate carries its bundle, so an application installs the plugin with no Node. Publish an npm package only when an application's own frontend imports from the plugin, with compatible core and renderer peer dependencies, in step with the crate's releases. One browser contract can serve several backend packages; keep their plugin ID, configuration names, component names and schema version aligned when you publish another edition's package.

## Style the plugin's elements

A plugin can't take part in the application's Tailwind build, so it compiles a stylesheet of its own from `@halogenhq/core/plugin.css`, which gives its markup the panel's utilities, such as `bg-inset`, `text-muted-foreground` and `p-section`, with no preflight and no token values:

```css {title="css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Compile it with the Tailwind CLI into the file that the module's `stylesheets` lists, and ship the compiled file in the crate:

```shell
npx @tailwindcss/cli -i css/maintenance-banner.css -o dist/maintenance-banner.css --minify
```

The output holds only the utilities that the plugin's files name. They read the page's tokens, so the elements follow the panel's light and dark modes, density, colors and theme, and they sit in a cascade layer below the panel's and the theme's, which win over them. [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) covers the entry and the command.

## Ship the bundle in the crate

Commit the embedded output and include it in the Cargo archive. The generated `include` list covers the source, `dist`, `resources`, the README, the changelog and the licences, and with `--migration`, `database` and `build.rs`. Inspect the archive before publishing:

```shell
cargo package --list
```

## Build the crate on its own

Halogen enables laravel-rust's `database` feature and leaves the database driver to the application, as laravel-rust's packages guide has a package do, and that feature compiles only beside a driver. Inside an application, the application's driver completes it. A plugin crate built alone has no application, so each check of it names a driver, as Halogen's own CI does:

```shell
cargo clippy --all-targets --features laravel-rust/database-sqlite -- -D warnings
```

The generated manifest gives docs.rs SQLite's driver, and the tests SQLite's and PostgreSQL's in its dev-dependencies. With `--migration`, the tests also take `database-mysql`, which serves MySQL and MariaDB:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", default-features = false }
laravel-rust = { version = "0.3", default-features = false }

[dev-dependencies]
halogen = { version = "0.2", default-features = false, features = ["contract-checks"] }
laravel-rust = { version = "0.3", default-features = false, features = ["database-sqlite", "database-postgres", "database-mysql"] }

[package.metadata.docs.rs]
features = ["laravel-rust/database-sqlite"]
```

`default-features = false` leaves Halogen's optional features, such as Excel workbooks and passkeys, to the application.

## Test the crate

The crate tests itself without an application of its own, through `halogen::testing`:

- `assert_plugin_conforms::<U, P, R>()` boots the plugin in an admin panel of its own and checks its schema versions, its asset modules' components and the round-trip of its resources' and render hooks' schemas, once for each renderer the plugin claims.
- With the `contract-checks` feature, which the generated dev-dependency enables, the same check validates the props that the panel sets once on each of the plugin's components against `resources/js/halogen/<name>.schema.json` in the crate that `MANIFEST_DIR` names. A prop renamed in Rust while its schema keeps the old name fails, naming the component, its owner, the JSON pointer and the rule.
- `assert_plugin_conforms_in::<P, R, _, _>(panel)` runs the same checks in a panel of another ID, with a tenant, or with the application's resources that a plugin generic over them needs.
- `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` builds the application of the crate's feature tests on an in-memory SQLite database, with `FixtureUser` as the user. The panel runs the plugin's `config` and `services` as an application's does, so each test migrates the plugin's own tables. The generated `tests/plugin.rs` passes `DATABASE_URL` on with `with_env` when it's set, so the same tests run on another engine.

Props that a hook computes with `props_with` exist only in a request, so a feature test reads them from the page's `renderHookProps`. A plugin generic over the user implements its user trait for `FixtureUser` in the crate's own unit tests, under `src/`: Rust's orphan rule refuses that implementation in `tests/`, where both the trait and the type belong to other crates. [Test server extensions and stores](../testing/extensions.md#test-a-plugin-crate) shows each helper.

`tests/elements.test.ts` runs the custom elements against the element contract with `@halogenhq/conformance/plugin`'s `runPluginElements`, as [Frontend conformance](../../shared/frontend-conformance.md) describes, and `npm test` runs it.

## Check each change in CI

The generated `ci.yml` runs on each pull request, on `main` and each week:

| Job | Checks |
|---|---|
| `lint` | `cargo fmt` and clippy, with SQLite's driver |
| `test` | The tests, the conformance check among them, on SQLite and PostgreSQL, and with `--migration` on MySQL and MariaDB too |
| `package` | The bundle: rebuilt from its sources with `git diff --exit-code -- dist` for a renderer's module, or the element cases for custom elements; then `cargo package --list` holds it, and `cargo package` builds the packaged crate |
| `semver` | A pull request's public API against its base branch's, with `cargo-semver-checks` |
| `audit` | RustSec's advisories, with `cargo audit` |
| `zizmor` | The workflows themselves, for injections and excess permissions |

With `--migration`, each leg of the `test` job names its engine, its image and its `DATABASE_URL`: PostgreSQL 18, MySQL 9.7 and MariaDB 12.3 run as service containers, of which each leg starts only its own, since a service whose image is empty doesn't start, and SQLite runs in memory. Halogen's own CI generates a plugin crate with `--migration` on every change and runs its lints, its tests and `cargo package --list`, and the Redirects plugin runs on the same four engines in its `redirects-plugin-tests` job.

A plugin that compiles a stylesheet adds its rebuild to the `package` job, with `git diff --exit-code -- dist`, so a committed stylesheet that differs from what its sources compile to fails. Each action is pinned to a commit, and Dependabot proposes their updates after a week's cooldown.

## Publish

A version's tag, such as `v0.1.0`, runs `release.yml`, which publishes to crates.io through trusted publishing: the workflow exchanges its OIDC token for a short-lived crates.io token with `rust-lang/crates-io-auth-action`, in a `release` environment. crates.io creates a crate only from an API token, so publish the first release by hand, then name the repository, `release.yml` and the `release` environment as the crate's trusted publisher in its settings on crates.io:

```shell
cargo publish --dry-run --features laravel-rust/database-sqlite
cargo publish --features laravel-rust/database-sqlite
```

An npm package of the plugin publishes with `npm publish --provenance` from the same workflow, which needs its `id-token: write` permission.

The README covers installation, the panel registration with the plugin's setters, the settings and their environment variables, the compatibility table, the supported renderers, the migration an application adds for a foreign key to its own table and, for a plugin generic over the user, the trait an application implements. It also says which backend editions have packages. [Install and configure a plugin](install.md) is the application's side.

## List it in the plugin directory

Halogen's plugin directory is where listings go: a listing names the crate, and the directory reads its licence, its Halogen requirement and its releases from crates.io rather than from the listing. Its review, which gives a listing its Verified badge, holds the plugin to the practices of this page and of [Build a plugin](build.md): routes behind `authenticated_routes` and the plugin's own policy, labels from a catalog, styles on the panel's tokens, a conformance test and feature tests of its routes, and a README with a changelog and a compatibility table.

Plugin code runs with the application's authority, so the review reads its queries, routes and dependencies as an application's maintainer would before installing it.

## Port a Filament plugin

Each of a Filament plugin's parts has a Halogen counterpart:

| Filament | Halogen |
|---|---|
| The plugin object, which implements `Filament\Contracts\Plugin` with `getId()`, `register(Panel)` and `boot(Panel)` | `Plugin<U, P>`, with `ID`, `register` and `boot`, and a config section for what the deployment decides |
| `make()` and the object's fluent setters, per panel | The plugin's value, built with its own setters and added with `plugin_with` |
| `BlogPlugin::get()` | `halogen::plugin::<P>().await?`, the value of the request's panel |
| The package's service provider, with `configurePackage` and `hasMigration` | The plugin's `config` and `services` hooks, which the panel calls, with the migrations that `--migration` writes |
| `FilamentAsset::register([Js::make(..)])` and `AlpineComponent::make(..)` | An asset module that the crate embeds: custom elements for every renderer, or the renderer's own components |
| `Css::make(..)` and Tailwind in a plugin | A stylesheet compiled from `@halogenhq/core/plugin.css` with the Tailwind CLI, in the module's `stylesheets` |
| `$panel->renderHook(PanelsRenderHook::SIDEBAR_NAV_END, ..)` | `.render_hook::<C>(RenderHook::SidebarNavEnd, props)`, with the same hook names |
| `->viteTheme(..)` | A theme crate, which ships its compiled stylesheet as a plugin crate ships its bundle |
| The plugin skeleton's `configure.php` | `make:halogen-plugin --crate` |
| Filament's plugin directory | Halogen's plugin directory |

A Blade view becomes a custom element or a renderer's component, whose props a Rust struct and a JSON Schema describe; the panel's boot check finds a component that no module lists before the first request.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
