---
title: Installing Plugins
description: Add a plugin to your panel, change its settings and find out what is wrong when the application doesn't start.
type: how-to
api:
  rust: halogen::Plugin
  go: halogenhq.dev/halogen.Plugin
  php: Halogen\Plugin
related:
  - plugins/build-a-plugin
  - plugins/publish-a-plugin
  - customization/index
  - production/health-checks
---

## Introduction

A plugin adds a complete feature to a panel. It may bring its own pages, buttons, widgets and tables, and you add all of them with one line.

The examples on this page use Stock alerts, a small plugin that shows an admin how many products are running low:

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/plugins/admin/panel.go#extending/plugins/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Added/AdminPanelProvider.php#extending/plugins/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may find plugins that others have published in the [plugin directory](https://halogenhq.dev/plugins). If you want to write one, read [Building a Plugin](build-a-plugin.md).

## Installing a plugin [#install]

Before you install a plugin, check in its documentation that it supports your release of Halogen.

:::rust
A plugin is a crate. Add it to your application with `cargo add` and the name from its documentation. If the crate is a directory on your computer, add it by its path:

```shell
cargo add --path packages/halogen-maintenance-banner/rust
```
:::

:::go
A plugin is a Go module. Add it to your application with `go get` and the path from its documentation. If the module is a directory on your computer, point Go to it and import it in your panel:

```shell
go mod edit -replace github.com/acme/halogen-maintenance-banner/go=./packages/halogen-maintenance-banner/go
go mod tidy
```
:::

:::php
A plugin is a Composer package. Add it to your application with `composer require` and the name from its documentation. If the package is a directory on your computer, tell Composer where it is first:

```shell
composer config repositories.maintenance-banner path packages/acme-halogen-maintenance-banner
composer require acme/halogen-maintenance-banner:@dev
```
:::

Then add the plugin to the panel using the :rust[`plugin`]:go[`Plugins`]:php[`plugins`] method, as in the first example. A plugin works in the panel that you add it to. If you have several panels, add it to each one that needs it.

:::rust
If the panel has an ID of its own, call `id` right after `Panel::new`, before you add plugins. The application doesn't start if you set the ID later.
:::

Some plugins need something from your user model, such as a method that says who may publish. Their documentation tells you which :rust[trait]:go[methods]:php[interface] to write.

If the plugin has tables, create them:

:::rust
```shell
laravel migrate
```
:::

:::go
```shell
laravel migrate
```
:::

:::php
```shell
php artisan migrate
```
:::

The plugin brings its own JavaScript and CSS, so there is nothing to build. :rust[You don't need to add its service provider to `src/app.rs` either.]:php[Laravel finds its service provider by itself.]

## Changing the settings of a plugin

There are two places for settings, and the plugin decides which one a setting belongs to.

Settings about one panel are methods of the plugin. :rust[Create the plugin yourself and add it with `plugin_with`.]:go[Call them before you pass the plugin to `Plugins`.]:php[Call them as you add the plugin.] :rust[Here, the count is above the links of the sidebar and not below them:]:go[Here, the count is above the links of the sidebar and not below them:]:php[Here, the count takes one column of the dashboard and not its whole width:]

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/install-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/plugins/install/admin/panel.go#extending/plugins/install-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Configured/AdminPanelProvider.php#extending/plugins/install-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Settings that differ between your computer and production are environment variables. They are the same for all panels:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=20
```

Stock alerts counts the active products with fewer units than this number. The default is 10, and the application doesn't start if it is below 1.:rust[ A product may also have a [limit of its own](build-a-plugin.md#keep-a-products-reorder-point), which is used in place of the setting.]:go[ A product may also have a [limit of its own](build-a-plugin.md#keep-a-products-reorder-point), which is used in place of the setting.]

:::rust
You may also change such a setting in your code. Edit the plugin's configuration where you configure the application:
:::

::include[../../rust/examples/shop/docs/extending/src/plugins.rs#extending/plugins/install-5]{meta='title="src/app.rs"'}

## Placing the pages of a plugin

A plugin with pages often lets you choose where they appear in the sidebar. By convention, :rust[`navigation_group`]:go[`NavigationGroup`]:php[`navigationGroup`] puts them in a [group](../panels/navigation.md#declare-navigation-groups), and :rust[`cluster`]:go[`Cluster`]:php[`cluster`] puts them in a [cluster](../panels/navigation.md#clusters).

You may also [change the texts](../panels/languages.md#translate-a-plugins-catalog) that a plugin shows, :rust[or [hide one of its widgets](build-a-plugin.md#adding-a-widget) from a dashboard]:go[or [hide one of its widgets](build-a-plugin.md#adding-a-widget) from a dashboard]:php[or hide one of its widgets by returning its class from the `withoutPanelWidgets` method of your dashboard].

## Finding problems

:::rust
The application doesn't start if:

- you added the same plugin twice to one panel, or two plugins have the same ID,
- the plugin was built for another version of Halogen's schema,
- the plugin shows a component that its JavaScript for your panel doesn't list.
:::

:::go
The application doesn't start if:

- you added the same plugin twice to one panel, or two plugins have the same ID,
- the plugin was built for another version of Halogen's schema,
- the plugin shows a component that its JavaScript for your panel doesn't list.
:::

:::php
The panel shows an error if:

- you added the same plugin twice to one panel, or two plugins have the same ID,
- the plugin was built for another version of Halogen's schema,
- the plugin sets something that your panel or another plugin sets too, such as the favicon,
- the plugin changes who may log in or where the panel is, which only your application may do,
- the plugin shows a component that its JavaScript for your panel doesn't list. This one is only checked while `APP_DEBUG` is on.
:::

A plugin without components of its own needs no JavaScript.

The message names the plugin and the problem. Check the plugin ID, schema version and asset registrations named in the error.

:::rust
You may list the plugins of each panel, and check them for known security problems, with this command:

```shell
laravel halogen:doctor --advisories
```

This check compares the version of each plugin with a list of known problems. A plugin inside your own application has no version, so the command can't check it.
:::

:::go
You may list the plugins of each panel, and check them for known security problems, with this command:

```shell
laravel halogen:doctor --advisories
```

This check compares the version of each plugin with a list of known problems. A plugin inside your own application has no version, so the command can't check it. The same is true for a module that a `replace` line reads from a directory.
:::

:::php
Composer checks the packages of your application for known security problems, and plugins are among them:

```shell
composer audit
```

A plugin that Composer installs from a directory has no published version, so the command can't check it.

To see which plugins your panels use, with their versions, run `php artisan halogen:doctor`.
:::

After you install a plugin, log in as users with different roles. Check that each one sees only what they should. With Stock alerts, an admin sees the number of products:rust[ and may download the list]:go[ and may download the list]. The rest of the team sees no number:rust[, and gets a `403` at the address of the download]:go[, and gets a `403` at the address of the download].

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Plugin | `plugin` | `Plugins` | `plugins` | Add a plugin with its default settings. |
| Plugin with settings | `plugin_with` | `Plugins` | `plugins` | Add a plugin that you configured. |
