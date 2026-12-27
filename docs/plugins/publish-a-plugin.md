---
title: Publishing a Plugin
description: Turn a plugin into a package that works in other applications, test it, release it and add it to the plugin directory.
type: how-to
related:
  - plugins/build-a-plugin
  - plugins/index
  - customization/themes
  - testing/plugins-and-apis
---

## Introduction

A plugin inside your application only works there. To share it, put it in a :rust[crate]:go[Go module]:php[Composer package] of its own. Such a plugin doesn't know the application that installs it, so it can't use your `User` model or your tables.

This page assumes that you know how to [build a plugin](build-a-plugin.md). It uses two examples: Maintenance banner, which shows a message above every page, and Announcements, which has a table.

## Creating the package

This command writes a complete repository under `packages/`:

:::rust
```shell
laravel make:halogen-plugin MaintenanceBanner --crate --element --repository https://github.com/acme/halogen-maintenance-banner
```
:::

:::go
```shell
laravel make:halogen-plugin MaintenanceBanner --module --element --repository https://github.com/acme/halogen-maintenance-banner
```
:::

:::php
```shell
php artisan make:halogen-plugin MaintenanceBanner --package --element --vendor acme --repository https://github.com/acme/acme-halogen-maintenance-banner
```
:::

Replace the address with your own repository. :rust[The crate is in `rust/`]:go[The Go module is in `go/`, and its path ends in `/go`]:php[The PHP code is in `php/`, with `composer.json` at the root of the repository], and the source of the JavaScript is in `ui/`. The repository also has tests and workflows for GitHub.

You may change what the command writes:

| Option | Does |
|---|---|
| `--element` | Write a [custom element](../customization/custom-elements.md), which works with every renderer. Without it, the component is for the renderer of your panel alone. |
| `--vendor acme` | Put your name in front of the package's name. |
| `--migration` | Add a migration, for a plugin with a table. The workflow then runs the tests on SQLite, PostgreSQL, MySQL and MariaDB. |

To try the plugin in your application while you write it, [install it from this directory](index.md#install).

## Working with any application

The plugin must accept any user model. :rust[Implement `Plugin<U, P>`, where `U` is the user and `P` is the panel.]:go[Give it a type parameter for the user.]:php[Type a user as `Authenticatable`, or as an interface of your own, and never as `App\Models\User`.]

A plugin also says which version of Halogen's schema it was built for. Write the number in :rust[`SCHEMA`]:go[`Schema`]:php[`schema`] yourself, and don't read it from Halogen. The number is about your JavaScript, which stays the same when an application updates Halogen. Only a plugin without JavaScript may use :rust[`halogen::schema::VERSION`]:go[`schema.VersionNumber`]:php[`Panel::SCHEMA`].

### Showing a message above every page

Maintenance banner reads its message from the environment, and shows it with a component of its own:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/6]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/banner/plugin.go#extending/publish-a-plugin/6]{meta='title="go/plugin.go"'}

