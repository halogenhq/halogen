# Installing Plugins

Add a plugin to your panel, change its settings and find out what is wrong when the application doesn't start.

## Introduction

A plugin adds a complete feature to a panel. It may bring its own pages, buttons, widgets and tables, and you add all of them with one line.

The examples on this page use Stock alerts, a small plugin that shows an admin how many products are running low:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Plugins\StockAlerts;

->plugins([StockAlerts::make()]);
```

You may find plugins that others have published in the [plugin directory](https://halogenhq.dev/plugins). To write your own, read [Building a Plugin](build-a-plugin.md).

## Installing a plugin

Before you install a plugin, check in its documentation that it supports your release of Halogen.

A plugin is a Composer package. Add it to your application with `composer require` and the name from its documentation. If the package is a directory on your computer, tell Composer where it is first:

```shell
composer config repositories.maintenance-banner path packages/acme-halogen-maintenance-banner
composer require acme/halogen-maintenance-banner:@dev
```

Then add the plugin to the panel using the `plugins` method, as in the first example. A plugin only works in the panel that you add it to. If you have several panels, add it to each one that needs it.

Some plugins need something from your user model, such as a method that says who may publish. Their documentation tells you which interface to write.

If the plugin has tables, create them:

```shell
php artisan migrate
```

The plugin brings its own JavaScript and CSS, so there is nothing to build. Laravel finds its service provider by itself.

## Changing the settings of a plugin

A plugin has two kinds of settings, and its documentation tells you which one a setting is.

Settings about one panel are methods of the plugin. Call them as you add the plugin. Here, the count is above the links of the sidebar and not below them:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Plugins\StockAlerts;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Schema\RenderHook;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->plugins([StockAlerts::make()->renderHook(RenderHook::SidebarNavStart)]);
    }
}
```

Settings that differ between your computer and production are environment variables. They are the same for all panels:

```ini {title=".env"}
STOCK_ALERTS_THRESHOLD=20
```

Stock alerts counts the active products with fewer units than this number. The default is 10, and the application doesn't start if it is below 1. A product may also have a [limit of its own](build-a-plugin.md#keep-a-products-reorder-point), which replaces the setting.

## Placing the pages of a plugin

Many plugins let you choose where their pages appear in the sidebar. By convention, `navigationGroup` puts them in a [group](../panels/navigation.md#declare-navigation-groups), and `cluster` puts them in a [cluster](../panels/navigation.md#clusters).

You may also [change the texts](../panels/languages.md#translate-a-plugins-catalog) that a plugin shows, or [hide one of its widgets](build-a-plugin.md#adding-a-widget) from a dashboard.

## Finding problems

The panel shows an error if:

- you added the same plugin twice to one panel, or two plugins have the same ID,
- the plugin was built for another version of Halogen's schema,
- the plugin sets something that your panel or another plugin sets too, such as the favicon,
- the plugin changes who may log in or where the panel is, which only your application may do,
- the plugin shows a component that its JavaScript for your panel doesn't list. This one is only checked while `APP_DEBUG` is on.

The message names the plugin and says what to change. If the plugin was built for another schema, update the plugin or Halogen. For a problem inside the plugin, tell its author.

Composer checks the packages of your application for known security problems, and plugins are among them:

```shell
composer audit
```

A plugin that Composer installs from a directory has no published version, so the command can't check it.

To see which plugins your panels use, with their versions, run `php artisan halogen:doctor`.

After you install a plugin, log in as users with different roles, and check that each one sees only what they should. With Stock alerts, an admin sees the number of products and may download the list. The rest of the team sees no number, and gets a `403` at the address of the download.

## Available methods

| Option | Method | Does |
|---|---|---|
| Plugin | `plugins` | Add a plugin with its default settings. |
| Plugin with settings | `plugins` | Add a plugin that you configured. |
