---
title: Plugins
description: Install reusable panel features, configure each in code for its panel, and build packages that install themselves through the panel.
type: explanation
related:
  - plugins/install
  - plugins/build
  - plugins/publish
  - plugins/reference
prerequisites:
  - extending
---

A plugin packages related panel registrations under one ID and schema version. It adds resources, pages, navigation items, render hooks, routes and asset modules to each panel that adds it, and it installs what it needs in the application, such as its migrations and listeners, through that panel.

Choose whether you're installing a plugin or building one. To install one, add its crate and add it to each panel that needs it, configured in code for that panel. To build one, start in your application with `make:halogen-plugin`, then move it into a crate of its own when another application needs it.

## Two places for settings

A plugin takes its settings from two places, each for a different decision:

- **The plugin's value** holds what your application decides in code, for one panel: the sidebar group that files its items, the ability that shows its notice, the collections of a media library. The plugin's own setters build it, and the panel takes it with `plugin_with`.
- **The plugin's config section** holds what the deployment decides in its environment: a threshold, a URL, an API key. It's a struct that derives `laravel::config::Section`, read once for the application.

Shop's Stock alerts plugin counts the products that run low on stock in a notice for the admins. Its value decides where the notice shows, and its section the threshold:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, RenderHook};
use halogen_react::React;

use crate::admin::plugins::StockAlerts;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
}
# fn main() {}
```

`.plugin::<StockAlerts>()` adds the plugin's default value, which shows the notice at the end of the sidebar's navigation. Two panels can add the same plugin with two values, and the plugin's pages and handlers read the value of the panel that serves the request.

## What a plugin installs

A plugin installs itself through the panel that adds it, with no service provider of its own. As the application starts, the panel calls the plugin's `config`, which discovers its config sections, and its `services`, which adds its migrations, listeners, commands and services. Each runs once for the plugin's ID, however many panels add it, so a plugin that two panels share runs its migrations once. A plugin crate names no database driver, so its tables run on your application's engine, whichever of PostgreSQL, MySQL, MariaDB and SQLite it is.

Its registrations then go through the same boot check as your own: a duplicate ID or slug, a schema version that its assets weren't built for, an unset config section and a component that none of its asset modules lists each stop the startup with a report that names the plugin. Once the check passes, the plugin's `boot` reads the panel as it was built, such as its path, its renderer and its other plugins, and refuses what it can't run with.

## Assets and compatibility

A crate embeds its asset module, so a deployment needs no copy in the public directory. A module for one renderer serves panels drawn by that renderer; a module of custom elements serves every renderer. The plugin declares the schema version that its assets were built for, apart from its crate's release number, and a JSON Schema of each component's props, against which its conformance test checks the props that it sets once. Its stylesheet compiles Halogen's utilities with the Tailwind CLI, below the panel's and your theme's, so its elements look like the panel's own.

A plugin that ships for both editions keeps the same ID, configuration names and wire contract in each, and builds its frontend once for both packages.

## Why it works this way

Filament configures a plugin per panel through its fluent object and installs it with a service provider and a published migration. Halogen keeps the first: the value is the plugin's own typed builder, one per panel. It folds the second into the plugin, since every Halogen plugin is added to a panel anyway, so installing one is `cargo add` and one line on the panel. The typed registration also states which users and panels a plugin supports, and the boot check finds a missing component or an incompatible bundle before the first request. Plugin code runs with your application's authority, so review its queries, routes and dependencies before you install it.

Read [extension points](../extending/index.md) for the component and asset choices underneath.

## Guides

- [Install and configure a plugin](install.md)
- [Build a plugin](build.md)
- [Package and publish a plugin](publish.md)

## Reference

- [Plugin registration and lifecycle](reference.md)

## See also

- How-to: [Install and configure a plugin](install.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- How-to: [Insert content with render hooks](../extending/render-hooks.md)
- Testing: [Test server extensions](../testing/extensions.md)
