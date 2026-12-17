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

Install a plugin on the panels that need it. Choose its placement in each [panel](../getting-started/installation.md) and keep deployment settings in the environment. Check the plugin's README for supported Halogen releases, schema versions and renderers.

## Add the crate

For a published plugin, use `cargo add` with the compatible release named in its README. For a local crate, such as the [maintenance banner](publish.md) that `make:halogen-plugin --crate` writes under `packages/`, use its path.

```shell
cargo add --path packages/halogen-maintenance-banner/rust
```

The crate embeds its modules and stylesheets. You can use those files without copying them into `public` or installing an npm package. Custom elements run on every renderer. For renderer-specific components, check that your panel has a matching target.

Some plugins require a trait on the application's user type. Implement the documented trait for `User` before registration. Rust checks the bound when you add the plugin.

## Add it to the panel

Shop keeps its own `StockAlerts` under `crate::admin::plugins`. In `panel`, pass a configured value to `Panel::plugin_with`. `RenderHook::SidebarNavStart` puts the notice above the resource links.

::include[../../../rust/examples/shop/docs/plugins/src/install.rs#plugins/install/2]{meta='title="src/admin/mod.rs"'}

For the default placement at the end, use `.plugin::<StockAlerts>()`. A second panel can use a different value. Pages, handlers and hooks read the value for the panel serving the request. Set any custom panel ID immediately after `Panel::new` so plugins bind to that ID.

The panel provider discovers plugin configuration and registers migrations, listeners and commands once per plugin ID. You don't need a separate provider in `src/app.rs`. If the plugin ships migrations, apply them after registration.

```shell
laravel migrate
```

## Configure the deployment

The `StockAlertsConfig` section gives every panel the same low-stock threshold. Use the environment to set it to ten units.

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=10
```

To override that value in application code, import `StockAlertsConfig` and call `section_mut` in `with_config`. This `configure` function returns an `ApplicationBuilder` with the threshold set to five.

::include[../../../rust/examples/shop/docs/plugins/src/install.rs#plugins/install/5]{meta='title="src/app.rs"'}

The application applies this override after reading the environment. An unset required section fails the boot check with both the plugin and section names.

## Check that it boots

Start the application or run its boot test. The panel reports duplicate IDs, shared slugs, incompatible schema versions and missing component registrations together. The plugin's `boot` then checks its own requirements. Stock Alerts rejects thresholds below one.

Run `laravel halogen:doctor` against the configured database. Its report lists each panel's plugin IDs, crate and schema versions, asset modules and configuration status.

Test each relevant role. Shop staff shouldn't see the reorder notice. A direct download must also fail because the handler checks the product policy.

For tenant panels, verify the ownership of each resource the plugin registers. A plugin route outside the tenant group has no tenant context.

## See also

- Explanation: [Plugins](index.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Check a release with halogen:doctor](../deployment/doctor.md)
- Testing: [Test server extensions](../testing/extensions.md)