::include[../../php/examples/shop/docs/maintenance-banner/config/acme-halogen-maintenance-banner.php#extending/publish-a-plugin/6]{meta='title="php/config/acme-halogen-maintenance-banner.php"'}

::include[../../php/examples/shop/docs/maintenance-banner/src/MaintenanceBanner.php#extending/publish-a-plugin/6]{meta='title="php/src/MaintenanceBanner.php"'}

::include[../../php/examples/shop/docs/maintenance-banner/src/MaintenanceBannerServiceProvider.php#extending/publish-a-plugin/6]{meta='title="php/src/MaintenanceBannerServiceProvider.php"'}

The application sets the message in `MAINTENANCE_BANNER_MESSAGE`. If it is :rust[missing]:go[empty]:php[missing], there is no banner.

:::rust
- `BUNDLE` holds the built JavaScript. The command writes it as `laravel::embed!("dist")`.
- `VERSION` lets [`halogen:doctor`](../production/health-checks.md) show the release that an application uses.
- `MANIFEST_DIR` tells the tests where your JSON Schemas are.
:::

:::php
The command also writes a service provider, which adds the settings to those of the application. Laravel finds it by itself, because `composer.json` names it.
:::

The command writes an element that shows a fixed text. Change it to show the message:

```js {title="ui/src/maintenance-banner-notice.js"}
#render() {
    if (!this.isConnected || !this.#props) return;
    const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
    text.className = 'maintenance-banner-notice';
    text.textContent = this.#props.message;
}
```

Then describe the message in a JSON Schema:

```json {title="ui/resources/js/halogen/maintenance-banner-notice.schema.json"}
{
  "title": "MaintenanceBannerNoticeProps",
  "type": "object",
  "properties": { "message": { "type": "string" } },
  "required": ["message"],
  "additionalProperties": false
}
```

The plugin lists a stylesheet, so create it too. :rust[The application doesn't start if it is missing:]:go[The application doesn't start if it is missing:]:php[If it is missing, the panel shows an error while `APP_DEBUG` is on:]

```css {title="ui/src/maintenance-banner.css"}
.maintenance-banner-notice {
    padding: calc(var(--spacing) * 4);
    background-color: var(--muted);
}
```

### Asking the user model something [#make-it-generic-over-the-applications-user]

Sometimes you need to know more about the user. Announcements must know who may publish, and only the application can answer that. Describe the question in :rust[a trait]:go[an interface]:php[an interface], and use it in your policies:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/7]{meta='title="go/plugin.go"'}

::include[../../php/examples/shop/docs/announcements/src/AnnouncementsUser.php#extending/publish-a-plugin/7]{meta='title="php/src/AnnouncementsUser.php"'}

::include[../../php/examples/shop/docs/announcements/src/AnnouncementPolicy.php#extending/publish-a-plugin/7]{meta='title="php/src/AnnouncementPolicy.php"'}

::include[../../php/examples/shop/docs/announcements/src/Announcements.php#extending/publish-a-plugin/7]{meta='title="php/src/Announcements.php"'}

:::php
Laravel only looks for a policy in a `Policies` namespace. Name yours on the model with the `#[UsePolicy(AnnouncementPolicy::class)]` attribute.
:::

The application then :rust[implements the trait for]:go[writes the method on]:php[implements the interface on] its own `User` model. Explain in your README what the method must return.

### Using a model of the application

A plugin may also manage a table that the application already has, such as its tags.

:::go
Go can't describe the fields of a model that you don't know, so take the finished resource as an argument of your constructor. The application writes the resource for its own model, and your plugin adds it to the panel with the rest.
:::

:::rust
Describe what you need from the model in a trait:
:::

:::php
Describe the columns that you need in an interface, and take the class of the model as an argument. Your resource gets the plugin in its constructor, and reads the class from it:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/model-of-the-application]{meta='title="rust/src/lib.rs"'}

::include[../../php/examples/shop/docs/tag-manager/src/TagModel.php#extending/publish-a-plugin/model-of-the-application]{meta='title="php/src/TagModel.php"'}

::include[../../php/examples/shop/docs/tag-manager/src/TagManager.php#extending/publish-a-plugin/model-of-the-application]{meta='title="php/src/TagManager.php"'}

::include[../../php/examples/shop/docs/tag-manager/src/TagResource.php#extending/publish-a-plugin/model-of-the-application]{meta='title="php/src/TagResource.php"'}

:::rust
The application implements the trait for its own model:
:::

:::php
The application implements the interface on its own model and passes it to the plugin. The model's policy still decides who may do what:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/application-tag-model]{meta='title="src/admin/tags.rs"'}

::include[../../php/examples/shop/docs/app/Plugins/Tagged/Tag.php#extending/publish-a-plugin/application-tag-model]{meta='title="app/Models/Tag.php"'}

::include[../../php/examples/shop/docs/app/Plugins/Tagged/AdminPanelProvider.php#extending/publish-a-plugin/application-tag-model]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
The panel checks the columns against the application's table, so a missing `name` column is an error in development and in a test.
:::

## Adding tables

:::rust
Put your migrations in `rust/database/migrations`. The service provider in the example above registers them:
:::

:::go
Put your migrations in a package of the module, and pass them to `app.Migrations` in `Install`, as the example above does:
:::

:::php
Put your migrations in `php/database/migrations`, and load them in the package's service provider. With `--migration`, the command has already written both:
:::

::include[../../php/examples/shop/docs/announcements/src/AnnouncementsServiceProvider.php#extending/publish-a-plugin/7]{meta='title="php/src/AnnouncementsServiceProvider.php"'}

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/8]{meta='title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/migrations/migrations.go#extending/publish-a-plugin/8]{meta='title="go/migrations/migrations.go"'}

::include[../../php/examples/shop/docs/announcements/database/migrations/2026_12_01_090000_create_announcements_table.php#extending/publish-a-plugin/8]{meta='title="php/database/migrations/2026_12_01_090000_create_announcements_table.php"'}

:::rust
Cargo doesn't notice when you add a migration. This build script tells it to look:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/9]{meta='title="rust/build.rs"'}

Don't add a foreign key to a table of the application, because you don't know its name or when it is created. The application may add the key in a migration of its own, after both tables exist:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/redirects/migrations.go#extending/publish-a-plugin/10]{meta='title="database/migrations/migrations.go"'}

::include[../../php/examples/shop/docs/database/samples/2026_12_12_090000_constrain_redirects_to_posts.php#extending/publish-a-plugin/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.php"'}

The application also chooses its database, so your tables must work on SQLite, PostgreSQL, MySQL and MariaDB.:rust[ Leave the driver out of your package.]:go[ Leave the driver out of your package.]

## Building the JavaScript

The packages that you need in `ui/` depend on the kind of component. For a custom element in plain JavaScript, you only need them to run its tests. If it imports a library, [set up its build](build-a-plugin.md#bundling-a-library) too:

```shell
cd ui
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
npm test
```

For a component of the panel's renderer, you need these to build it:

::include[../../packages/{renderer}/samples/plugins/publish-a-plugin/install.{ext}]

Then copy the result into the :rust[crate]:go[module]:php[PHP package]. If the plugin has a component to build, this command builds it first:

```shell
npm run build
```

Commit the copied files, so that an application can install the plugin without Node.

:::rust
Before a release, list the files in the crate. Check that `dist/` and the JSON Schemas are there:

```shell
cargo package --list
```
:::

:::go
Embed the directory with `all:dist`, because Go leaves out files that start with a dot or an underscore otherwise. Also commit the JSON Schemas that the build copies to `go/resources/js/halogen`. The conformance test reads them, and fails if one is missing.
:::

:::php
The build copies the JavaScript to `php/dist` and the JSON Schemas to `php/resources/js/halogen`. The conformance test reads the schemas, and fails if one is missing. Anyone may read the scripts, stylesheets, fonts and images in `php/dist`, so keep other files out of it.
:::

## Testing the package [#test-the-crate]

The repository has a test that runs :rust[`assert_plugin_conforms`]:go[`halogentest.AssertPluginConforms`]:php[`assertPluginConforms`] on a small application. Add tests for your own pages and routes, as [Testing Plugins & APIs](../testing/plugins-and-apis.md) shows.

:::rust
Then check that the crate builds on its own, outside your application:

```shell
cargo publish --locked --dry-run --features database-sqlite
```
:::

:::go
Then check the module on its own, in `go/`:

```shell
go mod tidy
go vet ./...
go test ./...
```
:::

:::php
Install the package on its own at the root of the repository, then run its checks in `php/`:

```shell
composer install
cd php
vendor/bin/pint
vendor/bin/phpstan analyse
vendor/bin/phpunit
```

The `php` workflow runs the same checks on GitHub, on each pull request and every week.
:::

You may develop against a version of Halogen that isn't released yet, using :rust[a `[patch.crates-io]` section]:go[a `replace` line in `go.mod`]:php[a `path` repository in `composer.json`]. Remove it before you release, and test again with a version that everyone can install.

### Checking new releases of Halogen

The `compatibility` workflow tests your plugin with each release of Halogen that it supports, on each pull request and every week. If your component is written for one renderer, the `renderers` input names it: `react`, `vue` or `svelte`. The command fills it in for you. A custom element doesn't need it.

:::rust
The workflow installs Halogen from crates.io. It skips your crate while `rust/Cargo.toml` has a `[patch.crates-io]` section, so a green result says nothing then.
:::

:::php
The workflow installs Halogen with Composer. It skips your package while `composer.json` has `repositories` or requires a branch such as `dev-main`, so a green result says nothing then.
:::

The workflow creates your plugin by itself. If the plugin asks the user model something, give it a user to work with:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/directory-check]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/directory-check]{meta='title="go/plugin.go"'}

::include[../../php/examples/shop/docs/announcements/src/CheckUser.php#extending/publish-a-plugin/directory-check]{meta='title="php/src/CheckUser.php"'}

Then name that user in `.github/workflows/compatibility.yml`:

:::rust
```yaml
plugin: halogen_announcements::Announcements[halogen_announcements::CheckUser]
```
:::

:::go
```yaml
plugin: announcements.New[announcements.CheckUser]
```

The workflow calls this function without arguments. If yours needs one, add a second function that doesn't.
:::

:::php
```yaml
plugin: Acme\Announcements\Announcements::make[Acme\Announcements\CheckUser]
```

The workflow calls this method without arguments. If yours needs one, add a second method that doesn't.
:::

## Releasing the plugin

:::rust
Publish the first version by hand, because crates.io only trusts a workflow for a crate that exists. Set the version in `rust/Cargo.toml`, and run this in `rust/`:

```shell
cargo publish --locked --features database-sqlite
```

After that, allow the `release` workflow and its `release` environment under trusted publishing in the settings of the crate. A tag then publishes each version.
:::

:::go
A Go module needs no registry. The `release` workflow adds a second tag for the module, such as `go/v0.1.0`, and `go get` finds it.
:::

:::php
Submit the address of your repository [to Packagist](https://packagist.org/packages/submit) once, before the first tag. Packagist then reads each version from its tag, so leave the version out of `composer.json`.
:::

For every release:

1. Add a section for the version to `CHANGELOG.md`, such as `## [0.1.0]`. The workflow stops without it.
2. :rust[Set the same version in `rust/Cargo.toml`. The workflow stops if it differs from the tag.]:go[Check that `go.mod` has no `replace` line.]:php[Check that `composer.json` requires a released version of Halogen, and has no `repositories`. The workflow stops otherwise.]
3. Push a tag with the version, such as `v0.1.0`.:php[ The `release` workflow succeeds once Packagist lists it.]

Then install the release in another application, to see that it works for someone else.

## Listing the plugin in the directory [#list-it-in-the-plugin-directory]

The [plugin directory](https://halogenhq.dev/plugins) helps people find your plugin. To add yours, open a pull request in its [repository](https://github.com/halogenhq/plugins).

Your README should say:

- how to install the plugin, and what the user model needs,
- which releases of Halogen and which renderers it supports,
- which licence it has,
- which data it sends to other services, if any.

Add a few screenshots, because most people look at those first.

If you fix a security problem later, add it to `advisories.toml` in the same repository, with the versions that have the problem and the one that fixes it. :rust[Also report it to RustSec]:go[Also report it to the Go vulnerability database]:php[Also publish an advisory on GitHub], so that other tools find it.

:::rust
People who run `halogen:doctor --advisories` then learn that they must update.
:::

:::go
People who run `halogen:doctor --advisories` then learn that they must update.
:::
