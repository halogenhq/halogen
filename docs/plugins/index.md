---
title: Installing Plugins
description: Install a plugin, configure each panel and share deployment settings across the application.
type: how-to
api:
  rust: halogen::Plugin
  go: halogenhq.dev/halogen.Plugin
related:
  - extending/build-a-plugin
  - extending/publish-a-plugin
  - extending/asset-modules
  - extending/render-hooks
---

A plugin groups panel registrations under one ID. Shop's Stock alerts plugin puts a low-stock count at the end of the sidebar for admins.

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/plugins/admin/panel.go#extending/plugins/1]{meta='title="admin/panel.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Defaults | `plugin::<StockAlerts>()` | `Plugins(plugins.New())` | Adds Stock alerts with its default placement. |
| Panel settings | `plugin_with` | `Plugins` | Adds a configured plugin value. |
| Notice position | `StockAlerts::render_hook` | `StockAlerts.RenderHook` | Chooses the hook for this panel's notice. |

## Install a plugin [#install]

:::rust
Check the plugin's supported Halogen releases, schema version and renderer. Add the published crate with `cargo add` or use the path of a [generated package](publish-a-plugin.md).

```shell
cargo add --path packages/halogen-maintenance-banner/rust
```

Implement any user trait the plugin requires. Set a custom panel ID before adding plugins. Register each plugin once per panel. Laravel collects its service providers by type across panels, so leave them out of `src/app.rs`.

Shop keeps `StockAlerts` in the application crate. Pass a configured value to show its notice above the resource links.
:::

:::go
Check the plugin's supported Halogen releases, schema version and renderer. Add a published module with `go get`. For a [generated package](publish-a-plugin.md), use a local replacement during development. Import it in your panel before running `go mod tidy`.

```shell
go mod edit -replace github.com/acme/halogen-maintenance-banner/go=./packages/halogen-maintenance-banner/go
go mod tidy
```

Give `models.User` the methods required by the plugin's user constraint. List a separate value on each panel. `Plugins` calls `Register` immediately. The first panel installs application services once through `Install`.

Shop keeps `StockAlerts` in its own `admin/plugins` package. Configure the notice above the resource links.
:::

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/install-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/plugins/install/admin/panel.go#extending/plugins/install-2]{meta='title="admin/panel.go"'}

:::rust
Run `laravel migrate` for plugins with tables. The crate serves its embedded browser files. Use `halogen:doctor` to inspect the panel's plugins and assets.
:::

:::go
Run `laravel migrate` for plugins with tables. The module serves its embedded browser files. Use `halogen:doctor` to inspect the panel's plugins and assets.
:::

## Two places for settings

Keep the notice position on the plugin value. Set `STOCK_ALERTS_THRESHOLD` in the deployment environment for every panel. Shop uses 10 units by default and refuses thresholds below 1. A product with its own [reorder point](build-a-plugin.md#keep-a-products-reorder-point) uses that value first.

:::rust
To override the deployment setting in application code, change the discovered section.
:::

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/install-5]{meta='title="src/app.rs"'}

:::go
`Install` reads the environment and registers `Settings`. The hook and download read the same threshold through `laravel.ServicesOf`.
:::

## Check the installation

Check the sidebar as an admin. A staff member should see no count and receive a 403 from the download. If the panel fails to boot, check for duplicate IDs, mismatched schema versions and missing [module registrations](asset-modules.md#targets).
