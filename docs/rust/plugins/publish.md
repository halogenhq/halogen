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

Package a [working plugin](build.md) so another application can install it with a crate dependency and one registration per panel. The crate carries its browser files, settings and migrations. What it needs from an application's user or resources, it asks for with traits.

## Generate the crate

Generate a maintenance banner with a custom element and the repository URL that belongs in the manifest.

```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```

The package and its release files are in `packages/halogen-maintenance-banner`.

| File | Purpose |
|---|---|
| `Cargo.toml` | Package metadata, Rust requirement, licensing, repository, keywords, categories, archive contents and docs.rs options |
| `src/lib.rs` | Plugin, service provider, version, crate directory and embedded module |
| `dist/` | Files embedded by the crate |
| `resources/js/halogen/` | JSON Schema for the notice props with `--element` |
| `tests/plugin.rs` | Conformance and application tests |
| `README.md`, `CHANGELOG.md`, `LICENSE-MIT`, `LICENSE-APACHE` | Installation, compatibility, release history and license terms |
| `stylelint.config.mjs` | The rule that refuses a literal color |
| `.github/workflows/` and `.github/dependabot.yml` | Checks, the directory's compatibility check, the release workflow and dependency updates |
| `package.json` | Private frontend build or test scripts |

For a plugin that stores records, include `--migration`. This command generates a separate Link Checker crate.

```shell
laravel make:halogen-plugin LinkChecker --crate --element --migration
```

| File | Addition |
|---|---|
| `database/migrations/<timestamp>_create_link_checker_table.rs` | Table definition with engine-specific collation |
| `build.rs` | Watches the migration directory for changes |
| `src/lib.rs` | Migrations registered in the service provider |
| `Cargo.toml` | Packages the migrations and build script and adds the MySQL driver for tests |
| `.github/workflows/ci.yml` | Exercises SQLite, PostgreSQL, MySQL and MariaDB |

For local development, run the printed `cargo add --path` command and register `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()`. Set `repository` in the manifest if you left out `--repository`. Put the crate at the root of its own repository to run the generated workflows.

## Lay out the crate

The [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/README.md) shows where a plugin with its own models keeps source files, assets and tests.

```text
halogen-redirects/
├── Cargo.toml
├── build.rs                      the migrations directory, watched by Cargo
├── src/
│   ├── lib.rs                    the plugin, its config section and its service provider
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

Keep [migrations](#ship-the-plugins-tables) in `database/` and [stylesheet sources](#style-the-plugins-elements) outside `dist/`. Package the props schemas too, where [conformance tests](#test-the-crate) find them after installation.

## Name the crate

For a community crate, use `<vendor>-halogen-<name>`. With `--vendor acme` the generator produces `acme-halogen-maintenance-banner`. Reserve the shorter `halogen-<name>` form for a specific name that won't imply official ownership. Official crates belong to a `github:halogenhq:<team>` team on crates.io.

Use the crate name with a leading `halogen-` removed for both `ID` and the embedded namespace. The two banner names yield `maintenance-banner` and `acme-halogen-maintenance-banner` respectively. Each gets its own path under `/vendor/`.

## Version the crate and its bundle

Follow Semantic Versioning and record releases in `CHANGELOG.md`. Keep `ID` stable. Set `VERSION` to `Some(env!("CARGO_PKG_VERSION"))` so `halogen:doctor` can identify the installed release.

The browser files implement one schema version. Write that integer in `SCHEMA` and in each module's `schema` call. A mismatch stops startup.

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Rebuilding Rust alone leaves prebuilt JavaScript unchanged. Rebuild and verify the browser files before changing their schema version.

Each Halogen minor runs on its own Laravel minor, so a plugin release supports one Halogen minor. Set it in the manifest, and show which plugin releases go with which Halogen minor in the README.

```md {title="README.md"}
| halogen | halogen-maintenance-banner |
|---|---|
| 0.4 | 0.1 |
```

## Make it a plugin of any panel

The banner needs a serializable user that implements `Authenticatable` and a panel ID that implements `PanelId`. Implement `Plugin<U, P>` with those bounds. Define `BUNDLE` in the crate as a `laravel::embed::Embedded` constant using `laravel::embed!("dist")`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/6]{meta='title="packages/halogen-maintenance-banner/src/lib.rs"'}

`MaintenanceBannerConfig` reads `MAINTENANCE_BANNER` as an optional string. When it has a value, `register` adds `Banner` at `ContentBefore` and loads the custom element module and CSS. Leave the variable unset to skip both registrations.

Settings that weaken a panel belong to its host. A plugin that calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only` fails the boot. If yours needs [one of them](reference.md#settings-that-only-the-host-sets), say in the README which call the host adds and what it gives up.

The manifest name comes from `Banner::COMPONENT`, which is `MaintenanceBannerNotice`. `MANIFEST_DIR` points tests at the plugin's own props schemas even when an application runs the checks.

## Make it generic over the application's user

A plugin that owns a resource may need an ability specific to its application. Put that requirement on a trait. The Announcements crate defines `AnnouncementsUser`, its own `Announcement` model and a policy with generic methods.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/7]{meta='title="packages/halogen-announcements/src/lib.rs"'}

