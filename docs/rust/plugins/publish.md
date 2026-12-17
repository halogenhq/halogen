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

The command writes a repository in `packages/halogen-maintenance-banner`, with the crate in `rust/`.

| Path | Purpose |
|---|---|
| `rust/Cargo.toml` | Package metadata, Rust requirement, licensing, repository, keywords, categories, archive contents and docs.rs options |
| `rust/src/lib.rs` | Plugin, service provider, version, crate directory and embedded module |
| `rust/tests/plugin.rs` | Conformance and application tests |
| `rust/dist/`, `rust/resources/js/` | Copies of what `ui/` builds: the files that the crate embeds and the props schemas |
| `rust/deny.toml` | cargo-deny's rules for the dependencies: advisories, licenses, sources and no database driver |
| `rust/README.md`, `rust/LICENSE` | Installation and compatibility, and the license, for crates.io |
| `rust/rustfmt.toml` | Your application's formatting settings, which the crate's source follows |
| `ui/` | The frontend: the sources in `src/`, the props schemas in `resources/`, and a private `package.json` with the build and test scripts |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of editions, the release history and the MIT license |
| `stylelint.config.mjs` | The rule that refuses a literal color |
| `.github/` | The checks of each part, the directory's compatibility check, the release workflow and dependency updates |

For a plugin that stores records, include `--migration`. This command generates a separate Link Checker plugin.

```shell
laravel make:halogen-plugin LinkChecker --crate --element --migration
```

| Path | Addition |
|---|---|
| `rust/database/migrations/<timestamp>_create_link_checker_table.rs` | Table definition with engine-specific collation |
| `rust/build.rs` | Watches the migration directory for changes |
| `rust/src/lib.rs` | Migrations registered in the service provider |
| `rust/Cargo.toml` | Packages the migrations and build script and adds the MySQL driver for tests |
| `.github/workflows/rust.yml` | Exercises SQLite, PostgreSQL, MySQL and MariaDB |

The command prints what it leaves to you. Run its `cargo generate-lockfile` and commit `rust/Cargo.lock`, since the workflows build on the lock file. For local development, run the printed `cargo add --path` command and register `.plugin::<halogen_maintenance_banner::MaintenanceBanner>()`. Set `repository` in the manifest if you left out `--repository`. The generated workflows run once the directory is a repository of its own.

