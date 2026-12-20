---
title: Package and publish a plugin
description: Package a plugin as a crate for any application's user, models and panel, with its assets, tables and tests, then publish and list it.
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

Package a [working plugin](build.md) as a crate that another application installs with one dependency and one registration per panel. The crate carries its browser files, settings and migrations. What it needs from the application's user, models or resources, it asks for with traits.

## Generate the crate

Generate a maintenance banner with a custom element, and give the repository URL that the manifest names:

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

The command writes a repository in `packages/halogen-maintenance-banner`, with the crate in `rust/`:

| Path | Purpose |
|---|---|
| `rust/Cargo.toml` | The package's metadata, the archive's contents, the dependencies and docs.rs's features |
| `rust/src/lib.rs` | The plugin, its config section, its service provider and its embedded bundle |
| `rust/tests/plugin.rs` | The conformance test, and a feature test on Halogen's plugin harness |
| `rust/dist/`, `rust/resources/js/` | Copies of what `ui/` builds: the files that the crate embeds and the props schemas |
| `rust/deny.toml` | cargo-deny's rules: advisories, licenses, sources, and no database driver |
| `rust/README.md`, `rust/LICENSE` | Installation, settings and compatibility, and the license, for crates.io |
| `rust/rustfmt.toml` | A copy of your application's formatting settings, when it has one |
| `ui/` | The frontend: the sources in `src/`, the props schemas in `resources/`, the element cases in `tests/`, and a private `package.json` with the build and test scripts |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of languages and their packages, the release history and the MIT license |
| `stylelint.config.mjs` | The rule that refuses a literal color |
| `.github/` | The checks of each part, the directory's compatibility check, the release workflow and Dependabot's updates |

For a plugin that stores records, add `--migration`. This command generates a separate Link Checker plugin:

```shell
laravel make:halogen-plugin LinkChecker --crate --element --migration
```

| Path | Addition |
|---|---|
| `rust/database/migrations/<timestamp>_create_link_checker_table.rs` | The table, with a binary collation for its name on MySQL and MariaDB |
| `rust/build.rs` | Has Cargo watch the migrations directory |
| `rust/src/lib.rs` | The migrations, which the service provider registers |
| `rust/Cargo.toml` | The migrations and the build script in the archive, and MySQL's driver for the tests |
| `.github/workflows/rust.yml` | Tests on SQLite, PostgreSQL, MySQL and MariaDB |

The command prints what it leaves to you:

- Run its `cargo generate-lockfile` and commit `rust/Cargo.lock`, since the workflows build on the lock file.
- On a Halogen release, run its `cargo add --dev` for the renderer that the tests use. [Between two releases](#build-on-halogen-between-two-releases), the manifest names that renderer itself.
- With `--element`, install the element cases' packages in `ui/` and run `npm test`.
- Run its `cargo add --path` and register `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()` to try the plugin in your application.
- Set `repository` in the manifest if you left out `--repository`.

The generated workflows run once the directory is a repository of its own. The [plugin template](https://github.com/halogenhq/plugin-template) holds what the command writes in Rust and Go for a plugin named Example, with its workflows at work. Start your own plugin with the command, which writes your names in place of Example's.

A theme and an icon set are packages of the same kind. `make:halogen-theme --crate` writes a [theme crate](../extending/themes.md#write-a-theme-crate), and `make:halogen-icon-set` an [icon set](../panels/icons.md#publish-a-set), each with the same workflows. You publish and list them as this page shows.

## Lay out the crate

`make:halogen-plugin` writes the same layout in a Laravel Go application, with the module in `go/`. A plugin for several languages is one repository with one frontend:

```text
halogen-redirects/
├── rust/
│   ├── Cargo.toml, Cargo.lock
│   ├── build.rs                  the migrations directory, watched by Cargo
│   ├── deny.toml                 the dependencies' rules
│   ├── src/                      the plugin, its model, resource and service provider
│   ├── tests/                    its own tests, with users of their own
│   ├── database/migrations/      the plugin's tables
│   ├── dist/                     a copy of the built modules, embedded
│   ├── resources/js/halogen/     a copy of the props schemas
│   └── README.md, LICENSE
├── go/                           the Go module, where the plugin has one
├── ui/
│   ├── src/                      the modules' sources
│   ├── css/redirects.css         the stylesheet's source
│   ├── resources/js/halogen/     the components' props schemas
│   ├── tests/elements.test.ts    the custom elements against the element contract
│   └── package.json
├── README.md, CHANGELOG.md
└── LICENSE
```

To add the Go module, generate the plugin under the same name in a Laravel Go application and lay its files over yours. Add `go/` and `.github/workflows/go.yml` as they are. The README, `ui/package.json`, `dependabot.yml`, `compatibility.yml` and `release.yml` each name every language, so copy Go's lines into yours. Both generators write every other file the same.

Keep [migrations](#ship-the-plugins-tables) in `rust/database/` and [stylesheet sources](#style-the-plugins-elements) in `ui/`. The crate carries the props schemas, where the [conformance test](#test-the-crate) reads them after installation. The [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/README.md) is a plugin crate with models of its own, inside The Forge's workspace.

## Name the crate

Name a community crate `<vendor>-halogen-<name>`. With `--vendor acme`, the generator names it `acme-halogen-maintenance-banner`. Keep the shorter `halogen-<name>` for a specific name that implies no official ownership. An official crate has the `halogenhq` organization's team among its owners on crates.io.

The plugin's `ID` and its embedded namespace are the crate's name without a leading `halogen-`: `maintenance-banner` and `acme-halogen-maintenance-banner` for the two names above. Each gets its own path under `/vendor/`.

## Version the crate and its bundle

Follow Semantic Versioning and record each release in `CHANGELOG.md`. The plugin's package in every language has the same version. Keep `ID` stable. The generated `VERSION` is `Some(env!("CARGO_PKG_VERSION"))`, so `halogen:doctor` reports the installed release.

The browser files implement one schema version. Write that integer in `SCHEMA` and in each module's `schema` call, and the boot refuses a module that names another. A mismatch with the application's Halogen stops the start:

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Rebuilding the crate leaves the prebuilt JavaScript as it is. Rebuild and verify the browser files before you change their schema version.

Each Halogen minor runs on its own Laravel minor, so a release of the plugin supports one Halogen minor. Require it in the manifest, and show in the crate's README which of your releases go with which Halogen minor:

```md {title="rust/README.md"}
| halogen | halogen-maintenance-banner |
|---|---|
| 0.5 | 0.1 |
```

## Make it a plugin of any panel

The banner works in any panel whose user is a `PanelUser`, which every `Authenticatable` and `Serialize` type is, under any panel ID. Implement `Plugin<U, P>` for each such `U` and every `P: PanelId`, and embed `dist` as `BUNDLE`, a `laravel::embed::Embedded` from `laravel::embed!("dist")`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/6]{meta='title="rust/src/lib.rs"'}

`MaintenanceBannerConfig` reads `MAINTENANCE_BANNER` as an optional string. With a message, `register` renders `Banner` at `ContentBefore` and loads the module with its stylesheet. Without one, it registers neither.

`Banner::COMPONENT`, `MaintenanceBannerNotice`, names the component in the render hook, in the module's `components` and in the JavaScript registration. The boot checks that a module lists each component that the plugin renders. `MANIFEST_DIR` points the conformance test at the crate's own props schemas, in an application's tests as in the crate's.

Settings that weaken a panel belong to its host. A plugin that calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only` fails the boot. If yours needs [one of them](reference.md#settings-that-only-the-host-sets), say in the README which call the host adds and what it gives up.

## Make it generic over the application's types [#make-it-generic-over-the-applications-user]

A plugin that owns a resource may need an ability that only the application's user can answer, or records that only the application's model holds. Put what it needs on a trait, and take the type as a parameter.

The Announcements crate defines `AnnouncementsUser`, its own `Announcement` model and a policy of generic methods:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/7]{meta='title="rust/src/lib.rs"'}

`AnnouncementPolicy::view_any` lets the whole team list announcements, and `can_publish_announcements` decides creation, updates and deletion. The resource requires a title and searches it. `AnnouncementsServiceProvider` registers the migrations, and `Announcements` adds that provider and `AnnouncementResource<U>`.

The application implements `halogen_announcements::AnnouncementsUser` for its `User` and registers `.plugin::<Announcements>()`. The resource macro carries the bound on `U` into the generated resource and its `Resource<U>` implementation. The same generic form works for a resource over [a record store](../resources/record-stores.md), whose store implements `TableSource<U>` and `RecordStore<U>` for each such `U`, and for `#[halogen::page]` and `#[halogen::relation_manager]`.

A resource can also take the application's model, as Spatie's tags take the application's tag model. The tag manager's trait names the columns that the resource reads as constants, the model's `query` and `delete`, and the writes that the plugin makes. Its resource takes the model as a parameter after the user:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/model-of-the-application]{meta='title="rust/src/lib.rs"'}

`T::NAME` is a column of whichever model the application names, so the form, the table and `record_title_attribute` read it as they read a model's own column. Every read starts from `T::query()`, and a delete calls `T::delete`, which the application points at its model's own `delete`, so the model's hooks and events run. A type parameter has no setter for each column, since laravel-rust keeps those on each model's own builders. The resource writes in `create_record` and `save_record`, which call the trait, and a reorder writes the order column by its name, as an update of the list's rows that runs no model hooks.

The application implements the trait over its model's own API, and registers `.plugin::<TagManager<Tag>>()`:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/application-tag-model]{meta='title="src/admin/tags.rs"'}

A generic declaration has these limits:

- Keep the policy's methods on a plain implementation, since `#[policy]` rejects generic implementations and generic abilities.
- Leave out the `user` argument, since the declaration takes its user from its parameter.
- Leave out `export` and `import`, which the macro rejects, since a queue restores a job by its type. A queued action runs on the jobs of the application's notification store, as the application's own do.
- Over the application's model, write `create_record` and `save_record`, and leave out `version`, `soft_deletes` and `parent`, which the macro rejects. A version's increment and the trash's column are written through the model's own setters, and a nested resource reaches its records through a relation of the model.

For the application's own records, define a trait that the application implements for its resource, and take that resource as a type parameter of the plugin. Redirects reads posts through `PostLinks` and stores their keys in `post_id`.

The crate's tests have no application to implement these traits, so they declare users of their own, as [Test the crate](#test-the-crate) shows. [The plugin directory's check](#check-a-plugin-that-needs-the-applications-types) signs in a user that the crate exports.

## Ship the plugin's tables

With `--migration`, the crate's service provider registers its migrations, as [Laravel Rust's packages guide](https://laravel.com/rust/docs/0.x/packages#migrations) describes. The application's `migrate` runs them with its own, in filename order.

The `Announcement` table holds an ID, a title and timestamps. The migration takes the transaction and returns `laravel::Result<()>`:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/8]{meta='title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

`laravel::db::migrations!` reads the crate's `database/migrations` as the crate compiles. Put this build script beside `Cargo.toml`, so Cargo compiles the crate again when a migration is added, changed or renamed:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/9]{meta='title="rust/build.rs"'}

Include `/database` and `/build.rs` in the archive. Leave the driver to the application. Write portable definitions with the schema builder, and branch on `tx.driver()` where engines differ: Redirects stores its paths in `utf8mb4_bin` on MySQL and MariaDB, so `/Rust` and `/rust` stay two paths.

The plugin can store a key of the application's without knowing its table. An application that wants a foreign key adds a migration of its own. This one links `redirects.post_id` to `posts.id` and deletes a post's redirects with the post:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

Document the optional constraint in the README, and test it against a fixture table in the crate. On SQLite, the schema builder rebuilds the table for it.

## Discover the plugin's settings

An application discovers the config sections of its own crate alone. A plugin crate calls `config.discover(env!("CARGO_CRATE_NAME"), env)` in its service provider's `config`, which runs before the application's `with_config`, so the application can override a field. The plugin's `register` and `boot` receive the resolved section. A plugin whose section no provider discovered fails the boot, unless its `Config` has no fields, as `()` has none.

The provider's `register` adds the migrations, and `app.discover(env!("CARGO_CRATE_NAME"))` adds the crate's listeners, commands, scheduled tasks and services. Laravel registers the provider once, whichever panels add the plugin. [Installation](reference.md#installation) says what the panel does with it.

## Package the browser assets

`ui/` is the frontend's one source. `npm run build` copies the built files into `rust/dist/` and the props schemas into `rust/resources/js/`. The `ui` workflow fails when a copy differs from what `ui/` builds, so edit the sources, run the build and commit both.

With `--element`, write [the custom element](../../shared/custom-elements.md) in plain JavaScript, which needs no bundler, and register `MaintenanceBannerNotice`. Keep `maintenance-banner.js`, the files it imports and `maintenance-banner.css` in `ui/src/`, which the build copies as they are. Every renderer loads that module.

For a renderer's components, the generator writes `ui/vite.config.ts` from the renderer's `extensions.vite.config` template and prints the packages to install. `npm run build` bundles `ui/src/maintenance-banner.ts` into `ui/dist/` and copies every emitted chunk. Keep the [import map's dependencies](../../shared/asset-module-contract.md) external. `npm run watch -- --outDir ../rust/dist` bundles into the crate on each change.

The generated module names its renderer by ID, as `RendererId("react")`, and the renderer's crate is a development dependency of the tests alone. An application on another renderer installs the plugin without compiling that crate. Ship custom elements beside the renderer's module, and [that application's panel](../extending/asset-modules.md#targets) loads them instead.

Keep `ui/package.json` private when the crate carries everything. Publish an npm package only for applications that import your frontend code, with core and the renderer as peer dependencies, released with the crate.

In a plugin for several languages, `npm run build` copies the same files into each language's directory. Keep IDs, settings, component names and schema versions the same.

## Style the plugin's elements

Compile the plugin's CSS on its own. `@halogenhq/core/plugin.css` gives the panel's utilities, such as `bg-inset`, `text-muted-foreground` and `p-section`. Point Tailwind at the element files:

```css {title="ui/css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../src/*.js';
```

Build the stylesheet that the banner's module lists in `stylesheets` beside the elements, then copy them into the crate:

```shell
cd ui
npx @tailwindcss/cli -i css/maintenance-banner.css -o src/maintenance-banner.css --minify
npm run build
```

Put the first command at the start of the `build` script in `ui/package.json`, so CI builds the stylesheet before it compares the copies.

The `styles` job of the `ui` workflow refuses a literal color, so the panel's colors and its dark mode reach the plugin's parts. Read a [token](../../shared/design-tokens.md) with `var()`, mix tokens with `color-mix()`, or set your own color as a custom property with a value for each mode.

The output holds the utilities that your files use, and reads the panel's token values for each mode and density. The panel's and the theme's utilities take priority over the plugin's layer. See [Styling a plugin](../extending/asset-modules.md#styling-a-plugin).

## Ship the bundle in the crate

Commit the copies in the plugin's repository. Check that the archive holds the sources, `dist/`, `resources/`, the README and the license, and `database/` and `build.rs` for a plugin with tables:

```shell
cd rust
cargo package --list
```

## Build the crate on its own

`halogen` enables laravel-rust's `database` feature, which compiles only beside a driver, and the application supplies the driver. The generated crate has a `database-sqlite` feature that turns SQLite's on, for the commands that check the crate alone. Run Cargo in `rust/`:

```shell
cargo clippy --all-targets --features database-sqlite -- -D warnings
```

The generated manifest requires the Halogen and Laravel Rust versions that generated it, builds docs.rs with SQLite, and gives the tests SQLite's and PostgreSQL's drivers, and MySQL's with `--migration`. It turns off Halogen's default features, so the application decides on optional support such as workbooks and passkeys.

`deny.toml` allows the licenses of Halogen's own dependencies and the git source of Halogen's repository. Add a license there when a dependency of yours needs one. A yanked release fails like an advisory. An unmaintained crate fails when your crate names it, and Halogen answers for its own dependencies. The bans keep the database drivers out of the crate's own graph, since the application picks its driver.

### Build on Halogen between two releases

A plugin that needs what Halogen's `main` branch holds before its next release requires that branch's version, such as `0.5.0-dev.0`. crates.io never has such a version, so the manifest builds Halogen's crates from one commit of their repository, the renderer of the tests included, and `Cargo.lock` holds that commit. The generator writes this section when your application builds Halogen from git, from the commit that the application's lock holds. On a checkout of Halogen, it prints the section for you to fill in.

```toml {title="rust/Cargo.toml"}
[features]
database-sqlite = ["laravel-rust/database-sqlite"]

[dependencies]
halogen = { version = "0.5.0-dev.0", default-features = false }
laravel-rust = { version = "0.4.0", default-features = false }

[dev-dependencies]
halogen = { version = "0.5.0-dev.0", default-features = false, features = ["contract-checks"] }
halogen-react = "0.5.0-dev.0"
laravel-rust = { version = "0.4.0", default-features = false, features = ["database-sqlite", "database-postgres", "database-mysql"] }

[package.metadata.docs.rs]
features = ["database-sqlite"]

[package.metadata.cargo-machete.renamed]
laravel-rust = "laravel"

# Halogen 0.5.0-dev.0 is a commit between two releases, which crates.io doesn't have: the crate builds it from
# its repository until it requires a release.
[patch.crates-io]
halogen = { git = "https://github.com/halogenhq/halogen", rev = "<commit>" }
halogen-react = { git = "https://github.com/halogenhq/halogen", rev = "<commit>" }
```

Pin the commit with `rev`, never a branch, so every build and every CI run builds the commit that your tests passed on. Raise it in a change of your own, with the lock file that `cargo update -p halogen` writes.

A package leaves `[patch]` out and builds on crates.io's releases alone. While the manifest patches Halogen, the `package` and `semver` jobs and the directory's compatibility check skip, and the release refuses to publish. Once the release that you build on is out, require it, as `halogen = "0.5.0"`, and delete the section.

## Test the crate

Test the crate with `halogen::testing`:

- `assert_plugin_conforms::<U, R>(plugin)` boots the plugin in an `Admin` panel of its own on the renderer `R`, with the test kit's database notifications, `FixtureNotification`, which a queued action needs. It checks the schema versions and the modules' lists, and reads back each resource's and render hook's schema. Run it for each renderer that you support, with each value of the plugin that your README shows.
- With the `contract-checks` feature, which the generated dev-dependencies turn on, it checks the props that each component receives once against `resources/js/halogen/<name>.schema.json` under `MANIFEST_DIR`. A mismatch names the owner, the component, the JSON pointer and the rule.
- `assert_plugin_conforms_in::<P, R, _, _>(panel)` checks the plugin in a panel that the test builds, for another panel ID, tenants or a resource that the plugin requires.
- `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` gives the feature tests an application of their own. It registers the plugin's service provider, and migrates the plugin's tables and the table of `FixtureNotification` on SQLite in memory. The generated test passes `DATABASE_URL` through `with_env` when it's set, and checks that the panel serves the plugin's module. A panel with a queued action shows `FixtureNotification`s, as [Test a plugin crate](../testing/extensions.md#test-a-plugin-crate) describes.

Test a configured message too, since the default section leaves the banner's module unloaded. For props that `props_with` computes on each visit, `assert_render_hook_props` reloads them in a request and checks them against the component's schema.

A plugin that asks nothing of its users beyond `PanelUser` tests with `FixtureUser`. A plugin with a user trait declares a user type under `tests/` that implements `Authenticatable` and the trait, with the abilities that each test needs: an editor who may and a reader who may not, whose denials are tests too.

`npm test` in `ui/` runs `tests/elements.test.ts`, whose `runPluginElements` from `@halogenhq/conformance/plugin` checks the elements against the [element contract](../../shared/frontend-conformance.md).

## Check each change in CI

The generated workflows run on pull requests and on pushes to `main`. `rust.yml` and `compatibility.yml` also run each Monday, so an advisory published since your last change fails a run.

| Workflow | Job | Checks |
|---|---|---|
| `rust.yml` | `lint` | Formatting, Clippy with SQLite, unused dependencies with cargo-machete, and `deny.toml`'s advisories, licenses, sources and bans with cargo-deny |
| | `test` | The feature and conformance tests on each engine of the matrix |
| | `manifest` | Whether `Cargo.toml` patches crates.io, which the `package` and `semver` jobs wait on |
| | `package` | That the archive carries the bundle's files, and that the packaged crate builds, once the manifest patches nothing |
| | `semver` | A pull request's public API against its base, once the manifest patches nothing |
| `ui.yml` | `build` | The element tests, and each language's copies, as git tracks them, against what `ui/` builds |
| | `styles` | Stylesheets without a literal color, by `stylelint.config.mjs` |
| `zizmor.yml` | `zizmor` | The workflows' permissions and injection risks |

Cargo runs with `--locked`, so a change that would rewrite `Cargo.lock` fails until you commit the lock file. The `test` job runs on SQLite in memory and on a PostgreSQL 19 service. With `--migration`, it adds MySQL 9.7 and MariaDB 12.3, each leg with its own image and `DATABASE_URL`. The workflows pin each action by commit, and Dependabot proposes each update once its release is a week old.

`compatibility.yml` calls [the plugin directory's own check](https://github.com/halogenhq/plugins#check-a-plugin-in-its-own-ci), apart from the other workflows, whose results it leaves alone. The check takes each Halogen release from 0.4.0 that the crate's requirement allows and that isn't yanked, with the Laravel Rust that the release requires and the newest patch of that minor. For each pair, it builds an application with the plugin once. Then, on SQLite, PostgreSQL 19, MySQL 9.7 and MariaDB 12.3 in turn, it runs the plugin's migrations and the conformance check on each renderer, and opens the panel's first page. It fails when no release fits the requirement, so it skips while the manifest patches Halogen.

Once the plugin is listed, the directory runs the same check each night on every combination of its latest release that hasn't run, and runs each one again after a week. The listing's page shows each result with a link to its run, so your own CI shows a failure before your listing does.

### Check a plugin that needs the application's types

The check's application signs in a user of its own and has the plugin's tables and the test kit's notifications, with no model or resource of a host. A plugin that asks nothing of the user beyond `PanelUser` is checked with `FixtureUser`. A plugin whose user trait asks more exports a user type that implements it, with every ability that the check opens:

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/directory-check]{meta='title="rust/src/lib.rs"'}

Name that type in brackets after the plugin's. The check signs in its `Default`, and needs Halogen 0.5 or later, whose test kit takes any user:

```yaml {title=".github/workflows/compatibility.yml"}
with:
  language: rust
  package: halogen-announcements
  plugin: halogen_announcements::Announcements[halogen_announcements::CheckUser]
```

Run your conformance test over it too, as `assert_plugin_conforms::<CheckUser, React>(Announcements)`, so a change that breaks the check fails your own tests first.

A plugin with a type parameter exports an alias that fills it with a resource of the crate's own, as Redirects would with `halogen_redirects::check::Checked[halogen_redirects::check::CheckUser]`. The check's database holds the plugin's tables and the test kit's notifications alone, so that resource answers the plugin with fixed values. Give every setting a default, since the check sets none. The directory's guide has [an alias and its module](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#check-a-plugin-that-needs-the-hosts-types).

## Publish

Document the installation, the panel's setters, the environment variables and the supported releases in the crate's README. List the languages and renderers, and any user trait or foreign key migration that the application adds. [Install and configure a plugin](install.md) is what the application's developer reads.

crates.io trusts a workflow only for a crate that it has, so publish the first version by hand with an API token, after a dry run:

```shell
cd rust
cargo publish --locked --dry-run --features database-sqlite
cargo publish --locked --features database-sqlite
```

On crates.io, name the repository, `release.yml` and the `release` environment as the crate's trusted publisher. Then tag each version, the first one included:

```shell
git tag v0.1.0
git push origin v0.1.0
```

One tag releases the package of every language. The `check` job of `release.yml` stops the release unless `CHANGELOG.md` has a section of the version, `rust/Cargo.toml` is at the version and patches nothing, and every package builds. The `rust` job then publishes the crate, or finds the version on crates.io and leaves it. `rust-lang/crates-io-auth-action` exchanges the workflow's OIDC token for a publishing token of 30 minutes. In a plugin with a Go module, the `go` job tags the module `go/v0.1.0` on the same commit.

The languages' jobs don't wait for each other. When one fails after `check`, run it again, so every package stays at one version.

If you ship an npm package, publish it from the same workflow, with `npm publish --provenance` and `id-token: write`.

## Publish a security advisory

Take reports privately, through the repository's security advisories, as the generated README asks. Publish the advisory once a release has the fix, so an application can act on it the same day.

| Where | When | Who reads it |
|---|---|---|
| The plugin directory's `advisories.toml`, by a pull request or an issue on `halogenhq/plugins` | Always | [`halogen:doctor --advisories`](../deployment/doctor.md#check-the-plugins-for-advisories) and the plugin's listing |
| [RustSec's database](https://github.com/rustsec/advisory-db), by a pull request | The crate meets the lower bounds of use in its [contributing guide](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md) | `cargo audit` and `cargo deny` |

An entry names the plugin's ID, the versions that it affects and the first one with the fix. Leave `fixed` out while no release has one:

```toml {title="advisories.toml"}
[[advisory]]
id = "HALOGEN-2026-0001"
plugin = "maintenance-banner"
summary = "The banner renders its message as HTML"
severity = "high"
url = "https://github.com/acme/halogen-maintenance-banner/security/advisories"
languages = ["rust"]
affected = [{ introduced = "0.1.0", fixed = "0.1.3" }]
```

`severity` is `low`, `medium`, `high` or `critical`, and `summary` is one sentence without its full stop. Without `languages`, the advisory covers every language's packages. A version has no leading `v`, and a range without `introduced` covers every earlier version.

The doctor compares the ranges with the plugin's `VERSION`, so a plugin that leaves it `None` matches no advisory.

## List it in the plugin directory

The [plugin directory](https://halogenhq.dev/plugins) lists plugins, themes, icon sets and kits, free and paid, and opens to outside authors with Halogen 0.5.0. A listing is a pull request on `halogenhq/plugins` that adds a folder named for your plugin's ID, and one for you if the directory doesn't have it, as [the directory's guide](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#list-a-plugin) describes:

```text
listings/maintenance-banner/
├── listing.toml
├── cover-light.webp, cover-dark.webp
└── screenshots/
    └── banner-light.webp, banner-dark.webp
authors/acme/
├── author.toml
└── avatar.webp
```

`listing.toml` gives the type, `plugin`, one to three categories, each language's package, the repository, public docs and the price. It holds the alt text of the cover and of each screenshot, and discloses network calls, external services and telemetry. A paid listing gives its amount, currency, period and the page that sells it, and Halogen takes no part in the sale. `author.toml` holds your name, a short bio and up to four links, and only your account, or a public member of your organization, changes it.

Each image comes in a light and a dark variant, as WebP: the cover at exactly 1600 by 1000 pixels, a desktop screenshot at 2880 by 1800 and a phone screenshot at 1170 by 2532. The cover shows the plugin's own screen, cropped to what it adds, with no logo or text that the card repeats. The directory's `tools/cover` draws one from a crop of your screen in its template.

Versions, licenses, owners, stars and downloads come from crates.io and GitHub. Open the pull request from a GitHub account that owns the crate on crates.io itself, since ownership through a team doesn't count.

The directory builds the plugin as the `.github/workflows/compatibility.yml` on the default branch of the repository that the crate's latest release names. It checks that release with the `plugin` and `renderers` of the job whose `package` is your crate, so keep the generated workflow: without it, the check fails. A theme's and an icon set's job carries its `mode`, which the generators write. A paid crate that isn't public skips the check, and its page says so.

The listing's page shows the README that the release packed, the changelog at the release's commit, each Halogen release's result on each engine, and the numbers with the day they were read. The maintainer reviews the listing before merging it, and doesn't review the plugin's code. Review a plugin's code, routes and dependencies yourself before you install it.

## Port a Filament plugin

Keep the decisions that differ between panels on the plugin's value. Move what the package registers into a service provider, and give each browser component a typed props contract.

| Filament | Halogen |
|---|---|
| `Filament\Contracts\Plugin`, `getId()`, `register` and `boot` | `Plugin<U, P>`, `ID`, `register` and `boot` |
| `make()` and fluent setters | A value with setters of its own, passed to `plugin_with` |
| `BlogPlugin::get()` | `halogen::plugin::<P>().await?` |
| `configurePackage` and `hasMigration` | The crate's `ServiceProvider`, and `--migration` |
| `FilamentAsset::register` and `AlpineComponent::make` | An embedded asset module of custom elements or a renderer's components |
| `Css::make` | A stylesheet compiled from `@halogenhq/core/plugin.css`, listed in `stylesheets` |
| `PanelsRenderHook::SIDEBAR_NAV_END` | `render_hook::<C>(RenderHook::SidebarNavEnd, props)` |
| `viteTheme` | `theme_preset::<T>()` with a [theme crate](../extending/themes.md), which embeds its compiled CSS |
| `configure.php` | `make:halogen-plugin --crate` |
| The plugin directory | A listing in Halogen's plugin directory |

For a Blade view, write a custom element or a renderer's component, and describe its props with a Rust struct and a JSON Schema. The panel checks the module's list of components before the first request.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