`AnnouncementPolicy::view_any` lets the team list announcements. Creation, updates and deletion depend on `can_publish_announcements`. The resource requires a title and makes it searchable. `AnnouncementsServiceProvider` registers the migrations, and `Announcements` adds that provider and `AnnouncementResource<U>`.

The application implements `halogen_announcements::AnnouncementsUser` for `User` and registers `.plugin::<Announcements>()`. The resource macro carries the bound on `U` into the generated resource and its `Resource<U>` implementation. You can use the same generic form for a resource over [a record store](../resources/record-stores.md), whose store implements `TableSource<U>` and `RecordStore<U>` for each such `U`, and for `#[halogen::page]` and `#[halogen::relation_manager]`.

Keep the policy methods on a plain implementation. `#[policy]` rejects a generic implementation. The generic resource takes no `user` argument. Its actions run in the request. The macro rejects `export` and `import` because queued jobs need a concrete type for restoration.

If you need application records, define a trait the application implements for its resource, and take that resource as a type parameter of the plugin. Redirects uses `PostLinks` to read posts and stores their keys in `post_id`.

Tests and [the plugin directory's check](#check-a-plugin-that-needs-the-applications-types) have no application to implement these traits, so the crate implements them for types of its own.

## Ship the plugin's tables

With `--migration` the crate's service provider registers the migrations, as [Laravel for Rust packages](https://laravel.com/rust/docs/0.x/packages#migrations) describes. The application's `migrate` command runs the combined migrations in filename order.

For `Announcement`, create the table with an ID, title and timestamps. The migration receives a mutable transaction and returns `laravel::Result<()>`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/8]{meta='title="packages/halogen-announcements/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

`laravel::db::migrations!` reads `database/migrations` at compile time. Put this build script at the crate root so Cargo detects additions and renames.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/9]{meta='title="packages/halogen-announcements/build.rs"'}

Include `/database` and `/build.rs` in the published archive. Let the application select its driver. Use the schema builder for portable definitions and branch on `tx.driver()` for engine differences. For example, Redirects uses `utf8mb4_bin` on MySQL and MariaDB to distinguish `/Rust` and `/rust`.

The plugin can store an application key without knowing its table. An application that wants a foreign key adds a later migration. This one links `redirects.post_id` to `posts.id` and deletes the matching redirects when a post is deleted.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

Document the optional constraint for consumers. Test it against a fixture table in the plugin crate. On SQLite the schema builder handles the table rebuild.

## Discover the plugin's settings

The application's discovery covers its own crate. In the `config` of the plugin's service provider call `config.discover(env!("CARGO_CRATE_NAME"), env)`. Application configuration runs afterward and can override the section in `with_config`. A missing required section stops startup. The plugin's `register` and `boot` receive the resolved settings.

