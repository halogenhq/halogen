---
title: Package and publish a plugin
description: Package a plugin as a Go module for any application's user and panel, with its assets, tables and tests, then publish and list it.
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
---

Package a [working plugin](build.md) so another application can install it with `go get` and one registration per panel. The module carries its browser files, settings and migrations. What it needs from an application's user or resources, it asks for with interfaces.

A plugin's module is released by its own tags. The Halogen module that it builds on [carries no release tag](../getting-started/compatibility.md#one-version-for-every-piece) until the Go edition reaches the Rust edition's features, so a plugin requires [a commit of it](#build-the-crate-on-its-own).

## Generate the module [#generate-the-crate]

Generate a maintenance banner with a custom element. `--repository` is required, since the module path is the repository's `go/` directory.

```shell
laravel make:halogen-plugin MaintenanceBanner --module --element --repository https://github.com/acme/halogen-maintenance-banner
```

The command writes a repository in `packages/halogen-maintenance-banner`, with the module in `go/`.

| Path | Purpose |
|---|---|
| `go/go.mod` | Module path, Go version and the version of Halogen that generated it |
| `go/plugin.go` | Plugin, settings, installation and embedded module |
| `go/plugin_test.go` | Conformance and application tests |
| `go/dist/`, `go/resources/js/` | Copies of what `ui/` builds: the files that the module embeds and the props schemas |
| `go/README.md` | Installation and compatibility, for pkg.go.dev |
| `ui/` | The frontend: the sources in `src/`, the props schemas in `resources/`, and a private `package.json` with the build and test scripts |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of editions, the release history and the MIT license |
| `stylelint.config.mjs` | The rule that refuses a literal color |
| `.github/` | The checks of each part, the directory's compatibility check, the release workflow and dependency updates |

For a plugin that stores records, include `--migration`. This command generates a separate Link Checker plugin.

```shell
laravel make:halogen-plugin LinkChecker --module --element --migration --repository https://github.com/acme/halogen-link-checker
```

| Path | Addition |
|---|---|
| `go/migrations/<timestamp>_create_link_checker_table.go` | Table definition with engine-specific collation |
| `go/migrations/migrations.go` | `All`, the list of the plugin's migrations |
| `go/plugin.go` | Migrations added in `Install` |
| `go/plugin_test.go` | The MySQL driver beside SQLite's and PostgreSQL's |
| `.github/workflows/go.yml` | Exercises SQLite, PostgreSQL, MySQL and MariaDB |

For local development, run the printed `go mod edit -replace` command and `go mod tidy`, then list `maintenancebanner.New[models.User]()` in the panel's `Plugins`. The generated workflows run once the directory is a repository of its own.

The [plugin template](https://github.com/halogenhq/plugin-template) holds what the command writes in both editions for a plugin named Example. Read it to see the whole repository and its workflows at work. Start your own plugin with the command, which writes your names in the place of Example's throughout.

## Lay out the module [#lay-out-the-crate]

`make:halogen-plugin` writes the same layout in Laravel for Rust's edition, with the crate in `rust/`. A plugin of both editions is one repository with one frontend:

```text
halogen-redirects/
├── go/
│   ├── go.mod, go.sum
│   ├── redirects.go              the plugin, its settings and its installation
│   ├── model.go, resource.go     its model, policy and resource
│   ├── redirects_test.go         its tests and their fixture migrations
│   ├── migrations/               the plugin's tables
│   ├── dist/                     a copy of the built modules, embedded
│   ├── resources/js/halogen/     a copy of the props schemas
│   └── README.md
├── rust/                         the crate, where the plugin has one
├── ui/
│   ├── src/                      the modules' sources
│   ├── css/redirects.css         the stylesheet's source
│   ├── resources/js/halogen/     the components' props schemas
│   ├── tests/elements.test.ts    the custom elements against the element contract
│   └── package.json
├── README.md, CHANGELOG.md
└── LICENSE
```

To add the Rust edition, generate it under the same name in a Laravel for Rust application and lay its files over yours. `rust/` and `.github/workflows/rust.yml` are new files. The README, `ui/package.json`, `dependabot.yml`, `compatibility.yml` and `release.yml` each name every edition, so add the other edition's lines to them. The generators write every other file the same.

An application downloads the module in `go/` and the repository's license, and nothing of `ui/`. Keep [migrations](#ship-the-plugins-tables) in `go/` and [stylesheet sources](#style-the-plugins-elements) in `ui/`.

The [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/plugins/redirects/README.md) shows a plugin module with a model of its own, inside Halogen's repository.

## Name the module [#name-the-crate]

For a community module, use `<vendor>-halogen-<name>`. With `--vendor acme` the generator produces `acme-halogen-maintenance-banner`. Reserve the shorter `halogen-<name>` form for a specific name that won't imply official ownership. Official modules live in repositories of the `halogenhq` organization.

Use the module's name with a leading `halogen-` removed for both `ID` and the embedded namespace. The two banner names yield `maintenance-banner` and `acme-halogen-maintenance-banner` respectively. Each gets its own path under `/vendor/`. The Go package is the plugin's own name in one lowercase word, `maintenancebanner`.

## Version the module and its bundle [#version-the-crate-and-its-bundle]

Follow Semantic Versioning and record releases in `CHANGELOG.md`. Every edition has the same version. Keep `ID` stable. `halogen:doctor` reads the installed release from the build information that Go records in the binary, so the plugin declares no version of its own.

The browser files implement one schema version. Return that integer from `Schema` and give it to each module's `Schema` call. A mismatch stops startup.

```text
the maintenance-banner plugin (*maintenancebanner.Plugin[shop/models.User]) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Rebuilding Go alone leaves prebuilt JavaScript unchanged. Rebuild and verify the browser files before changing their schema version.

Stay below `v1.0.0` while your module requires an untagged Halogen, whose public API may change in any commit. Say in the module's README which Halogen version each release of yours was tested on, as `go list -m halogenhq.dev/halogen` prints it.

```md {title="go/README.md"}
| github.com/acme/halogen-maintenance-banner/go | halogenhq.dev/halogen |
|---|---|
| v0.1.0 | v0.0.0-20261216213021-4bf327af4907 |
```

## Make it a plugin of any panel

The banner needs a user that implements `auth.Authenticatable`, which every panel's user does. Give `Plugin` and `New` that type parameter, and embed `dist` with `//go:embed`.

::include[../../../go/examples/shop/docs/plugins/publish/banner/plugin.go#plugins/publish/6]{meta='title="go/plugin.go"'}

`Install` reads `MAINTENANCE_BANNER_MESSAGE` once for the application. `Register` runs before it, so the hook reads the message at request time, with `laravel.ServicesOf`. `VisibleFor` hides the banner from every user while the message is empty, and the page then loads the module's entry without its element.

Settings that weaken a panel belong to its host. A plugin that calls `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock` or `ContentSecurityPolicyReportOnly` fails the boot. If yours needs [one of them](reference.md#settings-that-only-the-host-sets), say in the README which call the host adds and what it gives up.

`MaintenanceBannerNotice` is the name in the render hook, in the module's `Components` and in the JavaScript registration. The boot check compares the first two.

## Make it generic over the application's user

A plugin that owns a resource may need an ability specific to its application. Put that requirement on an interface that embeds `auth.Authenticatable`. The Announcements module defines `User`, its own `Announcement` model and a policy of generic functions.

::include[../../../go/examples/shop/docs/plugins/publish/announcements/plugin.go#plugins/publish/7]{meta='title="go/plugin.go"'}

`ViewAny` lets the team list announcements. Creation, updates and deletion depend on `CanPublishAnnouncements`. The resource requires a title and makes it searchable. `Install` adds the migrations, and `Register` adds the resource.

The application gives its `User` the method and lists `announcements.New[models.User]()`. The compiler refuses the panel until the method exists. Pages, relation managers and render hooks take the same type parameter, through `halogen.For[U]()`.

If you need application records, take them as an argument of `New`, as an interface that the application implements. Redirects takes the posts' resource and a `PostLinks`, and stores the posts' keys in `post_id`.

The module's tests have no application to implement these interfaces, so they declare users of their own, which [Test the module](#test-the-crate) shows. [The plugin directory's check](#check-a-plugin-that-needs-the-applications-types) signs in a user that the module exports.

## Ship the plugin's tables

With `--migration` the plugin's `Install` adds the migrations, as [Laravel for Go packages](https://laravel.com/go/docs/0.x/packages#migrations) describe. The application's `migrate` command runs the combined migrations in the order of their names.

For `Announcement`, create the table with an ID, title and timestamps. List each migration in `All` under its timestamped name.

::include[../../../go/examples/shop/docs/plugins/publish/announcements/migrations/migrations.go#plugins/publish/8]{meta='title="go/migrations/migrations.go"'}

Let the application select its driver: the module imports none outside its tests. Use the schema builder for portable definitions and branch on `db.From(ctx).Dialect()` for engine differences. For example, Redirects uses `utf8mb4_bin` on MySQL and MariaDB to distinguish `/Rust` and `/rust`.

The plugin can store an application key without knowing its table. An application that wants a foreign key adds a later migration. This one links `redirects.post_id` to `posts.id` and deletes the matching redirects when a post is deleted.

::include[../../../go/examples/shop/docs/plugins/publish/redirects/migrations.go#plugins/publish/10]{meta='title="database/migrations/migrations.go"'}

Document the optional constraint for consumers. Test it against a fixture table in the plugin's tests, as Redirects does.

## Read the plugin's settings [#discover-the-plugins-settings]

`Install` reads each setting from `app.Env()`, the process's variables and `.env`, and keeps the result with `app.Services`. A required setting that is missing, or a value that the plugin can't run with, is `Install`'s error, which stops startup with the panel's and the plugin's names. A handler, a hook or a job reads the settings with `laravel.ServicesOf[*Config](ctx)`.

`Install` runs once across all panels, with the value of the first panel that lists the plugin. Add migrations, listeners, commands and jobs there. What differs between panels belongs on the plugin's value, through its setters. See [Installation](reference.md#installation) for what the panel does with it.

## Package the browser assets

`ui/` is the one source of the frontend. `npm run build` copies its output into `go/dist/` and the props schemas into `go/resources/js/`, and the `ui` workflow fails when a copy differs from what `ui/` builds. Edit the sources, run the build and commit both.

With `--element`, implement [the custom element](../../shared/custom-elements.md) in plain JavaScript, which needs no bundler. Register `MaintenanceBannerNotice`. Include `maintenance-banner.js`, its relative imports and `maintenance-banner.css` under `ui/src/`. Every renderer can load that module.

For renderer components, the generator uses the renderer's `extensions.vite.config` template for `ui/vite.config.ts`. Follow the printed dependency commands. `npm run build` bundles `ui/src/maintenance-banner.ts` into `ui/dist/` and copies every emitted chunk. Keep the [import map dependencies](../../shared/asset-module-contract.md) external. `npm run watch -- --outDir ../go/dist` bundles into the module on each change.

The generated module names its renderer by ID, as `halogen.RendererID("react")`, and only the tests import the renderer's package. An application on another renderer installs the plugin without linking it. Offer custom elements beside it, and [that application's panel](../extending/asset-modules.md#targets) loads those.

Keep `package.json` private when the module supplies everything. Publish to npm if applications import your frontend code directly. Declare compatible core and renderer peer dependencies and release the package alongside the module.

With both editions, `npm run build` copies the same files into each. Keep IDs, settings, component names and schema versions aligned.

## Style the plugin's elements

Compile the plugin's CSS independently of the application. `@halogenhq/core/plugin.css` provides utilities such as `bg-inset`, `text-muted-foreground` and `p-section`. Point Tailwind at the element files.

```css {title="ui/css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../src/*.js';
```

Build the file named by `Stylesheets` in the banner module beside the elements, then copy them.

```shell
cd ui
npx @tailwindcss/cli -i css/maintenance-banner.css -o src/maintenance-banner.css --minify
npm run build
```

Put the first command in front of the `build` script in `ui/package.json`, so CI builds the stylesheet before it compares the copies.

The `styles` job of the `ui` workflow refuses a literal color in a rule, so the panel's colors and its dark mode reach the plugin's parts. Read a [token](../../shared/design-tokens.md) with `var()`, mix tokens with `color-mix()`, or put your own color in a custom property that has a value for each mode.

The output includes the utilities your files use and reads the panel's token values for each mode and density. The panel and theme utilities take priority over the plugin's layer. See [Styling a plugin](../extending/asset-modules.md#styling-a-plugin).

## Ship the bundle in the module [#ship-the-bundle-in-the-crate]

Commit the copies in the plugin repository. The Go module proxy serves the files that git tracks under `go/` at the release's tag, and an application builds nothing, so a file that isn't committed, or that `.gitignore` leaves out, never reaches it. Check the list for source, `dist/`, `resources/` and, for a plugin with tables, `migrations/`.

```shell
git ls-files go
```

## Build the module on its own [#build-the-crate-on-its-own]

The generated `go.mod` requires the Halogen version that generated it, and `go mod tidy` adds Laravel for Go at the version that Halogen requires. Commit `go.sum` with `go.mod`, and keep both as `go mod tidy` writes them, which the `lint` job checks. A `replace` directive applies to your own builds alone, so an application never sees it.

The module imports no database driver, which the application normally supplies in `laravel.Options.Drivers`. The generated tests list SQLite's and PostgreSQL's drivers, and MySQL's with `--migration`. They run on SQLite in memory unless `DATABASE_URL` names another database.

```shell
go mod tidy
go vet ./...
go test ./...
```

### Build on Halogen between two releases

A plugin that needs what Halogen's `main` branch holds before its next release requires a commit of that branch. In `go/`, take the latest one:

```shell
cd go
go get halogenhq.dev/halogen@main
go mod tidy
```

Go writes the commit as a pseudo-version, with its time and its hash. Before Halogen's first tag it starts `v0.0.0-`, and after a release such as `v0.5.0` it starts `v0.5.1-0.`, above that release.

```text {title="go/go.mod"}
module github.com/acme/halogen-maintenance-banner/go

go 1.27

require halogenhq.dev/halogen v0.0.0-20261216213021-4bf327af4907
```

An application builds one Halogen, the highest version that it or any of its plugins requires. One on a later commit builds your plugin against that commit. One on an earlier commit moves up to yours when it installs the plugin. So keep the requirement at the oldest commit that has what you use, and raise it with a release of your own, tested on the commit that you raise it to. Once the release that you build on is out, require it, and follow its tags from there.

## Test the module [#test-the-crate]

Test the module with `halogentest`.

- Run `halogentest.AssertPluginConforms(t, panel, id, schemas)` for each supported renderer, with each value of the plugin that your README shows. It boots the panel, checks the schema version and validates the schemas of the plugin's resources and render hooks.
- Pass `os.DirFS("resources/js/halogen")` as `schemas` to check fixed props against `<name>.schema.json`. A mismatch names the component, its owner and the failed rule.
- Build the panel yourself for another panel ID, tenancy or a required application resource. The check takes the panel as you configured it.
- Use `laraveltest.New` with `laravel.Options` to run feature tests without an application. The panel installs the plugin, and `laraveltest.RefreshDatabase` migrates its tables.

`AssertPluginConforms` runs no `Install`. Test a configured banner message too, with `laraveltest.Env`. Its empty default hides the banner. For computed `PropsFunc` values, `halogentest.AssertRenderHookProps` reads and checks them in a request.

Declare a user type in the tests with an `ID` field, the three methods of `auth.Authenticatable` and those of the plugin's interface, with the abilities that each test needs. See [Test a plugin module](../testing/extensions.md#test-a-plugin-crate).

Run `npm test` in `ui/` for `tests/elements.test.ts`. It uses `runPluginElements` from `@halogenhq/conformance/plugin` to check the [element contract](../../shared/frontend-conformance.md).

## Check each change in CI

The generated workflows run on pull requests and pushes to `main`. `go.yml` and `compatibility.yml` run each week as well.

| Workflow | Job | Checks |
|---|---|---|
| `go.yml` | `lint` | Formatting, `go.mod` and `go.sum` as `go mod tidy` writes them, `go vet`, golangci-lint and the Go vulnerability database with `govulncheck` |
| | `test` | Feature and conformance tests across the database matrix |
| `ui.yml` | `build` | Element tests, and each edition's copies, as git tracks them, against what `ui/` builds |
| | `styles` | Stylesheets without a literal color, by `stylelint.config.mjs` |
| `zizmor.yml` | `zizmor` | Workflow permissions and injection risks |

The matrix runs SQLite in memory and a service container for PostgreSQL 19. With migrations it adds MySQL 9.7 and MariaDB 12.3, and each job selects its own image and `DATABASE_URL`. The workflows pin actions by commit and Dependabot proposes updates.

`compatibility.yml` calls [the plugin directory's own check](https://github.com/halogenhq/plugins#check-a-plugin-in-its-own-ci), apart from the other workflows, whose results it leaves alone. The check takes the Halogen version that `go.mod` requires, and each later release that is compatible and not retracted, with the Laravel for Go that the release requires and the newest patch of that minor. For each pair it builds an application with the plugin once. Then, on SQLite, PostgreSQL 19, MySQL 9.7 and MariaDB 12.3 in turn, it runs the plugin's migrations and the conformance check on each renderer, and opens the panel's home. While Halogen has no release, that is the required version alone, so a change on its `main` branch shows once you raise the requirement.

Once the plugin is listed, the directory runs the same check each night on its latest release, and again each week on what passed. The listing's page shows each result with a link to its run, so a failure in your own CI shows before it reaches your listing.

### Check a plugin that needs the application's types

The check's application signs in a user of its own and has the plugin's tables, with no model or resource of a host. Its user has the three methods of `auth.Authenticatable`, so a plugin that asks nothing more names its constructor alone, as `maintenancebanner.New`.

A plugin whose interface asks more of the user exports a type that implements it, with every ability that the check opens and an `ID` field, by which the panel's queued work keeps the user.

::include[../../../go/examples/shop/docs/plugins/publish/announcements/plugin.go#plugins/publish/directory-check]{meta='title="go/plugin.go"'}

Name that type in brackets after the constructor. The check signs in its zero value, so `AuthIdentifier` returns a fixed key.

```yaml {title=".github/workflows/compatibility.yml"}
with:
  edition: go
  package: github.com/acme/halogen-announcements/go
  plugin: announcements.New[announcements.CheckUser]
```

Run your conformance test over it too, as `halogentest.AssertPluginConforms` over a panel of `announcements.New[announcements.CheckUser]()`, so a missing method or a change that breaks the check fails your own tests first.

The check calls the constructor without arguments. A plugin whose `New` takes the application's resource exports a second constructor, which passes a resource of the module's own. Redirects would name `redirects.NewCheck[redirects.CheckUser]`. If such a plugin asks nothing of the user, leave the brackets out.

The check's database has no table but the plugin's, so let that resource answer the plugin with fixed values. Give every setting a default as well, since the check sets none. The directory's guide has [a second constructor](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#check-a-plugin-that-needs-the-hosts-types).

## Publish

Document installation, panel setters, environment variables and the versions that you tested in the module's README. List editions and renderers. Include any required user interface and application-owned foreign key migration. See [Install and configure a plugin](install.md) for what consumers need.

A Go module has no registry to upload to: its version is a tag. Tag the plugin's version, which releases every edition:

```shell
git tag v0.1.0
git push origin v0.1.0
```

The `check` job of `release.yml` stops the release unless `CHANGELOG.md` has a section of the version and every package builds. The `go` job then tags the module `go/v0.1.0` on the same commit, since the module lives in `go/`, and asks the Go module proxy for it. It needs no token of yours. pkg.go.dev then lists the version. In a plugin of both editions, the `rust` job publishes the crate to crates.io.

The jobs of the editions don't wait for each other. When one fails after `check`, run it again, so the editions stay at one version.

The release can require Halogen's pseudo-version, and an application installs it with `go get github.com/acme/halogen-maintenance-banner/go`. The proxy keeps a version once it has served it, so fix a bad release with a higher version and a `retract` directive in its `go.mod`, and never move a tag.

From v2, Go wants the major version in the module path, such as `github.com/acme/halogen-maintenance-banner/go/v2`.

If you ship an npm package, publish it from the same workflow with `npm publish --provenance` and `id-token: write`.

## Publish a security advisory

Take reports privately, through the repository's security advisories, as the generated README asks. Publish the advisory once a release has the fix, so an application can act on it the same day.

| Where | When | Who reads it |
|---|---|---|
| The plugin directory's `advisories.toml`, by a pull request or an issue on `halogenhq/plugins` | Always | [`halogen:doctor --advisories`](../deployment/doctor.md#check-the-plugins-for-advisories), and the plugin's listing |
| The [Go vulnerability database](https://go.dev/doc/security/vuln/), by an [issue](https://github.com/golang/vulndb/issues/new/choose) | The module is public | `govulncheck` and pkg.go.dev |

An entry names the plugin's ID, the versions that it affects and the first one with the fix. Leave `fixed` out while no release has one.

```toml {title="advisories.toml"}
[[advisory]]
id = "HALOGEN-2026-0001"
plugin = "maintenance-banner"
summary = "The banner renders its message as HTML"
severity = "high"
url = "https://github.com/acme/halogen-maintenance-banner/security/advisories"
editions = ["go"]
affected = [{ introduced = "0.1.0", fixed = "0.1.3" }]
```

`severity` is `low`, `medium`, `high` or `critical`, and the summary is one sentence without its full stop. Without `editions`, the advisory covers the packages of both. Versions are semantic ones without a leading `v`, and `introduced` is left out when every earlier version is affected.

The doctor compares them with the version of the plugin's module in the binary, so a module that a `replace` directive points at a directory matches nothing.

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

Versions, licenses, stars and importers come from pkg.go.dev, the Go module proxy and GitHub. Open the pull request from the GitHub account that owns the module's repository. For an organization's repository, its `CODEOWNERS` on the default branch names your account for `*` or for `/go/`.

The directory learns how to build the plugin from `.github/workflows/compatibility.yml`, on the default branch of the repository that the module proxy fetched the module from. It checks the module's latest release with the `plugin` and `renderers` of the call whose `package` is your module's path. Without that workflow the check fails, so keep the generated one. A paid module that isn't public skips the check, and its page says that it wasn't checked.

The listing's page shows the README in the module's zip, the changelog at the release's commit, the result of each Halogen release on each engine, and the numbers with the day they were read. The maintainer reviews the listing before merging it, and doesn't review the plugin's code. Review the code, routes and dependencies yourself before installing a plugin.

## Port a Filament plugin

Keep the panel-specific decisions on the plugin value. Move what the package registers into `Install` and give each browser component a typed props contract.

| Filament | Halogen |
|---|---|
| `Filament\Contracts\Plugin`, `getId()` and `register` | `halogen.Plugin[U]` with `ID` and `Register` |
| `boot` | `halogen.PluginBooter`'s `Boot` |
| `make()` and fluent setters | `New[U]()` and setters that return the plugin, passed to `Plugins` |
| `BlogPlugin::get()` | `halogen.PluginOf[*blog.Plugin[models.User]](ctx)` |
| `configurePackage` and `hasMigration` | `Install` and `--migration` |
| `FilamentAsset::register` and `AlpineComponent::make` | Embed an asset module with custom elements or renderer components. |
| `Css::make` | Compile `@halogenhq/core/plugin.css` and list the result in `Stylesheets`. |
| `PanelsRenderHook::SIDEBAR_NAV_END` | `NewRenderHook(schema.RenderHookSidebarNavEnd, component)` in `RenderHooks` |
| `viteTheme` | `ThemePreset` with a [theme module](../extending/themes.md), which embeds its compiled CSS. |
| `configure.php` | `make:halogen-plugin --module` |
| Plugin directory | Submit the package listing to Halogen's plugin directory. |

For a Blade view, write a custom element or renderer component. Describe its props with a Go struct and a JSON Schema. The panel checks the module manifest before the first request.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
