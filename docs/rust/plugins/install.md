---
title: Install and configure a plugin
description: Add a plugin's crate, add it to each panel with its value configured in code, set its environment and check that the panel boots.
type: how-to
related:
  - plugins
  - plugins/reference
  - plugins/publish
  - testing/extensions
prerequisites:
  - panels
  - extending
---

Add a plugin to the panels that need it, configure it in code for each, and set what the deployment decides in the environment. Start from an [installed panel](../getting-started/installation.md), and check in the plugin's README which Halogen releases, schema version and renderers it supports.

## Add the crate

Follow the plugin's instructions. A published plugin is a crate, which `cargo add` adds by its name and a compatible version. A local crate, such as the maintenance banner that [Package and publish a plugin](publish.md) generates, is added by path:

```shell
cargo add --path packages/halogen-maintenance-banner
```

A plugin embeds its asset modules and stylesheets in its crate, so it needs no copy in your public directory and no npm package. A module of custom elements works on every renderer; a module of framework components needs the panel's renderer.

A plugin with resources or pages of its own names what it needs of your user through a trait of its own, and its README gives the trait. Implement it for your `User`, as you implement a policy's abilities, before you add the plugin to a panel; the compiler refuses the panel until you do.

## Add it to the panel

Add the plugin to each panel that offers it. `plugin_with` takes the plugin's value, built with its own setters, and `.plugin::<StockAlerts>()` adds its defaults:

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
        // The admins read the low-stock count before the catalog's resources.
        .plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
}
# fn main() {}
```

The value is the panel's own: a second panel can add the same plugin with another value, and the plugin's pages, handlers and hooks read the value of the panel that serves the request. Choose a custom panel ID right after `Panel::new`, before you add plugins, so that each plugin binds to that ID.

A plugin needs no service provider in `src/app.rs`. The panel installs what it brings to your application as the application starts: it discovers the plugin's config section, and adds its migrations, listeners and commands, once for the plugin, however many panels add it. Run your migrations after adding a plugin that ships some:

```shell
laravel migrate
```

## Configure the deployment

What the deployment decides is the plugin's config section, which reads the environment. Stock alerts reads its threshold from `StockAlertsConfig`:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=10
```

Change a section's value in code, after its environment, from your application's configuration, as with any package's section:

```rust,standalone_crate {title="src/app.rs"}
# use app::*;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::admin::plugins::StockAlertsConfig;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_config(|config, _env| {
        config.section_mut::<StockAlertsConfig>().threshold = 5;
    })
}
# fn main() {}
```

A plugin's config section is set once for the application; what differs between panels belongs in its value. A section that the plugin requires and the application doesn't set fails the boot, naming the plugin and the section.

## Check that it boots

Start the application, or run its boot test and `laravel halogen:doctor` against its configured database. The boot check reports a duplicate ID or slug, a schema version that the plugin's assets weren't built for and an asset module that misses a component, all at once. The plugin's own boot then refuses settings that it can't run with; Stock alerts refuses a threshold below one unit.

The doctor lists each panel's plugins with their crate versions, schema versions, asset modules and whether their config sections are set, which a plugin's bug report starts from.

Test as each role that uses the plugin. A navigation item or notice that a role doesn't see protects nothing by itself: Shop's staff don't see the reorder notice, and the download's handler checks the product policy again for any request that reaches it.

A panel with tenants needs every resource that a plugin adds to say whose its records are, as yours do. A plugin's route outside the tenant group identifies no tenant.

## See also

- Explanation: [Plugins](index.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Testing: [Test server extensions](../testing/extensions.md)