In the provider's `register`, add migrations and call `app.discover(env!("CARGO_CRATE_NAME"))` for listeners, commands and services. Laravel registers the provider once across all panels. See [Installation](reference.md#installation) for what the panel does with it.

## Package the browser assets

With `--element`, implement [the custom element](../../shared/custom-elements.md) in plain JavaScript. Register `MaintenanceBannerNotice`. Include `maintenance-banner.js`, its relative imports and `maintenance-banner.css` under `dist/`. Every renderer can load that module.

For renderer components, the generator uses the renderer's `extensions.vite.config` template for `vite.config.ts`. Follow the printed dependency commands. `npm run build` bundles `resources/js/maintenance-banner.ts` into `dist/maintenance-banner.js`. Ship every emitted chunk and keep the [import map dependencies](../../shared/asset-module-contract.md) external.

The generated module names its renderer by ID, as `RendererId("react")`, and the renderer's crate is a development dependency that the tests use. An application on another renderer installs the plugin without compiling that crate. Offer custom elements beside it, and [that application's panel](../extending/asset-modules.md#targets) loads those.

Keep `package.json` private when the crate supplies everything. Publish to npm if applications import your frontend code directly. Declare compatible core and renderer peer dependencies and release the package alongside the crate.

If you support both editions, build the frontend once and embed it in each package. Keep IDs, settings, component names, schema versions and major and minor release numbers aligned.

## Style the plugin's elements

Compile the plugin's CSS independently of the application. `@halogenhq/core/plugin.css` provides utilities such as `bg-inset`, `text-muted-foreground` and `p-section`. Point Tailwind at the element files.

```css {title="css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../dist/*.js';
```

Build the file named by `stylesheets` in the banner module.

```shell
npx @tailwindcss/cli -i css/maintenance-banner.css -o dist/maintenance-banner.css --minify
```

The `styles` job of the generated CI refuses a literal color in a rule, so the panel's colors and its dark mode reach the plugin's parts. Read a [token](../../shared/design-tokens.md) with `var()`, mix tokens with `color-mix()`, or put your own color in a custom property that has a value for each mode.

The output includes the utilities your files use and reads the panel's token values for each mode and density. The panel and theme utilities take priority over the plugin's layer. See [Styling a plugin](../extending/asset-modules.md#styling-a-plugin).

## Ship the bundle in the crate

Commit the built files in the plugin repository. Check the Cargo archive for source, `dist/`, `resources/`, README, changelog and licenses. For a plugin with tables, check `database/` and `build.rs` too.

```shell
cargo package --list
```

## Build the crate on its own

Halogen enables the `database` feature of `laravel-rust`. The application normally supplies the driver. When checking a plugin on its own, select a driver for the command.

```shell
cargo clippy --all-targets --features laravel-rust/database-sqlite -- -D warnings
```

The generated manifest requires the Halogen and Laravel for Rust releases that generated it, selects SQLite for docs.rs and includes SQLite and PostgreSQL for tests. With `--migration` it adds `database-mysql` for MySQL and MariaDB.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4.0", default-features = false }
laravel-rust = { version = "0.4.0", default-features = false }

[dev-dependencies]
halogen = { version = "0.4.0", default-features = false, features = ["contract-checks"] }
laravel-rust = { version = "0.4.0", default-features = false, features = ["database-sqlite", "database-postgres", "database-mysql"] }

[package.metadata.docs.rs]
features = ["laravel-rust/database-sqlite"]
```

Leave default features off so the application decides whether to include optional support such as workbooks or passkeys.

## Test the crate

Test the crate with `halogen::testing`.

- Run `assert_plugin_conforms::<U, R>(plugin)` for each supported renderer, with each value of the plugin that your README shows. It checks schema versions and module registrations and round-trips resource and hook schemas on an admin panel.
- Enable `contract-checks` to check fixed props against `resources/js/halogen/<name>.schema.json` under `MANIFEST_DIR`. A mismatch names the owner, component, JSON Pointer and failed rule.
- Use `assert_plugin_conforms_in::<P, R, _, _>(panel)` for another panel ID, tenancy or a required application resource. The panel adds the plugin, as an application's does.
- Use `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` to run feature tests with `FixtureUser`. The application registers the plugin's service provider and migrates its tables. The generated test uses in-memory SQLite unless it passes `DATABASE_URL` through `with_env`.

Test a configured banner message too. Its default value leaves the module unloaded. For computed `props_with` values, inspect `renderHookProps` in a request.

A plugin with a user trait implements it for `FixtureUser` in its library. In an integration test under `tests/` both the trait and the type are external, and Rust's orphan rule refuses the implementation there. See [Test a plugin crate](../testing/extensions.md#test-a-plugin-crate).

Run `npm test` for `tests/elements.test.ts`. It uses `runPluginElements` from `@halogenhq/conformance/plugin` to check the [element contract](../../shared/frontend-conformance.md).

## Check each change in CI

The generated workflows run on pull requests, pushes to `main` and a weekly schedule. `ci.yml` holds these jobs:

| Job | Checks |
|---|---|
| `lint` | Formatting and Clippy with SQLite |
| `test` | Feature and conformance tests across the database matrix |
| `package` | Rebuilt renderer output or element tests, archive contents and compilation of the packaged crate |
| `styles` | Stylesheets without a literal color, by `stylelint.config.mjs` |
| `semver` | Public API compatibility against the pull request's base |
| `audit` | RustSec advisories |
| `zizmor` | Workflow permissions and injection risks |

With migrations, the matrix uses in-memory SQLite and service containers for PostgreSQL 19, MySQL 9.7 and MariaDB 12.3. Each job selects its own image and `DATABASE_URL`.

For compiled CSS, add the stylesheet build to `package`. Run `git diff --exit-code -- dist` after the build so stale output fails CI. The workflows pin actions by commit and Dependabot proposes updates.

`compatibility.yml` calls [the plugin directory's own check](https://github.com/halogenhq/plugins#check-a-plugin-in-its-own-ci), apart from `ci.yml`, whose result it leaves alone. The check takes each Halogen release from 0.4.0 that the crate's requirement allows and that isn't yanked. On each one it boots an application with the plugin, runs the conformance check on each renderer and opens the panel's home. It fails when the requirement allows no such release.

The directory runs the same check on a listed plugin, so a failure here shows before it reaches your listing.

### Check a plugin that needs the application's types

The check's application signs in `FixtureUser` and has the plugin's tables, with no model or resource of a host. A plugin that asks the application for more exports types that answer it. Implement the user trait where the crate always compiles it, outside `#[cfg(test)]`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/directory-check]{meta='title="packages/halogen-announcements/src/lib.rs"'}

The crate's tests use this implementation too. `plugin` in `compatibility.yml` stays the type that the generator wrote.

A plugin with a type parameter exports an alias that fills it with a resource of the crate's own. Redirects would name one over its own posts:

```yaml {title=".github/workflows/compatibility.yml"}
with:
  edition: rust
  package: halogen-redirects
  plugin: halogen_redirects::check::Checked
```

The check's database has no table but the plugin's, so let that resource answer the plugin with fixed values. Give every setting a default as well, since the check sets none. The directory's guide has [an alias and its module](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#check-a-plugin-that-needs-the-hosts-types).

## Publish

Document installation, panel setters, environment variables and supported releases in the README. List editions and renderers. Include any required user trait and application-owned foreign key migration. See [Install and configure a plugin](install.md) for what consumers need.

Use a crates.io API token for the first release. Inspect the dry run before publishing.

```shell
cargo publish --dry-run --features laravel-rust/database-sqlite
cargo publish --features laravel-rust/database-sqlite
```

On crates.io, configure the repository, `release.yml` and the `release` environment as the trusted publisher. A tag such as `v0.1.0` then runs the generated workflow. `rust-lang/crates-io-auth-action` exchanges the workflow's OIDC token for a short-lived publishing token.

If you ship an npm package, publish it from the same workflow with `npm publish --provenance` and `id-token: write`.

## Publish a security advisory

Take reports privately, through the repository's security advisories, as the generated README asks. Publish the advisory once a release has the fix, so an application can act on it the same day.

| Where | When | Who reads it |
|---|---|---|
| The plugin directory's `advisories.toml`, by a pull request or an issue on `halogenhq/plugins` | Always | [`halogen:doctor --advisories`](../deployment/doctor.md#check-the-plugins-for-advisories), and the plugin's listing |
| [RustSec's database](https://github.com/rustsec/advisory-db), by a pull request | The crate is on crates.io and meets the lower bounds of use in its [contributing guide](https://github.com/rustsec/advisory-db/blob/main/CONTRIBUTING.md) | `cargo audit` and `cargo deny` |

An entry names the plugin's ID, the versions that it affects and the first one with the fix. Leave `fixed` out while no release has one.

```toml {title="advisories.toml"}
[[advisory]]
id = "HALOGEN-2026-0001"
plugin = "maintenance-banner"
summary = "The banner renders its message as HTML"
severity = "high"
url = "https://github.com/acme/halogen-maintenance-banner/security/advisories"
editions = ["rust"]
affected = [{ introduced = "0.1.0", fixed = "0.1.3" }]
```

`severity` is `low`, `medium`, `high` or `critical`, and the summary is one sentence without its full stop. Without `editions`, the advisory covers the packages of both. Versions are semantic ones without a leading `v`, and `introduced` is left out when every earlier version is affected.

The doctor compares them with the plugin's `VERSION`, so a plugin that leaves it `None` matches nothing.

## List it in the plugin directory

Open a pull request on `halogenhq/plugins` with a TOML listing named for your plugin ID and its image, as [the directory's guide](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#list-a-plugin) describes. The listing names each edition's package, links the repository and public docs, gives the pricing and discloses network calls, external services and telemetry. The image is 16:9 and at least 1600 by 900 pixels.

Versions, licenses and owners come from the registries. Open the pull request from a GitHub account that owns the crate on crates.io itself, since ownership through a team isn't enough.

The directory learns how to build the plugin from `.github/workflows/compatibility.yml`, on the default branch of the repository that `Cargo.toml` names. It checks the crate's latest release with the `plugin` and `renderers` of the call whose `package` is your crate. Without that workflow the check fails, so keep the generated one.

The maintainer reviews the listing before merging it, and doesn't review the plugin's code. Badges report specific checks such as **Checked on Halogen x.y**. Review the code, routes and dependencies yourself before installing a plugin.

## Port a Filament plugin

Keep the panel-specific decisions on the plugin value. Move what the package registers into a service provider and give each browser component a typed props contract.

| Filament | Halogen |
|---|---|
| `Filament\Contracts\Plugin`, `getId()`, `register` and `boot` | `Plugin<U, P>`, `ID`, `register` and `boot` |
| `make()` and fluent setters | Configure a value and pass it to `plugin_with`. |
| `BlogPlugin::get()` | `halogen::plugin::<P>().await?` |
| `configurePackage` and `hasMigration` | The crate's `ServiceProvider` and `--migration` |
| `FilamentAsset::register` and `AlpineComponent::make` | Embed an asset module with custom elements or renderer components. |
| `Css::make` | Compile `@halogenhq/core/plugin.css` and list the result in `stylesheets`. |
| `PanelsRenderHook::SIDEBAR_NAV_END` | `render_hook::<C>(RenderHook::SidebarNavEnd, props)` |
| `viteTheme` | Register a theme crate with its compiled CSS. |
| `configure.php` | `make:halogen-plugin --crate` |
| Plugin directory | Submit the package listing to Halogen's plugin directory. |

For a Blade view, write a custom element or renderer component. Describe its props with a Rust struct and a JSON Schema. The panel checks the module manifest before the first request.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
