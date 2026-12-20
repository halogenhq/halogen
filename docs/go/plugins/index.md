---
title: Plugins
description: Install reusable panel features, configure each in code for its panel, and build modules that install themselves through the panel.
type: explanation
related:
  - plugins/install
  - plugins/build
  - plugins/publish
  - plugins/reference
prerequisites:
  - extending
---

A plugin packages related panel registrations under one ID and schema version. It adds resources, pages, navigation items, render hooks, routes and asset modules to each panel that lists it. It installs what it needs in the application, such as its migrations, listeners and settings, through that panel.

Choose whether you're installing a plugin or building one. To install one, `go get` its module and list it on each panel that needs it, configured in code for that panel. To build one, start in your application with `make:halogen-plugin`, then move it into a module of its own with `--module` when another application needs it.

## Two places for settings

A plugin takes its settings from two places, each for a different decision:

- **The plugin's value** holds what your application decides in code, for one panel: the sidebar group that files its items, the place of its notice, the collections of a media library. The plugin's own setters build it, and the panel's `Plugins` takes it.
- **The deployment's settings** hold what the environment decides: a threshold, a URL, an API key. The plugin's `Install` reads them once for the application with the registrar's `Env`, and keeps them with `Services`, where its handlers read them with `laravel.ServicesOf`.

Shop's Stock alerts plugin counts the products that run low on stock in a notice for the admins. Its value decides where the notice shows, and its `Install` reads the threshold from `STOCK_ALERTS_THRESHOLD`:

::include[../../../go/examples/shop/docs/plugins/index/admin/panel.go#plugins/index/1]{meta='title="admin/panel.go"'}

`plugins.New()` alone shows the notice at the end of the sidebar's navigation. Two panels can list the same plugin with two values. The plugin's pages, handlers and the jobs that its requests dispatch read the value of the panel that serves the request with `halogen.PluginOf`.

## What a plugin installs

A plugin installs itself through the panel that lists it, with no package of its own in `laravel.Options.Packages`. A plugin that implements `halogen.PluginInstaller` gets the application's [`laravel.Registrar`](https://laravel.com/go/docs/0.x/packages) in its `Install`. `Install` reads the plugin's settings from the environment and adds its migrations, listeners, commands and services. The first panel that lists the plugin calls it once for the application, however many panels list it, so a plugin that two panels share registers its migrations once. A plugin module imports no database driver, so its tables run on your application's engine, whichever of PostgreSQL, MySQL, MariaDB and SQLite it is.

Its registrations go through the same boot check as your own. A duplicate ID, a plugin listed twice, an ID that isn't kebab case, a schema version that its assets weren't built for, an `Install` that fails and a component that none of its asset modules lists each stop the startup, with a report that names the panel and the plugin. Once the check passes, a plugin that implements `halogen.PluginBooter` runs its `Boot` for each panel that lists it. `Boot` gets the registrar, whose `Env` gives every panel the deployment's settings, and a `halogen.PanelInfo` of the panel as it was built, such as its path, its renderer and its other plugins. It refuses what it can't run with.

## Assets and compatibility

A module embeds its asset module with `//go:embed`, so a deployment needs no copy in the public directory. A module for one renderer, named by its `halogen.RendererID`, serves panels drawn by that renderer. A module of custom elements serves every renderer. The plugin declares the schema version that its assets were built for, apart from its module's release number. It ships a JSON Schema of each component's props, against which its conformance test checks the props that it sets once. Its stylesheet compiles Halogen's utilities with the Tailwind CLI, below the panel's and your theme's, so its elements look like the panel's own.

A plugin that ships for several languages keeps the same ID, settings names and wire contract in each. It builds its frontend once for all its packages: the Go module and the Rust crate embed the same bundle.

## Why it works this way

Filament configures a plugin per panel through its fluent object, and installs it with a service provider and a published migration. Halogen keeps the first: the value is the plugin's own builder, one per panel, with pointer setters. It folds the second into the plugin, since every Halogen plugin is added to a panel anyway, so installing one is `go get` and one line on the panel. The plugin's type parameter states which users it serves, and the compiler refuses a plugin of another user type on the panel. The boot check finds a missing component or an incompatible bundle before the first request. Plugin code runs with your application's authority, so review its queries, routes and dependencies before you install it.

Read [extension points](../extending/index.md) for the component and asset choices underneath.

## Guides

- [Install and configure a plugin](install.md) in an existing panel.
- [Build a plugin](build.md) for Shop's inventory.
- [Package and publish a plugin](publish.md) for other applications.

## Reference

- [Plugin registration and lifecycle](reference.md)

## See also

- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Insert content with render hooks](../extending/render-hooks.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
