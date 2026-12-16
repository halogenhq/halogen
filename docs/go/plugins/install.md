---
title: Install and configure a plugin
description: Add a plugin's module, list it on each panel with its value configured in code, set its environment and check that the panel boots.
type: how-to
related:
  - plugins
  - plugins/reference
  - plugins/publish
  - testing/index
prerequisites:
  - panels
  - extending
---

Add a plugin to the panels that need it, configure it in code for each, and set what the deployment decides in the environment. Start from an [installed panel](../getting-started/installation.md), and check in the plugin's README which Halogen releases, schema version and renderers it supports.

## Add the module [#add-the-crate]

Follow the plugin's instructions. A published plugin is a Go module, which `go get` adds at a compatible version, such as a community plugin released from the `go/` directory of its repository:

```shell
go get github.com/acme/acme-halogen-maintenance-banner/go
```

A local module, such as the [maintenance banner](publish.md) that `make:halogen-plugin --module` writes under `packages/`, takes a replace directive while you develop it. Run `go mod tidy` once your code imports it:

```shell
go mod edit -replace github.com/acme/halogen-maintenance-banner/go=./packages/halogen-maintenance-banner/go
go mod tidy
```

A plugin embeds its asset modules and stylesheets with `//go:embed`, so it needs no copy in your public directory and no npm package. A module of custom elements works on every renderer. A module of framework components needs the panel's renderer.

A plugin is generic over the user when its resources or pages need something of yours, such as `New[models.User]()`. Its type parameter's constraint, an interface that the plugin declares and its README gives, names the methods it calls on your user. Give your `User` those methods, as you write a policy's abilities, before you list the plugin. The compiler refuses the panel until you do.

## Add it to the panel

List the plugin on each panel that offers it. `Plugins` takes the plugin's value, built with its own setters, and `plugins.New()` alone takes its defaults:

::include[../../../go/examples/shop/docs/plugins/install/admin/panel.go#plugins/install/2]{meta='title="admin/panel.go"'}

The value is the panel's own. A second panel can list the same plugin with another value, and the plugin's pages, handlers and hooks read the value of the panel that serves the request. `Plugins` runs the plugin's `Register` at once, which adds what it brings with the panel's own setters, under the ID that `halogen.NewPanel` gave the panel.

A plugin needs no package in `laravel.Options.Packages` of `bootstrap/app.go`. The panel installs what it brings to your application as the application starts. A plugin's `Install` reads its settings from the environment and adds its migrations, listeners and commands, once for the plugin, however many panels list it. Run your migrations after adding a plugin that ships some:

```shell
laravel migrate
```

## Configure the deployment

What the deployment decides, the plugin reads from the environment in its `Install`. Stock alerts reads its threshold from `STOCK_ALERTS_THRESHOLD`, 10 units unless you set it:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=10
```

`Install` reads the environment once for the application, from the process's variables and `.env`, as Laravel for Go's [packages guide](https://laravel.com/go/docs/0.x/packages#configuration) has a package read its configuration. What differs between panels belongs in the plugin's value instead. A setting that the plugin requires and the deployment doesn't set, or sets to a value it can't run with, fails the startup with `Install`'s error, naming the panel and the plugin:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's stock-alerts plugin: STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10
```

## Check that it boots

Start the application, or run its boot test with `halogentest.AssertPanelBoots`, and run `laravel halogen:doctor` against its configured database. The boot check reports a duplicate ID, a plugin listed twice, a schema version that the plugin's assets weren't built for and an asset module that misses a component. It reports every problem at once, joined in the one error that the application's start returns. A plugin's `Boot` then refuses a panel that it can't run in, and its `CheckSettings` refuses a value configured in code that can't hold.

The doctor lists each panel's plugins with their types, the versions of their modules that the binary was built with, their schema versions, their asset modules and whether they check their settings. A plugin's bug report starts from that list. `halogen:doctor --advisories` fetches the plugin directory's advisories and warns about each plugin whose version one names.

Test as each role that uses the plugin. A navigation item or notice that a role doesn't see protects nothing by itself. Shop's staff don't see the low-stock notice, and the download's handler checks the product policy again for any request that reaches it.

A panel with tenants needs every resource that a plugin adds to say whose its records are, as yours do. A plugin's route outside the tenant group identifies no tenant.

## See also

- Explanation: [Plugins](index.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