The [plugin template](https://github.com/halogenhq/plugin-template) holds what the command writes in both editions for a plugin named Example. Read it to see the whole repository and its workflows at work. Start your own plugin with the command, which writes your names in the place of Example's throughout.

## Lay out the crate

`make:halogen-plugin` writes the same layout in Laravel for Go's edition, with the module in `go/`. A plugin of both editions is one repository with one frontend:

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

To add the Go edition, generate it under the same name in a Laravel for Go application and lay its files over yours. `go/` and `.github/workflows/go.yml` are new files. The README, `ui/package.json`, `dependabot.yml`, `compatibility.yml` and `release.yml` each name every edition, so add the other edition's lines to them. The generators write every other file the same.

Keep [migrations](#ship-the-plugins-tables) in `rust/database/` and [stylesheet sources](#style-the-plugins-elements) in `ui/`. The crate carries the props schemas too, where [conformance tests](#test-the-crate) find them after installation.

The [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/plugins/redirects/README.md) shows a plugin crate with models of its own, inside the demo's workspace.

## Name the crate

For a community crate, use `<vendor>-halogen-<name>`. With `--vendor acme` the generator produces `acme-halogen-maintenance-banner`. Reserve the shorter `halogen-<name>` form for a specific name that won't imply official ownership. Official crates belong to a `github:halogenhq:<team>` team on crates.io.

Use the crate name with a leading `halogen-` removed for both `ID` and the embedded namespace. The two banner names yield `maintenance-banner` and `acme-halogen-maintenance-banner` respectively. Each gets its own path under `/vendor/`.

## Version the crate and its bundle

Follow Semantic Versioning and record releases in `CHANGELOG.md`. Every edition has the same version. Keep `ID` stable. Set `VERSION` to `Some(env!("CARGO_PKG_VERSION"))` so `halogen:doctor` can identify the installed release.

The browser files implement one schema version. Write that integer in `SCHEMA` and in each module's `schema` call. A mismatch stops startup.

```text
the `maintenance-banner` plugin (MaintenanceBanner) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Rebuilding Rust alone leaves prebuilt JavaScript unchanged. Rebuild and verify the browser files before changing their schema version.

Each Halogen minor runs on its own Laravel minor, so a plugin release supports one Halogen minor. Set it in the manifest, and show which plugin releases go with which Halogen minor in the crate's README.

```md {title="rust/README.md"}
| halogen | halogen-maintenance-banner |
|---|---|
| 0.5 | 0.1 |
```

## Make it a plugin of any panel

The banner needs a serializable user that implements `Authenticatable` and a panel ID that implements `PanelId`. Implement `Plugin<U, P>` with those bounds. Define `BUNDLE` in the crate as a `laravel::embed::Embedded` constant using `laravel::embed!("dist")`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/6]{meta='title="rust/src/lib.rs"'}

`MaintenanceBannerConfig` reads `MAINTENANCE_BANNER` as an optional string. When it has a value, `register` adds `Banner` at `ContentBefore` and loads the custom element module and CSS. Leave the variable unset to skip both registrations.

Settings that weaken a panel belong to its host. A plugin that calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock` or `content_security_policy_report_only` fails the boot. If yours needs [one of them](reference.md#settings-that-only-the-host-sets), say in the README which call the host adds and what it gives up.

The manifest name comes from `Banner::COMPONENT`, which is `MaintenanceBannerNotice`. `MANIFEST_DIR` points tests at the plugin's own props schemas even when an application runs the checks.

## Make it generic over the application's user

A plugin that owns a resource may need an ability specific to its application. Put that requirement on a trait. The Announcements crate defines `AnnouncementsUser`, its own `Announcement` model and a policy with generic methods.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/7]{meta='title="rust/src/lib.rs"'}

`AnnouncementPolicy::view_any` lets the team list announcements. Creation, updates and deletion depend on `can_publish_announcements`. The resource requires a title and makes it searchable. `AnnouncementsServiceProvider` registers the migrations, and `Announcements` adds that provider and `AnnouncementResource<U>`.

The application implements `halogen_announcements::AnnouncementsUser` for `User` and registers `.plugin::<Announcements>()`. The resource macro carries the bound on `U` into the generated resource and its `Resource<U>` implementation. You can use the same generic form for a resource over [a record store](../resources/record-stores.md), whose store implements `TableSource<U>` and `RecordStore<U>` for each such `U`, and for `#[halogen::page]` and `#[halogen::relation_manager]`.

Keep the policy methods on a plain implementation. `#[policy]` rejects a generic implementation. The generic resource takes no `user` argument. Its actions run in the request. The macro rejects `export` and `import` because queued jobs need a concrete type for restoration.

If you need application records, define a trait the application implements for its resource, and take that resource as a type parameter of the plugin. Redirects uses `PostLinks` to read posts and stores their keys in `post_id`.

The crate's tests have no application to implement these traits, so they declare users of their own, which [Test the crate](#test-the-crate) shows. [The plugin directory's check](#check-a-plugin-that-needs-the-applications-types) signs in a user that the crate exports.

## Ship the plugin's tables

With `--migration` the crate's service provider registers the migrations, as [Laravel for Rust packages](https://laravel.com/rust/docs/0.x/packages#migrations) describes. The application's `migrate` command runs the combined migrations in filename order.

For `Announcement`, create the table with an ID, title and timestamps. The migration receives a mutable transaction and returns `laravel::Result<()>`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/8]{meta='title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

`laravel::db::migrations!` reads the crate's `database/migrations` at compile time. Put this build script beside `Cargo.toml` so Cargo detects additions and renames.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/9]{meta='title="rust/build.rs"'}

Include `/database` and `/build.rs` in the published archive. Let the application select its driver. Use the schema builder for portable definitions and branch on `tx.driver()` for engine differences. For example, Redirects uses `utf8mb4_bin` on MySQL and MariaDB to distinguish `/Rust` and `/rust`.

The plugin can store an application key without knowing its table. An application that wants a foreign key adds a later migration. This one links `redirects.post_id` to `posts.id` and deletes the matching redirects when a post is deleted.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

Document the optional constraint for consumers. Test it against a fixture table in the plugin crate. On SQLite the schema builder handles the table rebuild.

## Discover the plugin's settings

The application's discovery covers its own crate. In the `config` of the plugin's service provider call `config.discover(env!("CARGO_CRATE_NAME"), env)`. Application configuration runs afterward and can override the section in `with_config`. A missing required section stops startup. The plugin's `register` and `boot` receive the resolved settings.

In the provider's `register`, add migrations and call `app.discover(env!("CARGO_CRATE_NAME"))` for listeners, commands and services. Laravel registers the provider once across all panels. See [Installation](reference.md#installation) for what the panel does with it.

## Package the browser assets

`ui/` is the one source of the frontend. `npm run build` copies its output into `rust/dist/` and the props schemas into `rust/resources/js/`, and the `ui` workflow fails when a copy differs from what `ui/` builds. Edit the sources, run the build and commit both.

With `--element`, implement [the custom element](../../shared/custom-elements.md) in plain JavaScript, which needs no bundler. Register `MaintenanceBannerNotice`. Include `maintenance-banner.js`, its relative imports and `maintenance-banner.css` under `ui/src/`. Every renderer can load that module.

For renderer components, the generator uses the renderer's `extensions.vite.config` template for `ui/vite.config.ts`. Follow the printed dependency commands. `npm run build` bundles `ui/src/maintenance-banner.ts` into `ui/dist/` and copies every emitted chunk. Keep the [import map dependencies](../../shared/asset-module-contract.md) external. `npm run watch -- --outDir ../rust/dist` bundles into the crate on each change.

The generated module names its renderer by ID, as `RendererId("react")`, and the renderer's crate is a development dependency that the tests use. An application on another renderer installs the plugin without compiling that crate. Offer custom elements beside it, and [that application's panel](../extending/asset-modules.md#targets) loads those.

Keep `package.json` private when the crate supplies everything. Publish to npm if applications import your frontend code directly. Declare compatible core and renderer peer dependencies and release the package alongside the crate.

With both editions, `npm run build` copies the same files into each. Keep IDs, settings, component names and schema versions aligned.

## Style the plugin's elements

Compile the plugin's CSS independently of the application. `@halogenhq/core/plugin.css` provides utilities such as `bg-inset`, `text-muted-foreground` and `p-section`. Point Tailwind at the element files.

```css {title="ui/css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../src/*.js';
```

Build the file named by `stylesheets` in the banner module beside the elements, then copy them.

```shell
cd ui
npx @tailwindcss/cli -i css/maintenance-banner.css -o src/maintenance-banner.css --minify
npm run build
```

Put the first command in front of the `build` script in `ui/package.json`, so CI builds the stylesheet before it compares the copies.

The `styles` job of the `ui` workflow refuses a literal color in a rule, so the panel's colors and its dark mode reach the plugin's parts. Read a [token](../../shared/design-tokens.md) with `var()`, mix tokens with `color-mix()`, or put your own color in a custom property that has a value for each mode.

The output includes the utilities your files use and reads the panel's token values for each mode and density. The panel and theme utilities take priority over the plugin's layer. See [Styling a plugin](../extending/asset-modules.md#styling-a-plugin).

## Ship the bundle in the crate

Commit the copies in the plugin repository. Check the Cargo archive for source, `dist/`, `resources/`, README and license. For a plugin with tables, check `database/` and `build.rs` too.

```shell
cd rust
cargo package --list
```

## Build the crate on its own

Halogen enables the `database` feature of `laravel-rust`. The application normally supplies the driver. The generated crate has a `database-sqlite` feature that passes SQLite's on, for the commands that check it on its own. Run Cargo in `rust/`.

```shell
cargo clippy --all-targets --features database-sqlite -- -D warnings
```

The generated manifest requires the Halogen and Laravel for Rust versions that generated it, selects SQLite for docs.rs and includes SQLite and PostgreSQL for tests. With `--migration` it adds `database-mysql` for MySQL and MariaDB. Leave default features off so the application decides whether to include optional support such as workbooks or passkeys.

### Build on Halogen between two releases

A plugin that needs what Halogen's `main` branch holds before its next release requires that branch's version, such as `0.5.0-dev.0`. crates.io never has such a version, so the manifest builds Halogen's crates from one commit of their repository, the renderer of its tests included, and `Cargo.lock` holds that commit. The generator writes it so when your application builds Halogen from git, from the commit that the application's lock holds. On a checkout of Halogen it prints the section for you to fill in.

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

Pin the commit with `rev`, never a branch, so that each build and CI's runs build the commit that your tests passed on. Raise it with a change of your own, and commit the lock file that `cargo update -p halogen` writes beside it.

A package leaves `[patch]` out and builds on crates.io's releases alone. While the manifest patches Halogen, the `package` and `semver` jobs and the directory's compatibility check skip, since each builds the crate without its `[patch]`, and the release refuses to publish. Once the release that you build on is out, require it, as `halogen = "0.5.0"`, and drop the section.

## Test the crate

Test the crate with `halogen::testing`.

- Run `assert_plugin_conforms::<U, R>(plugin)` for each supported renderer, with each value of the plugin that your README shows. It checks schema versions and module registrations and round-trips resource and hook schemas on an admin panel.
- Enable `contract-checks` to check fixed props against `resources/js/halogen/<name>.schema.json` under `MANIFEST_DIR`. A mismatch names the owner, component, JSON Pointer and failed rule.
- Use `assert_plugin_conforms_in::<P, R, _, _>(panel)` for another panel ID, tenancy or a required application resource. The panel adds the plugin, as an application's does.
- Use `plugin_app(env!("CARGO_MANIFEST_DIR"), panel)` to run feature tests without an application. The application registers the plugin's service provider and migrates its tables. The generated test uses in-memory SQLite unless it passes `DATABASE_URL` through `with_env`.

Test a configured banner message too. Its default value leaves the module unloaded. For computed `props_with` values, inspect `renderHookProps` in a request.

A plugin that asks nothing of its users beyond `PanelUser` tests with `FixtureUser`. A plugin with a user trait declares a user type in its tests, which implements `Authenticatable` and the trait under `tests/`, with the abilities that each test needs: an editor who may and a reader who may not, whose denials are tests too. See [Test a plugin crate](../testing/extensions.md#test-a-plugin-crate).

Run `npm test` in `ui/` for `tests/elements.test.ts`. It uses `runPluginElements` from `@halogenhq/conformance/plugin` to check the [element contract](../../shared/frontend-conformance.md).

## Check each change in CI

The generated workflows run on pull requests and pushes to `main`. `rust.yml` and `compatibility.yml` run each week as well, so a new advisory shows without a change of yours.

| Workflow | Job | Checks |
|---|---|---|
| `rust.yml` | `lint` | Formatting, Clippy with SQLite, no unused dependency with cargo-machete, and `deny.toml`'s advisories, licenses, sources and bans with cargo-deny |
| | `test` | Feature and conformance tests across the database matrix |
| | `manifest` | Whether `Cargo.toml` patches crates.io, which the `package` and `semver` jobs wait on |
| | `package` | Archive contents and compilation of the packaged crate, once the manifest patches nothing |
| | `semver` | Public API compatibility against the pull request's base, once the manifest patches nothing |
| `ui.yml` | `build` | Element tests, and each edition's copies against what `ui/` builds |
| | `styles` | Stylesheets without a literal color, by `stylelint.config.mjs` |
| `zizmor.yml` | `zizmor` | Workflow permissions and injection risks |

Cargo runs with `--locked`, so a change that would rewrite `Cargo.lock` fails until you commit the lock file. `deny.toml` allows the licenses of Halogen's own dependencies and the git source of Halogen's repository. Add a license there when a dependency of yours needs one. The bans keep database drivers out of the crate's own graph, since the application picks its driver.

With migrations, the matrix uses in-memory SQLite and service containers for PostgreSQL 19, MySQL 9.7 and MariaDB 12.3. Each job selects its own image and `DATABASE_URL`. The workflows pin actions by commit and Dependabot proposes updates.

`compatibility.yml` calls [the plugin directory's own check](https://github.com/halogenhq/plugins#check-a-plugin-in-its-own-ci), apart from the other workflows, whose results it leaves alone. The check takes each Halogen release from 0.4.0 that the crate's requirement allows and that isn't yanked, with the Laravel for Rust that the release requires and the newest patch of that minor. For each pair it builds an application with the plugin once. Then, on SQLite, PostgreSQL 19, MySQL 9.7 and MariaDB 12.3 in turn, it runs the plugin's migrations and the conformance check on each renderer, and opens the panel's home. It fails when the requirement allows no such release, so it skips while the manifest patches Halogen.

Once the plugin is listed, the directory runs the same check each night on its latest release, and again each week on what passed. The listing's page shows each result with a link to its run, so a failure in your own CI shows before it reaches your listing.

### Check a plugin that needs the application's types

The check's application signs in a user of its own and has the plugin's tables, with no model or resource of a host. A plugin whose user trait asks more exports a user type that implements it, with every ability that the check opens. The check signs in its `Default`.

::include[../../../rust/examples/shop/docs/plugins/src/publish.rs#plugins/publish/directory-check]{meta='title="rust/src/lib.rs"'}

Name that type in brackets after the plugin's. A check that names one needs Halogen 0.5 or later.

```yaml {title=".github/workflows/compatibility.yml"}
with:
  edition: rust
  package: halogen-announcements
  plugin: halogen_announcements::Announcements[halogen_announcements::CheckUser]
```

Run your conformance test over it too, as `assert_plugin_conforms::<CheckUser, React>(Announcements)`, so a change that breaks the check fails your own tests first.

A plugin with a type parameter exports an alias that fills it with a resource of the crate's own. Redirects would name one over its own posts, as `halogen_redirects::check::Checked[halogen_redirects::check::CheckUser]`.

The check's database has no table but the plugin's, so let that resource answer the plugin with fixed values. Give every setting a default as well, since the check sets none. The directory's guide has [an alias and its module](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#check-a-plugin-that-needs-the-hosts-types).

## Publish

Document installation, panel setters, environment variables and supported releases in the crate's README. List editions and renderers. Include any required user trait and application-owned foreign key migration. See [Install and configure a plugin](install.md) for what consumers need.

crates.io trusts a workflow only for a crate that it has, so publish the first version by hand with an API token. Inspect the dry run first.

```shell
cd rust
cargo publish --locked --dry-run --features database-sqlite
cargo publish --locked --features database-sqlite
```

On crates.io, configure the repository, `release.yml` and the `release` environment as the trusted publisher. Then tag the version, the first one included:

```shell
git tag v0.1.0
git push origin v0.1.0
```

One tag releases every edition. The `check` job of `release.yml` stops the release unless `CHANGELOG.md` has a section of the version, the manifest is at it and patches nothing, and every package builds. The `rust` job then publishes the crate, or finds the version on crates.io and leaves it. `rust-lang/crates-io-auth-action` exchanges the workflow's OIDC token for a short-lived publishing token. In a plugin of both editions, the `go` job tags the module `go/v0.1.0` on the same commit.

The jobs of the editions don't wait for each other. When one fails after `check`, run it again, so the editions stay at one version.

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

The [plugin directory](https://halogenhq.dev/plugins) lists plugins, themes, icon sets and kits, free and paid, and opens to authors with Halogen 0.5.0. A listing is a pull request on `halogenhq/plugins` that adds a folder named for your plugin ID, and one for you if the directory doesn't have it, as [the directory's guide](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#list-a-plugin) describes.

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

`listing.toml` gives the type, `plugin`, one to three categories, each edition's package, the repository and public docs and the price. It holds the alt text of the cover and of each screenshot, and discloses network calls, external services and telemetry. A paid listing gives its amount, currency and period and the page that sells it, and Halogen takes no part in the sale. `author.toml` holds your name, a short bio and up to four links, and only your account, or a public member of your organization, changes it.

Each image comes in a light and a dark variant, as WebP: the cover at exactly 1600 by 1000 pixels, a desktop screenshot at 2880 by 1800 and a phone screenshot at 1170 by 2532. The cover shows the plugin's own screen, cropped to what it adds, with no logo or text that the card repeats. The directory's `tools/cover` draws one from a crop of your screen in its template.

Versions, licenses, owners, stars and downloads come from the registries and GitHub. Open the pull request from a GitHub account that owns the crate on crates.io itself, since ownership through a team isn't enough.

The directory learns how to build the plugin from `.github/workflows/compatibility.yml`, on the default branch of the repository that `rust/Cargo.toml` names. It checks the crate's latest release with the `plugin` and `renderers` of the call whose `package` is your crate. Without that workflow the check fails, so keep the generated one. A paid crate that isn't public skips the check, and its page says that it wasn't checked.

The listing's page shows the README that the release packed, the changelog at the release's commit, the result of each Halogen release on each engine, and the numbers with the day they were read. The maintainer reviews the listing before merging it, and doesn't review the plugin's code. Review the code, routes and dependencies yourself before installing a plugin.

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
