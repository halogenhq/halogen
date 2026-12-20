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

Package a [working plugin](build.md) as a Go module that another application installs with `go get` and one registration per panel. The module carries its browser files, settings and migrations. What it needs from the application's user or resources, it asks for with interfaces.

The plugin's module is released by its own tags. Halogen's module [carries no release tag](../getting-started/compatibility.md#one-version-for-every-piece) until Halogen 0.5.0, so a plugin requires [a commit of it](#build-the-crate-on-its-own).

## Generate the module [#generate-the-crate]

Generate a maintenance banner with a custom element. `--repository` is required, since the module's path is the repository's `go/` directory:

```shell
laravel make:halogen-plugin MaintenanceBanner --module --element --repository https://github.com/acme/halogen-maintenance-banner
```

The command writes a repository in `packages/halogen-maintenance-banner`, with the module in `go/`:

| Path | Purpose |
|---|---|
| `go/go.mod` | The module's path, the Go version, and the version of Halogen that generated it |
| `go/plugin.go` | The plugin, its settings, its installation and its embedded bundle |
| `go/plugin_test.go` | The conformance test, and feature tests on an application of their own |
| `go/dist/`, `go/resources/js/` | Copies of what `ui/` builds: the files that the module embeds and the props schemas |
| `go/README.md` | Installation, settings and compatibility, for pkg.go.dev |
| `ui/` | The frontend: the sources in `src/`, the props schemas in `resources/`, the element cases in `tests/`, and a private `package.json` with the build and test scripts |
| `README.md`, `CHANGELOG.md`, `LICENSE` | The table of languages and their packages, the release history and the MIT license |
| `stylelint.config.mjs` | The rule that refuses a literal color |
| `.github/` | The checks of each part, the directory's compatibility check, the release workflow and Dependabot's updates |

For a plugin that stores records, add `--migration`. This command generates a separate Link Checker plugin:

```shell
laravel make:halogen-plugin LinkChecker --module --element --migration --repository https://github.com/acme/halogen-link-checker
```

| Path | Addition |
|---|---|
| `go/migrations/<timestamp>_create_link_checker_table.go` | The table, with a binary collation for its name on MySQL and MariaDB |
| `go/migrations/migrations.go` | `All`, the list of the plugin's migrations |
| `go/plugin.go` | The migrations, added in `Install` |
| `go/plugin_test.go` | MySQL's driver beside SQLite's and PostgreSQL's |
| `.github/workflows/go.yml` | Tests on SQLite, PostgreSQL, MySQL and MariaDB |

The command prints what it leaves to you:

- Run `go mod tidy` in `go/`.
- With `--element`, install the element cases' packages in `ui/` and run `npm test`.
- To try the plugin in your application, run the printed `go mod edit -replace` and `go mod tidy`, then list `maintenancebanner.New[models.User]()` in the panel's `Plugins`.

The generated workflows run once the directory is a repository of its own. The [plugin template](https://github.com/halogenhq/plugin-template) holds what the command writes in Rust and Go for a plugin named Example, with its workflows at work. Start your own plugin with the command, which writes your names in place of Example's.

A theme and an icon set are packages of the same kind. `make:halogen-theme --module` writes a [theme module](../extending/themes.md#write-a-theme-crate), and `make:halogen-icon-set` an [icon set](../panels/icons.md#publish-a-set), each with the same workflows. You publish and list them as this page shows.

## Lay out the module [#lay-out-the-crate]

`make:halogen-plugin` writes the same layout in a Laravel Rust application, with the crate in `rust/`. A plugin for several languages is one repository with one frontend:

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

To add the Rust crate, generate the plugin under the same name in a Laravel Rust application and lay its files over yours. Add `rust/` and `.github/workflows/rust.yml` as they are. The README, `ui/package.json`, `dependabot.yml`, `compatibility.yml` and `release.yml` each name every language, so copy Rust's lines into yours. Both generators write every other file the same.

An application downloads the module in `go/` and the repository's license, and nothing of `ui/`. Keep [migrations](#ship-the-plugins-tables) in `go/` and [stylesheet sources](#style-the-plugins-elements) in `ui/`. The [Redirects plugin](https://github.com/halogenhq/halogen/blob/main/go/examples/demo/plugins/redirects/README.md) is a plugin module with a model of its own, inside Halogen's repository.

## Name the module [#name-the-crate]

Name a community plugin `<vendor>-halogen-<name>`. With `--vendor acme`, the generator names it `acme-halogen-maintenance-banner`. Keep the shorter `halogen-<name>` for a specific name that implies no official ownership. An official module's path is under `github.com/halogenhq/` or `halogenhq.dev/`.

The plugin's `ID` and its embedded namespace are the name without a leading `halogen-`: `maintenance-banner` and `acme-halogen-maintenance-banner` for the two names above. Each gets its own path under `/vendor/`. The Go package is the plugin's name in one lowercase word, `maintenancebanner`.

## Version the module and its bundle [#version-the-crate-and-its-bundle]

Follow Semantic Versioning and record each release in `CHANGELOG.md`. The plugin's package in every language has the same version. Keep `ID` stable. `halogen:doctor` reads the installed release from the build information that Go records in the binary, so the plugin declares no version of its own.

The browser files implement one schema version. Return that integer from `Schema` and give it to each module's `Schema`, and the boot refuses a module that names another. A mismatch with the application's Halogen stops the start:

```text
the maintenance-banner plugin (*maintenancebanner.Plugin[shop/models.User]) was built for schema version 1, but this Halogen's is version 2: update it to a release built for version 2
```

Rebuilding the module leaves the prebuilt JavaScript as it is. Rebuild and verify the browser files before you change their schema version.

Stay below `v1.0.0` while your module requires an untagged Halogen, whose public API may change in any commit. Say in the module's README which Halogen version each of your releases was tested on, as `go list -m halogenhq.dev/halogen` prints it:

```md {title="go/README.md"}
| github.com/acme/halogen-maintenance-banner/go | halogenhq.dev/halogen |
|---|---|
| v0.1.0 | v0.0.0-20261216213021-4bf327af4907 |
```

## Make it a plugin of any panel

The banner works in any panel whose user implements `auth.Authenticatable`, which every panel's user does. Give `Plugin` and `New` that type parameter, and embed `dist` with `//go:embed`.

::include[../../../go/examples/shop/docs/plugins/publish/banner/plugin.go#plugins/publish/6]{meta='title="go/plugin.go"'}

`Install` reads `MAINTENANCE_BANNER_MESSAGE` once for the application. `Register` runs before it, so the hook reads the message at request time, with `laravel.ServicesOf`. While the message is empty, `VisibleFor` hides the banner from every user, and the page loads the module's entry without its element.

`MaintenanceBannerNotice` names the component in the render hook, in the module's `Components` and in the JavaScript registration. The boot checks that a module lists each component that the plugin renders.

Settings that weaken a panel belong to its host. A plugin that calls `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock` or `ContentSecurityPolicyReportOnly` fails the boot. If yours needs [one of them](reference.md#settings-that-only-the-host-sets), say in the README which call the host adds and what it gives up.

## Make it generic over the application's user

A plugin that owns a resource may need an ability that only the application's user can answer. Put it on an interface that embeds `auth.Authenticatable`. The Announcements module defines `User`, its own `Announcement` model and a policy of generic functions:

::include[../../../go/examples/shop/docs/plugins/publish/announcements/plugin.go#plugins/publish/7]{meta='title="go/plugin.go"'}

`ViewAny` lets the whole team list announcements, and `CanPublishAnnouncements` decides creation, updates and deletion. The resource requires a title and searches it. `Install` adds the migrations, and `Register` adds the resource.

The application gives its `User` the method and lists `announcements.New[models.User]()`. The compiler refuses the panel until the method exists. Pages, relation managers and render hooks take the same type parameter, through `halogen.For[U]()`.

For the application's own records, take them as arguments of `New`, as interfaces that the application implements. Redirects takes the posts' resource and a `PostLinks`, and stores the posts' keys in `post_id`.

The module's tests have no application to implement these interfaces, so they declare users of their own, as [Test the module](#test-the-crate) shows. [The plugin directory's check](#check-a-plugin-that-needs-the-applications-types) signs in a user that the module exports.

## Ship the plugin's tables

With `--migration`, the plugin's `Install` adds its migrations, as [Laravel Go's packages guide](https://laravel.com/go/docs/0.x/packages#migrations) describes. The application's `migrate` runs them with its own, in the order of their names.

The `Announcement` table holds an ID, a title and timestamps. List each migration in `All` under its timestamped name:

::include[../../../go/examples/shop/docs/plugins/publish/announcements/migrations/migrations.go#plugins/publish/8]{meta='title="go/migrations/migrations.go"'}

Leave the driver to the application: the module imports none outside its tests. Write portable definitions with the schema builder, and branch on `db.From(ctx).Dialect()` where engines differ: Redirects stores its paths in `utf8mb4_bin` on MySQL and MariaDB, so `/Rust` and `/rust` stay two paths.

The plugin can store a key of the application's without knowing its table. An application that wants a foreign key adds a migration of its own. This one links `redirects.post_id` to `posts.id` and deletes a post's redirects with the post:

::include[../../../go/examples/shop/docs/plugins/publish/redirects/migrations.go#plugins/publish/10]{meta='title="database/migrations/migrations.go"'}

Document the optional constraint in the README, and test it against a fixture table in the plugin's tests, as Redirects does.

## Read the plugin's settings [#discover-the-plugins-settings]

`Install` reads each setting from `app.Env()`, the process's environment and `.env`, and keeps the result with `app.Services`. A handler, a hook or a job reads the settings with `laravel.ServicesOf[*Config](ctx)`, which the generated `ConfigOf(ctx)` wraps. A required setting that is missing, or a value that the plugin can't run with, is `Install`'s error, which stops the start with the panel's and the plugin's names.

`Install` runs once for the application, with the value of the first panel that lists the plugin. Add migrations, listeners, commands and jobs there. What differs between panels belongs on the plugin's value, through its setters. [Installation](reference.md#installation) says what the panel does with it.

## Package the browser assets

`ui/` is the frontend's one source. `npm run build` copies the built files into `go/dist/` and the props schemas into `go/resources/js/`. The `ui` workflow fails when a copy differs from what `ui/` builds, so edit the sources, run the build and commit both.

With `--element`, write [the custom element](../../shared/custom-elements.md) in plain JavaScript, which needs no bundler, and register `MaintenanceBannerNotice`. Keep `maintenance-banner.js`, the files it imports and `maintenance-banner.css` in `ui/src/`, which the build copies as they are. Every renderer loads that module.

For a renderer's components, the generator writes `ui/vite.config.ts` from the renderer's `extensions.vite.config` template and prints the packages to install. `npm run build` bundles `ui/src/maintenance-banner.ts` into `ui/dist/` and copies every emitted chunk. Keep the [import map's dependencies](../../shared/asset-module-contract.md) external. `npm run watch -- --outDir ../go/dist` bundles into the module on each change.

The generated module names its renderer by ID, as `halogen.RendererID("react")`, and only the tests import the renderer's package. An application on another renderer installs the plugin without linking it. Ship custom elements beside the renderer's module, and [that application's panel](../extending/asset-modules.md#targets) loads them instead.

Keep `ui/package.json` private when the module carries everything. Publish an npm package only for applications that import your frontend code, with core and the renderer as peer dependencies, released with the module.

In a plugin for several languages, `npm run build` copies the same files into each language's directory. Keep IDs, settings, component names and schema versions the same.

## Style the plugin's elements

Compile the plugin's CSS on its own. `@halogenhq/core/plugin.css` gives the panel's utilities, such as `bg-inset`, `text-muted-foreground` and `p-section`. Point Tailwind at the element files:

```css {title="ui/css/maintenance-banner.css"}
@import '@halogenhq/core/plugin.css';
@source '../src/*.js';
```

Build the stylesheet that the banner's module lists in `Stylesheets` beside the elements, then copy them into the module:

```shell
cd ui
npx @tailwindcss/cli -i css/maintenance-banner.css -o src/maintenance-banner.css --minify
npm run build
```

Put the first command at the start of the `build` script in `ui/package.json`, so CI builds the stylesheet before it compares the copies.

The `styles` job of the `ui` workflow refuses a literal color, so the panel's colors and its dark mode reach the plugin's parts. Read a [token](../../shared/design-tokens.md) with `var()`, mix tokens with `color-mix()`, or set your own color as a custom property with a value for each mode.

The output holds the utilities that your files use, and reads the panel's token values for each mode and density. The panel's and the theme's utilities take priority over the plugin's layer. See [Styling a plugin](../extending/asset-modules.md#styling-a-plugin).

## Ship the bundle in the module [#ship-the-bundle-in-the-crate]

Commit the copies in the plugin's repository. The Go module proxy serves the files that git tracks under `go/` at the release's tag, and an application builds nothing of the frontend, so a file that isn't committed, or that `.gitignore` leaves out, never reaches it. Check that the list holds the sources, `dist/`, `resources/`, and `migrations/` for a plugin with tables:

```shell
git ls-files go
```

## Build the module on its own [#build-the-crate-on-its-own]

The generated `go.mod` requires the Halogen version that the generating application built with, and `go mod tidy` adds Laravel Go at the version that Halogen requires. When the application points Halogen at a directory with a `replace` directive, Go records no version, so `go.mod` requires none until `go mod tidy` resolves one. Commit `go.sum` with `go.mod`, and keep both as `go mod tidy` writes them, which the `lint` job checks. A `replace` directive applies to your own builds alone, so an application never sees it.

The module imports no database driver: the application lists one in `laravel.Options.Drivers`. The generated tests list SQLite's and PostgreSQL's drivers, and MySQL's with `--migration`. They run on SQLite in memory unless `DATABASE_URL` names another database:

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

Go writes the commit as a pseudo-version, with its time and its hash. Before Halogen's first tag, it starts `v0.0.0-`. After a release such as `v0.5.0`, it starts `v0.5.1-0.`, above that release.

```text {title="go/go.mod"}
module github.com/acme/halogen-maintenance-banner/go

go 1.27

require halogenhq.dev/halogen v0.0.0-20261216213021-4bf327af4907
```

An application builds one Halogen, the highest version that it or any of its plugins requires. An application on a later commit builds your plugin against that commit, and one on an earlier commit moves up to yours when it installs the plugin. Keep the requirement at the oldest commit that has what you use, and raise it in a release of your own, tested on the commit that you raise it to. Once the release that you build on is out, require it and follow its tags.

## Test the module [#test-the-crate]

Test the module with `halogentest`:

- `halogentest.AssertPluginConforms(t, panel, id, schemas)` boots the panel, as `AssertPanelBoots` does, checks the plugin's schema version, and validates its resources' and render hooks' schemas against the contract. Run it for each renderer that you support, with each value of the plugin that your README shows.
- With `os.DirFS("resources/js/halogen")` as `schemas`, it checks the props that each component receives once against its `<name>.schema.json`, and fails on such a component without one. A mismatch names the component, its owner and the rule.
- For another panel ID, tenants or a resource that the plugin requires, build the panel in the test, and the check takes it as you configured it.
- `laraveltest.New` with `laravel.Options` gives the feature tests an application of their own, whose panel installs the plugin, and `laraveltest.RefreshDatabase` migrates its tables. The generated tests check that the panel serves the plugin's module and that `Install` kept the settings.
- A panel with a queued action shows `DatabaseNotifications(halogentest.FixtureNotifications())`, the test kit's own, whose table `halogentest.FixtureMigrations` creates. See [Test a plugin module](../testing/extensions.md#test-a-plugin-crate).

`AssertPluginConforms` runs no `Install`. Test a configured message with `laraveltest.Env`, since the empty default hides the banner. For props that `PropsFunc` computes on each visit, `halogentest.AssertRenderHookProps` reloads them in a request and checks them against the component's schema.

Declare a user type in the tests with an `ID` field, the three methods of `auth.Authenticatable` and those of the plugin's interface, with the abilities that each test needs: an editor who may and a reader who may not, whose denials are tests too.

`npm test` in `ui/` runs `tests/elements.test.ts`, whose `runPluginElements` from `@halogenhq/conformance/plugin` checks the elements against the [element contract](../../shared/frontend-conformance.md).

## Check each change in CI

The generated workflows run on pull requests and on pushes to `main`. `go.yml` and `compatibility.yml` also run each Monday, so an advisory published since your last change fails a run.

| Workflow | Job | Checks |
|---|---|---|
| `go.yml` | `lint` | Formatting, `go.mod` and `go.sum` as `go mod tidy` writes them, `go vet`, golangci-lint, and the Go vulnerability database's advisories with `govulncheck` |
| | `test` | The feature and conformance tests on each engine of the matrix |
| `ui.yml` | `build` | The element tests, and each language's copies, as git tracks them, against what `ui/` builds |
| | `styles` | Stylesheets without a literal color, by `stylelint.config.mjs` |
| `zizmor.yml` | `zizmor` | The workflows' permissions and injection risks |

The `test` job runs on SQLite in memory and on a PostgreSQL 19 service. With `--migration`, it adds MySQL 9.7 and MariaDB 12.3, each leg with its own image and `DATABASE_URL`. The workflows pin each action by commit, and Dependabot proposes each update once its release is a week old.

`compatibility.yml` calls [the plugin directory's own check](https://github.com/halogenhq/plugins#check-a-plugin-in-its-own-ci), apart from the other workflows, whose results it leaves alone. The check takes the Halogen version that `go.mod` requires and each later release that is compatible with it, with the Laravel Go that the release requires and the newest patch of that minor. For each pair, it builds an application with the plugin once. Then, on SQLite, PostgreSQL 19, MySQL 9.7 and MariaDB 12.3 in turn, it runs the plugin's migrations and the conformance check on each renderer, and opens the panel's first page. While Halogen has no release, it checks the required commit alone, so a change on Halogen's `main` branch reaches the check once you raise the requirement.

Once the plugin is listed, the directory runs the same check each night on every combination of its latest release that hasn't run, and runs each one again after a week. The listing's page shows each result with a link to its run, so your own CI shows a failure before your listing does.

### Check a plugin that needs the application's types

The check's application signs in a user of its own and has the plugin's tables and the test kit's notifications, with no model or resource of a host. Its user has the three methods of `auth.Authenticatable`, so a plugin that asks nothing more names its constructor alone, as `maintenancebanner.New`.

A plugin whose interface asks more of the user exports a type that implements it, with every ability that the check opens and an `ID` field, by which the panel's queued work keeps the user:

::include[../../../go/examples/shop/docs/plugins/publish/announcements/plugin.go#plugins/publish/directory-check]{meta='title="go/plugin.go"'}

Name that type in brackets after the constructor. The check signs in its zero value, so `AuthIdentifier` returns a fixed key:

```yaml {title=".github/workflows/compatibility.yml"}
with:
  language: go
  package: github.com/acme/halogen-announcements/go
  plugin: announcements.New[announcements.CheckUser]
```

Run your conformance test over it too, as `halogentest.AssertPluginConforms` over a panel of `announcements.New[announcements.CheckUser]()`, so a missing method or a change that breaks the check fails your own tests first.

The check calls the constructor without arguments. A plugin whose `New` takes the application's resource exports a second constructor that passes a resource of the module's own, as Redirects would with `redirects.NewCheck[redirects.CheckUser]`. If such a plugin asks nothing of the user, leave the brackets out. The check's database holds the plugin's tables and the test kit's notifications alone, so that resource answers the plugin with fixed values. Give every setting a default, since the check sets none. The directory's guide has [a second constructor](https://github.com/halogenhq/plugins/blob/main/CONTRIBUTING.md#check-a-plugin-that-needs-the-hosts-types).

## Publish

Document the installation, the panel's setters, the environment variables and the Halogen versions that you tested in the module's README. List the languages and renderers, and any user interface or foreign key migration that the application adds. [Install and configure a plugin](install.md) is what the application's developer reads.

A Go module has no registry to upload to: its version is a tag. Tag each version of the plugin:

```shell
git tag v0.1.0
git push origin v0.1.0
```

One tag releases the package of every language. The `check` job of `release.yml` stops the release unless `CHANGELOG.md` has a section of the version and every package builds. The `go` job then tags the module `go/v0.1.0` on the same commit, since the module lives in `go/`, and asks the Go module proxy for the version, which lists it on pkg.go.dev. It takes the workflow's own token, and needs none of yours. In a plugin with a Rust crate, the `rust` job publishes the crate to crates.io.

The languages' jobs don't wait for each other. When one fails after `check`, run it again, so every package stays at one version.

A release may require Halogen's pseudo-version, and an application installs it with `go get github.com/acme/halogen-maintenance-banner/go`. The proxy keeps a version once it has served it, so never move a tag: fix a bad release with a higher version whose `go.mod` retracts the bad one. From v2, the module's path holds the major version, as `github.com/acme/halogen-maintenance-banner/go/v2`.

If you ship an npm package, publish it from the same workflow, with `npm publish --provenance` and `id-token: write`.

## Publish a security advisory

Take reports privately, through the repository's security advisories, as the generated README asks. Publish the advisory once a release has the fix, so an application can act on it the same day.

| Where | When | Who reads it |
|---|---|---|
| The plugin directory's `advisories.toml`, by a pull request or an issue on `halogenhq/plugins` | Always | [`halogen:doctor --advisories`](../deployment/doctor.md#check-the-plugins-for-advisories) and the plugin's listing |
| The [Go vulnerability database](https://go.dev/doc/security/vuln/), by an [issue](https://github.com/golang/vulndb/issues/new/choose) | The module is public | `govulncheck` and pkg.go.dev |

An entry names the plugin's ID, the versions that it affects and the first one with the fix. Leave `fixed` out while no release has one:

```toml {title="advisories.toml"}
[[advisory]]
id = "HALOGEN-2026-0001"
plugin = "maintenance-banner"
summary = "The banner renders its message as HTML"
severity = "high"
url = "https://github.com/acme/halogen-maintenance-banner/security/advisories"
languages = ["go"]
affected = [{ introduced = "0.1.0", fixed = "0.1.3" }]
```

`severity` is `low`, `medium`, `high` or `critical`, and `summary` is one sentence without its full stop. Without `languages`, the advisory covers every language's packages. A version has no leading `v`, and a range without `introduced` covers every earlier version.

The doctor compares the ranges with the version of the plugin's module in the binary, so a module that a `replace` directive points at a directory matches no advisory.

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

Versions, licenses, stars and importers come from pkg.go.dev, the Go module proxy and GitHub. Open the pull request from the GitHub account that owns the module's repository. For an organization's repository, its `CODEOWNERS` on the default branch names your account, not a team, for `*` or for the module's directory, `/go/`.

The directory builds the plugin as the `.github/workflows/compatibility.yml` on the default branch of the repository that the module proxy fetched the latest release from. It checks that release with the `plugin` and `renderers` of the job whose `package` is your module's path, so keep the generated workflow: without it, the check fails. A theme's and an icon set's job carries its `mode`, which the generators write. A paid module that isn't public skips the check, and its page says so.

The listing's page shows the README in the module's zip, the changelog at the release's commit, each Halogen release's result on each engine, and the numbers with the day they were read. The maintainer reviews the listing before merging it, and doesn't review the plugin's code. Review a plugin's code, routes and dependencies yourself before you install it.

## Port a Filament plugin

Keep the decisions that differ between panels on the plugin's value. Move what the package registers into `Install`, and give each browser component a typed props contract.

| Filament | Halogen |
|---|---|
| `Filament\Contracts\Plugin`, `getId()` and `register` | `halogen.Plugin[U]`, with `ID` and `Register` |
| `boot` | `halogen.PluginBooter`'s `Boot` |
| `make()` and fluent setters | `New[U]()` and setters that return the plugin, passed to `Plugins` |
| `BlogPlugin::get()` | `halogen.PluginOf[*blog.Plugin[models.User]](ctx)` |
| `configurePackage` and `hasMigration` | `Install`, and `--migration` |
| `FilamentAsset::register` and `AlpineComponent::make` | An embedded asset module of custom elements or a renderer's components |
| `Css::make` | A stylesheet compiled from `@halogenhq/core/plugin.css`, listed in `Stylesheets` |
| `PanelsRenderHook::SIDEBAR_NAV_END` | `halogen.For[U]().NewRenderHook(schema.RenderHookSidebarNavEnd, component)` in `RenderHooks` |
| `viteTheme` | `ThemePreset` with a [theme module](../extending/themes.md), which embeds its compiled CSS |
| `configure.php` | `make:halogen-plugin --module` |
| The plugin directory | A listing in Halogen's plugin directory |

For a Blade view, write a custom element or a renderer's component, and describe its props with a Go struct and a JSON Schema. The panel checks the module's list of components before the first request.

## See also

- Reference: [Plugin registration and lifecycle](reference.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
