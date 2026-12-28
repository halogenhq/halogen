# Installing Plugins

Add a plugin to your panel, change its settings and find out what is wrong when the application doesn't start.

## Introduction

A plugin adds a complete feature to a panel. It may bring its own pages, buttons, widgets and tables, and you add all of them with one line.

The examples on this page use Stock alerts, a small plugin that shows an admin how many products are running low:

```go title="admin/panel.go"
Plugins(plugins.New())
```

You may find plugins that others have published in the [plugin directory](https://halogenhq.dev/plugins). To write your own, read [Building a Plugin](build-a-plugin.md).

## Installing a plugin

Before you install a plugin, check in its documentation that it supports your release of Halogen.

A plugin is a Go module. Add it to your application with `go get` and the path from its documentation. If the module is a directory on your computer, point Go to it and import it in your panel:

```shell
go mod edit -replace github.com/acme/halogen-maintenance-banner/go=./packages/halogen-maintenance-banner/go
go mod tidy
```

Then add the plugin to the panel using the `Plugins` method, as in the first example. A plugin only works in the panel that you add it to. If you have several panels, add it to each one that needs it.

Some plugins need something from your user model, such as a method that says who may publish. Their documentation tells you which methods to write.

If the plugin has tables, create them:

```shell
laravel migrate
```

The plugin brings its own JavaScript and CSS, so there is nothing to build. 

## Changing the settings of a plugin

A plugin has two kinds of settings, and its documentation tells you which one a setting is.

Settings about one panel are methods of the plugin. Call them before you pass the plugin to `Plugins`. Here, the count is above the links of the sidebar and not below them:

```go title="admin/panel.go"
Plugins(plugins.New().RenderHook(schema.RenderHookSidebarNavStart))
```

Settings that differ between your computer and production are environment variables. They are the same for all panels:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=20
```

Stock alerts counts the active products with fewer units than this number. The default is 10, and the application doesn't start if it is below 1. A product may also have a [limit of its own](build-a-plugin.md#keep-a-products-reorder-point), which replaces the setting.

## Placing the pages of a plugin

Many plugins let you choose where their pages appear in the sidebar. By convention, `NavigationGroup` puts them in a [group](../panels/navigation.md#declare-navigation-groups), and `Cluster` puts them in a [cluster](../panels/navigation.md#clusters).

You may also [change the texts](../panels/languages.md#translate-a-plugins-catalog) that a plugin shows, or [hide one of its widgets](build-a-plugin.md#adding-a-widget) from a dashboard.

## Finding problems

The application doesn't start if:

- you added the same plugin twice to one panel, or two plugins have the same ID,
- the plugin was built for another version of Halogen's schema,
- the plugin sets something that your panel or another plugin sets too, such as the favicon,
- the plugin turns off a protection of the panel, which only your application may do,
- the plugin shows a component that its JavaScript for your panel doesn't list.

The message names the plugin and says what to change. If the plugin was built for another schema, update the plugin or Halogen. For a problem inside the plugin, tell its author.

You may list the plugins of each panel, and check them for known security problems, with this command:

```shell
laravel halogen:doctor --advisories
```

This check compares the version of each plugin with a list of known problems. A plugin inside your own application has no version, so the command can't check it. The same is true for a module that a `replace` line reads from a directory.

After you install a plugin, log in as users with different roles, and check that each one sees only what they should. With Stock alerts, an admin sees the number of products and may download the list. The rest of the team sees no number, and gets a `403` at the address of the download.

## Available methods

| Option | Method | Does |
|---|---|---|
| Plugin | `Plugins` | Add a plugin with its default settings. |
| Plugin with settings | `Plugins` | Add a plugin that you configured. |
