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

A plugin inside your application only works there. To share it, put it in a :rust[crate]:go[Go module] of its own. The main difference is that you don't know the application, so the plugin can't use your `User` model or your tables.

This page assumes that you know how to [build a plugin](build-a-plugin.md). The examples are Maintenance banner, which shows a message above every page, and Announcements, which has a table.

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

Replace the address with your own repository. :rust[The crate is in `rust/`]:go[The Go module is in `go/`, and its path ends in `/go`], and the source of the JavaScript is in `ui/`. The repository also has tests and workflows for GitHub.

You may change what the command writes:

| Option | Does |
|---|---|
| `--element` | Write a [custom element](../customization/custom-elements.md), which works with every renderer. Without it, the component is for the renderer of your panel. |
| `--vendor acme` | Put your name in front of the package's name. |
| `--migration` | Add a migration, for a plugin with a table. |

## Working with any application

The plugin must accept any user model. :rust[Implement `Plugin<U, P>`, where `U` is the user and `P` is the panel:]:go[Give it a type parameter for the user:]

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/6]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/banner/plugin.go#extending/publish-a-plugin/6]{meta='title="go/plugin.go"'}

The application sets the message in `MAINTENANCE_BANNER_MESSAGE`. If it is :rust[missing]:go[empty], there is no banner.

:::rust
- `BUNDLE` holds the built JavaScript. The command writes it as `laravel::embed!("dist")`.
- `VERSION` lets [`halogen:doctor`](../production/health-checks.md) show the release that an application uses.
- `MANIFEST_DIR` tells the tests where your JSON Schemas are.
:::

The command writes an element that shows a fixed text. Draw the message in it, and describe the message in `ui/resources/js/halogen/maintenance-banner-notice.schema.json`:

```js {title="ui/src/maintenance-banner-notice.js"}
#render() {
    if (!this.isConnected || !this.#props) return;
    const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
    text.className = 'maintenance-banner-notice';
    text.textContent = this.#props.message;
}
```

```json {title="ui/resources/js/halogen/maintenance-banner-notice.schema.json"}
{
  "title": "MaintenanceBannerNoticeProps",
  "type": "object",
  "properties": { "message": { "type": "string" } },
  "required": ["message"],
  "additionalProperties": false
}
```

The plugin lists a stylesheet, so create it too. The application doesn't start if it is missing:

```css {title="ui/src/maintenance-banner.css"}
.maintenance-banner-notice {
    padding: var(--section-padding);
    background-color: var(--inset);
}
```

Write the number in :rust[`SCHEMA`]:go[`Schema`] yourself, and don't read it from Halogen. It says which version your JavaScript was built for, and that doesn't change when an application updates Halogen. Only a plugin without JavaScript may use :rust[`halogen::schema::VERSION`]:go[`schema.VersionNumber`].

### Asking the user model something [#make-it-generic-over-the-applications-user]

Sometimes you need to know more about the user. Announcements must know who may publish, and only the application can answer that. Describe the question in :rust[a trait]:go[an interface], and use it in your policies:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/7]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/7]{meta='title="go/plugin.go"'}

The application then writes the method on its own `User` model. Explain in your README what the method must return.

### Using a model of the application

:::go
A plugin may also manage a table that the application already has, such as its tags. Go can't describe the fields of a model that you don't know, so take the finished resource as an argument of your constructor. The application writes the resource for its own model, and your plugin adds it to the panel with the rest.
:::

:::rust
A plugin may also manage a table that the application already has, such as its tags. Describe what you need from the model in a trait:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/model-of-the-application]{meta='title="rust/src/lib.rs"'}

:::rust
The application implements the trait for its own model:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/application-tag-model]{meta='title="src/admin/tags.rs"'}

## Adding tables

:::rust
Put your migrations in `rust/database/migrations`. The service provider in the example above registers them:
:::

:::go
Put your migrations in a package of the module, and pass them to `app.Migrations` in `Install`, as the example above does:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/8]{meta='title="rust/database/migrations/2026_12_01_090000_create_announcements_table.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/migrations/migrations.go#extending/publish-a-plugin/8]{meta='title="go/migrations/migrations.go"'}

:::rust
Cargo doesn't notice a new migration by itself. This build script tells it to look:
:::

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/9]{meta='title="rust/build.rs"'}

Don't add a foreign key to a table of the application, because you don't know its name or when it is created. The application may add the key in a migration of its own, after both tables exist:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/10]{meta='title="database/migrations/2026_12_12_090000_constrain_redirects_to_posts.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/redirects/migrations.go#extending/publish-a-plugin/10]{meta='title="database/migrations/migrations.go"'}

Leave the database driver to the application as well. Your package shouldn't choose one.

## Building the JavaScript

The packages that you need in `ui/` depend on the kind of component. For a custom element, they only run its tests:

```shell
cd ui
npm install --save-dev @halogenhq/conformance @halogenhq/core @inertiajs/core vitest @testing-library/dom axe-core jsdom
npm test
```

For a React component, they build it:

```shell
cd ui
npm install --save-dev @halogenhq/react @vitejs/plugin-react vite
```

Then copy the result into the :rust[crate]:go[module]. For a React component, this command builds it first:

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

## Testing the package [#test-the-crate]

The repository has a test that runs :rust[`assert_plugin_conforms`]:go[`halogentest.AssertPluginConforms`] on a small application. Add tests for your own pages and routes, as [Testing Plugins & APIs](../testing/plugins-and-apis.md) shows.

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

You may develop against a version of Halogen that isn't released yet, using :rust[a `[patch.crates-io]` section]:go[a `replace` line in `go.mod`]. Remove it before you release, and test again with a version that everyone can install.

### Checking new releases of Halogen

The `compatibility` workflow tests your plugin every week with each release of Halogen that it supports. If your component is written for one renderer, name it in the `renderers` input. A custom element doesn't need it.

:::rust
The workflow installs Halogen from crates.io. It skips your crate while `rust/Cargo.toml` has a `[patch.crates-io]` section, so a green result says nothing then.
:::

The workflow creates your plugin by itself. If the plugin asks the user model something, give it a user to work with:

::include[../../rust/examples/shop/docs/extending/src/publish_a_plugin.rs#extending/publish-a-plugin/directory-check]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/publish-a-plugin/announcements/plugin.go#extending/publish-a-plugin/directory-check]{meta='title="go/plugin.go"'}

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

For every release:

1. Add a section for the version to `CHANGELOG.md`, such as `## [0.1.0]`. The workflow stops without it.
2. :rust[Set the same version in `rust/Cargo.toml`.]:go[Check that `go.mod` has no `replace` line.]
3. Push a tag with the version, such as `v0.1.0`.

Then install the release in another application, to see that it works for someone else.

## Listing the plugin in the directory [#list-it-in-the-plugin-directory]

The [plugin directory](https://halogenhq.dev/plugins) helps people find your plugin. To add yours, open a pull request in its [repository](https://github.com/halogenhq/plugins).

Your README should say:

- how to install the plugin, and what the user model needs,
- which releases of Halogen and which renderers it supports,
- which licence it has,
- which data it sends to other services, if any.

Add a few screenshots, because most people look at those first.

If you fix a security problem later, add it to `advisories.toml` in the same repository, with the versions that have the problem and the one that fixes it. People who run `halogen:doctor --advisories` then learn that they must update. Also report it to :rust[RustSec]:go[the Go vulnerability database], so that other tools find it.
