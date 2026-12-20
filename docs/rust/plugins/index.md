---
title: Plugins
description: Add reusable panel features, configure each in code for its panel, and build packages whose service providers the panel adds.
type: explanation
related:
  - plugins/install
  - plugins/build
  - plugins/publish
  - plugins/reference
prerequisites:
  - extending
---

A plugin gives a panel a feature you can reuse. Shop's Stock Alerts plugin adds a sidebar notice for admins, a CSV download and the browser code that draws the notice.

If someone already publishes the feature you need, check which Halogen releases, renderers and user types the crate supports. To build your own, start with `make:halogen-plugin` inside your application. Move it into a crate when you want to share it.

## Two places for settings

Keep decisions that vary by panel on the plugin value. The application sets them in code. Put deployment settings in a configuration section that derives `laravel::config::Section`. The application reads that section once.

For Stock Alerts, the section sets the number of units that trigger a warning. This panel uses `plugin_with` to put the notice before the resource links.

::include[../../../rust/examples/shop/docs/plugins/src/index.rs#plugins/index/1]{meta='title="src/admin/mod.rs"'}

`.plugin::<StockAlerts>()` puts it at the end of navigation. Two panels can pick different locations. Handlers and pages read the value for the panel serving the request.

## What a plugin installs

A plugin can add resources, pages, navigation, render hooks, routes and asset modules to its panel. What belongs to the whole application, its settings, migrations, commands, listeners and services, comes from the `ServiceProvider` that the crate ships, as in any Laravel Rust package. The panel adds that provider, and Laravel registers it once however many panels use the plugin.

Each panel checks its registrations together. Duplicate slugs, missing configuration and incompatible assets stop startup. After those checks, `boot` can inspect the finished panel and reject unsupported settings.

## Assets and compatibility

A plugin crate embeds its browser files. Choose one that supports your renderer or ships custom elements. Check the schema version separately from the release number. A plugin with packages for several languages shares its ID, settings and browser contract across them.

## Why it works this way

Filament uses a fluent plugin object per panel. Halogen also gives each panel a typed value. The panel adds the plugin's service provider because it already knows which plugins it uses. You add the crate and register the plugin, and `src/app.rs` lists the panel alone.

Plugins run with your application's authority. Review their queries, routes and dependencies before installation. See [Extension points](../extending/index.md) for the choices a plugin author makes.

## Guides

- [Install and configure a plugin](install.md) in an existing panel.
- [Build a plugin](build.md) for Shop's inventory.
- [Package and publish a plugin](publish.md) for other applications.

## Reference

- [Plugin registration and lifecycle](reference.md)

## See also

- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Insert content with render hooks](../extending/render-hooks.md)
- Testing: [Test server extensions](../testing/extensions.md)
