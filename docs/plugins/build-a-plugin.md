---
title: Building a Plugin
description: Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.
---

## Introduction

A plugin collects parts of a panel that belong together. Write one when more than one panel needs the same feature, or when you want to share it with other people.

A plugin receives the panel and calls the same methods on it as you do. If you know how to add something to your panel, you know how to add it in a plugin. A few settings, mostly about safety, are [left to the application](#changing-the-settings-of-the-panel).

This page builds Stock alerts. It counts the products that are running low, shows the number in the sidebar, and lets an admin download the list.

## Creating the plugin

This command writes a plugin into your application:rust[ and adds it to your panel]:go[ and adds it to your panel]:

:::rust
```shell
laravel make:halogen-plugin StockAlerts --element
```
:::

:::go
```shell
laravel make:halogen-plugin StockAlerts --element
```
:::

:::php
```shell
php artisan make:halogen-plugin StockAlerts --element
```
:::

With `--element`, its component is a [custom element](../customization/custom-elements.md). Leave the option out to write a component for the panel's renderer, in React, Vue or Svelte.

:::php
Then add the plugin to the panel yourself, with the line that the command prints:

```text
->plugins([StockAlerts::make()])
```
:::

The plugin shows its element at the end of the sidebar. It names its JavaScript file and lists the element in it:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/plugins/stock_alerts.go#extending/build-a-plugin/2]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Generated/StockAlerts.php#extending/build-a-plugin/2]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

Every plugin has these parts:

- :rust[`ID`]:go[`ID`]:php[`id`] is a name that no other plugin on the panel has. Use lowercase words with hyphens.
- :rust[`SCHEMA`]:go[`Schema`]:php[`schema`] is the version of Halogen's data format that your JavaScript was built for. The command fills it in. If Halogen moves to another version, the application doesn't start until you update the plugin.:php[ A plugin without JavaScript may return `Panel::SCHEMA`.]
- :rust[`register`]:go[`Register`]:php[`register`] receives the panel and adds your content to it.

:::rust
`Config` is the type of the [settings](#adding-settings). Use `()` if there are none.
:::

## Adding the content [#registration]

The finished plugin adds a notice, a page to download the list and its own JavaScript.:go[ It already counts with `lowOnStock` and lists a second component. Both need a table that you [add below](#keep-a-products-reorder-point), so write that part too before you start the application.]:php[ It already counts with `lowOnStock` and lists a second component. Both need a table that you [add below](#keep-a-products-reorder-point), so write that part too before you start the application.]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/3]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/app/Admin/Plugins/StockAlerts.php#extending/build-a-plugin/3]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

::include[../../php/examples/shop/app/Admin/Plugins/DownloadLowStock.php#extending/build-a-plugin/3]{meta='title="app/Admin/Plugins/DownloadLowStock.php"'}

:::php
The number of units comes from a [setting](#adding-settings), so create that file too.

The name of every route in a panel starts with `halogen.` and the ID of the panel. `CurrentPanel::id()` returns the ID of the open panel, so the plugin works in any of your panels.
:::

The [render hook](../customization/render-hooks.md) checks the policy before it shows the notice, and the download checks it again. A user can open the address of the download directly, so hiding the notice isn't enough.

### Drawing the notice

The element that the command wrote only shows a fixed text. Change :rust[`stock_alerts/dist/stock-alerts-notice.js`]:go[`stock_alerts/dist/stock-alerts-notice.js`]:php[`resources/halogen/stock-alerts/stock-alerts-notice.js`] to draw the values that the server sends:

```js {title="stock-alerts-notice.js"}
class StockAlertsNotice extends HTMLElement {
    #props;

    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.replaceChildren();
        const { count, threshold, url } = this.#props;
        if (count === 0) return;

        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'stock-alerts-notice';
        notice.append(`${count} products have fewer than ${threshold} units. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.textContent = 'Download the list';
    }
}

customElements.define('stock-alerts-notice', StockAlertsNotice);
```

Describe the same values in the JSON Schema, which your tests check them against:

```json {title="resources/js/halogen/stock-alerts-notice.schema.json"}
{
  "title": "StockAlertsNoticeProps",
  "type": "object",
  "properties": {
    "count": { "type": "integer" },
    "threshold": { "type": "integer" },
    "url": { "type": "string" }
  },
  "required": ["count", "threshold", "url"],
  "additionalProperties": false
}
```

The command doesn't write a stylesheet. Create the one that the plugin lists in the same directory. :rust[The application doesn't start without it:]:go[The application doesn't start without it:]:php[If it is missing, `php artisan optimize` fails, and the panel shows an error while `APP_DEBUG` is on:]

```css {title="stock-alerts.css"}
.stock-alerts-notice {
    padding: 0.5rem 1rem;
    color: var(--muted-foreground);
}
```

### Finding the right method

These are the methods that plugins use most:

| To add | Rust | Go | PHP |
|---|---|---|---|
| [Resources](../resources/index.md) and [pages](../panels/custom-pages.md) | `resource`, `page`, `custom_page` | `Resources`, `Pages`, `CustomPages` | `resources`, `pages` |
| [Links and groups](../panels/navigation.md) in the sidebar | `navigation_item`, `navigation_group`, `navigation_groups` | `NavigationItems`, `NavigationGroups` | `navigationItems`, `navigationGroups` |
| [Content on existing pages](../customization/render-hooks.md) | `render_hook`, `render_hook_with` | `RenderHooks` | `renderHooks` |
| [JavaScript and CSS](../customization/custom-components.md#registering-the-component) | `asset_module`, `stylesheet` | `AssetModules`, `Stylesheet` | `assetModules`, `stylesheet` |
| [Widgets](#adding-a-widget) on the dashboard | `widget`, `widget_with` | `Widgets` | `widgets` |
| [Columns, filters and actions](../resources/listing-records.md#extend-several-lists) on many lists | `resources_with` | `ResourcesFunc` | `resourcesUsing` |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` | `routes`, `authenticatedRoutes` |
| [Permissions](../users/authorization.md#answering-before-the-policies) | `authorize_with` | `AuthorizeFunc` | `authorizeUsing` |
| [Second factors](../users/multi-factor-authentication.md#writing-your-own-factor) | `multi_factor_authentication_provider` | `MultiFactorAuthenticationProvider` | |

:::rust
Only call methods of the panel in `register`. Halogen also runs it once with the default settings, before it reads the environment, to find the plugins that yours adds. Don't write files or send requests there.
:::

:::go
The panel calls `Register` as soon as you pass the plugin to `Plugins`, in the order that you list them.
:::

:::php
The panel calls `register` as soon as you pass the plugin to `plugins`, in the order that you list them. This happens on each request, so don't run queries or send requests in it. Use a function such as `propsUsing`, which only runs on the pages that show the component.

A plugin can't turn on a second factor. Put the factor's class in your package, and let the application add it.
:::

### Adding to the lists of the panel

A plugin may add a column, a filter or an action to resources that it didn't write. Use :rust[`resources_with`]:go[`ResourcesFunc`]:php[`resourcesUsing`], and choose the resources by their slug. This one marks the products that sold out:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/resources-with]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/lists/stock_alerts.go#extending/build-a-plugin/resources-with]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Lists/StockAlerts.php#extending/build-a-plugin/resources-with]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

:rust[Halogen calls the function once for each resource when the application starts, after every plugin has added its own.]:go[Halogen calls the function once for each resource when the application starts, after every plugin has added its own.]:php[Halogen calls the function for each resource whenever a page needs its columns or actions, so don't run queries in it.] The user must still be allowed to open the list.

The second argument has these methods for a plugin. [Extending several resources](../resources/listing-records.md#extend-several-lists) shows each of them:

| To add | Rust | Go | PHP |
|---|---|---|---|
| A column or a filter | `add_column`, `add_filter` | `AddColumn`, `AddFilter` | `addColumns`, `addFilters` |
| A button on each row or above a record | `add_record_action`, `add_record_header_action` | `AddRecordAction`, `AddRecordHeaderAction` | `addRecordActions`, `addRecordHeaderActions` |
| A button above the list or for the selection | `add_header_action`, `add_bulk_action` | `AddHeaderAction`, `AddBulkAction` | `addHeaderActions`, `addBulkActions` |

Names must be unique on each list. If another plugin may use the same word, start yours with the name of your plugin.

### Offering a resource to AI

The [assistant and AI apps](../ai-and-api/resource-access.md) can't use the resources of your plugin until the application opens them. In the resource's :rust[`ai`]:go[`AI`]:php[`ai`] method, name everything that may be useful to AI, including writes and actions. The application then opens [all of it at once](../ai-and-api/resource-access.md#opening-the-resource-of-a-plugin), so list it in your README. Without the method, the application opens reading.

The application doesn't start if your plugin calls :rust[`open_to_ai`]:go[`OpenToAI`]:php[`openToAi`] itself.

## Letting the panel choose

A plugin may have methods of its own, so that each panel can use it differently. Stock alerts has one for the place of the notice:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/admin/panel.go#extending/build-a-plugin/4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Configured/AdminPanelProvider.php#extending/build-a-plugin/4]{meta='title="app/Providers/AdminPanelProvider.php"'}

Give such a setting a default, so that the plugin also works without it. The Catalog links plugin lets each panel choose a sidebar group for its Storefront link:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-1]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/links/catalog_links.go#extending/build-a-plugin/reference-1]{meta='title="admin/plugins/catalog_links.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Links/CatalogLinks.php#extending/build-a-plugin/reference-1]{meta='title="app/Admin/Plugins/CatalogLinks.php"'}

::include[../../php/examples/shop/docs/app/Plugins/Links/AdminPanelProvider.php#extending/build-a-plugin/reference-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Placing pages in the sidebar

If your plugin has resources or pages, let the panel put them in a [group or a cluster](../panels/navigation.md#clusters). :rust[`Placement` keeps that choice for you:]:go[`Placement` keeps that choice for you:]:php[Keep that choice on the plugin, and take the plugin in the constructor of your resource:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/placement]{meta='title="src/admin/plugins/tag_manager.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/placement/tag_manager.go#extending/build-a-plugin/placement]{meta='title="admin/plugins/tag_manager.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Placement/TagManager.php#extending/build-a-plugin/placement]{meta='title="app/Admin/Plugins/TagManager.php"'}

::include[../../php/examples/shop/docs/app/Plugins/Placement/TagResource.php#extending/build-a-plugin/placement]{meta='title="app/Admin/Plugins/TagResource.php"'}

:::rust
A resource receives the placement as its configuration. The `configuration` in its attribute names the type, `with_configuration` gives it a value, and `configured_resource` adds the result to the panel. For a page, use `page_with` or `custom_page_with` and call `placement` in its function.
:::

:::go
Resources, pages and custom pages all have a `Placement` method, which takes a pointer to it.
:::

:::php
A page or a dashboard of your plugin may take the plugin in its constructor in the same way.
:::

If the panel sets both, the cluster wins. :rust[`sidebar_group` returns the group for your other links, or `None` when there isn't one. For a cluster, it returns the group that the cluster is in.]:go[`SidebarGroup` returns the group for your other links, or an empty `i18n.Label` when there isn't one. For a cluster, it returns the group that the cluster is in.]:php[Your other links can't be in the cluster, so put them in the group that the cluster is in. `Cluster::of` returns the cluster, and its `navigationGroup` method returns that group.]

:::go
If your plugin builds on another one, `panel.HasPlugin[*plugins.StockAlerts]()` tells you in `Register` whether the panel already added it. `panel.PluginIDs()` returns the IDs of all of them.
:::

:::php
If your plugin builds on another one, `$panel->hasPlugin('stock-alerts')` tells you in `register` whether the panel already added it.
:::

### Reading the plugin during a request [#reading-the-plugin]

Your routes and pages may need the settings of the open panel. :rust[Read the plugin with `halogen::plugin`:]:go[Read the plugin with `halogen.PluginOf`:]:php[Name the plugin as a parameter, and Laravel gives you the one of the open panel:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-2]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/reading/catalog_links.go#extending/build-a-plugin/reference-2]{meta='title="admin/plugins/catalog_links.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Reading/CatalogLinks.php#extending/build-a-plugin/reference-2]{meta='title="app/Admin/Plugins/CatalogLinks.php"'}

::include[../../php/examples/shop/docs/app/Plugins/Reading/ShowGroup.php#extending/build-a-plugin/reference-2]{meta='title="app/Admin/Plugins/ShowGroup.php"'}

:::rust
Code that can't wait, such as the data of a component as it serializes, calls `halogen::plugin_now` instead. It returns `None` where no panel is open.
:::

These functions tell you more about the request:

:::rust
- `halogen::user_name` returns the name of a user, as the panel shows it.
- `halogen::record_links` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- `halogen::i18n::locale` returns the language of the page.
- `halogen::tenancy::id` returns a text that names the open [tenant](../users/tenancy.md), such as `Store:3`.
- `halogen::tenancy::key_as::<i64>()` returns its key alone, for a query. You don't need to know the model of the tenant. If you do, `tenancy::key::<Store>()` returns the key in the type of the model.
:::

:::go
- `halogen.UserNameOf` returns the name of a user, as the panel shows it.
- `halogen.RecordLinks` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- `i18n.Locale` returns the language of the page.
- `tenancy.ID` returns a text that names the open [tenant](../users/tenancy.md), such as `Store:3`.
- `tenancy.Key[int64](ctx)` returns its key alone, for a query. You don't need to know the model of the tenant.
:::

:::php
- `CurrentPanel::id()` returns the ID of the open panel, and `CurrentPanel::is('admin')` compares it.
- The `of` method of `UserNames` returns the name of a user, as the panel shows it.
- `app()->getLocale()` returns the language of the page.
- The `of` method of `RecordLinks` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- The `get` method of `CurrentTenant` returns the open [tenant](../users/tenancy.md), or `null` if there is none. Name `CurrentTenant` as a parameter to receive it.
:::

### Reading records as the user

If your plugin shows records of a resource that it didn't write, don't query the table yourself. Ask the panel for the records that the user may see:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/records]{meta='title="src/admin/pending_orders.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/orders.go#reference/panel-methods/records]{meta='title="admin/pending_orders.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Reading/PendingOrders.php#reference/panel-methods/records]{meta='title="app/Admin/PendingOrders.php"'}

:::rust
`halogen::panel` returns the open panel. `records` takes a user and the slug of a resource. It follows the policy of the resource, and only returns records of the open tenant.
:::

:::go
`halogen.For[models.User]().CurrentPanel(ctx)` returns the open panel. `Records` takes a user and the slug of a resource. It follows the policy of the resource, and only returns records of the open tenant.
:::

:::php
`UserRecords::of` takes the class of a resource and a user. It follows the policy of the resource, and only returns records of the open tenant.
:::

### Changing records as the user

To change a record for the user, read it first and pass its version to :rust[`update`]:go[`Update`]:php[`update`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/write-records]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/writing/stock_alerts.go#extending/build-a-plugin/write-records]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Writing/ArchiveProduct.php#extending/build-a-plugin/write-records]{meta='title="app/Admin/ArchiveProduct.php"'}

This does what a save on the edit page does. The policy decides, the form's rules check the values, the [hooks](../resources/lifecycle-hooks.md) run and the [activity log](../resources/activity-log.md) names the user. Give only the fields that you change, by their names in the form. The others stay as they are.

If somebody saved the record after you read it, the update is refused:rust[ with `ResourceError::Stale`]:go[ with a `*halogen.StaleRecordError`]:php[ with a `ConflictHttpException`]. Without a version, it replaces what they wrote.

:rust[`create` and `delete`]:go[`Create` and `Delete`]:php[`create` and `delete`] work the same way, and :rust[`run`]:go[`Run`]:php[`run`] runs one of the resource's actions. To find out whether a call would be allowed without changing anything, use :rust[`check_create`, `check_update`, `check_delete` or `check_run`]:go[`CheckCreate`, `CheckUpdate`, `CheckDelete` or `CheckRun`]:php[`checkCreate`, `checkUpdate`, `checkDelete` or `checkRun`]. Show your button only if the answer is yes. These calls can't upload a file, and can't run an action that asks for a password.

## Adding settings

Some settings belong to the application and not to one panel, such as the number of units at which stock is low. Read those from the environment:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-4]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/settings/stock_alerts.go#extending/build-a-plugin/reference-4]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/config/stock-alerts.php#extending/build-a-plugin/reference-4]{meta='title="config/stock-alerts.php"'}

:::rust
Set `Config` to this type, and the panel passes it to `register` and `boot`.
:::

:::go
`Install` is optional. The application calls it once, even if several panels use the plugin. Read the settings later with `laravel.ServicesOf`.
:::

:::php
Read it with `config()->integer('stock-alerts.threshold')`. Don't call `env` in the plugin itself, because it returns nothing once you [cache the configuration](https://laravel.com/docs/configuration#configuration-caching).
:::

### Registering migrations and services

A plugin in a :rust[crate]:go[module]:php[package] of its own may also bring migrations, listeners and commands. :rust[Add a service provider in `providers`:]:go[Register them in `Install`:]:php[Register them in a service provider:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-5]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/banner/plugin.go#extending/build-a-plugin/reference-5]{meta='title="go/plugin.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Services/Package/MaintenanceBannerServiceProvider.php#extending/build-a-plugin/reference-5]{meta='title="php/src/MaintenanceBannerServiceProvider.php"'}

:::rust
Laravel registers each type of provider once, even if several panels use the plugin.

Halogen builds the forms of your resources and actions together with the panel, before any provider registers its services. A form can't wait for a service, so keep what it reads, such as a list of carriers, in a `static` with [`LazyLock`](https://doc.rust-lang.org/std/sync/struct.LazyLock.html). The options of a select may come from a service, because the function that you pass to [`options_with`](../forms/select.md#options-that-depend-on-another-field) runs during the request.

If your plugin adds another plugin only when a setting is on, always add the other plugin's providers in `providers`. Halogen looks for them with your default settings, so it can't find them in `register`.
:::

:::php
This is an ordinary [Laravel package](https://laravel.com/docs/packages). `mergeConfigFrom` gives the application your settings, and the application may change them in a file of the same name. Laravel finds the provider by itself if `composer.json` names it. The [command that writes a package](publish-a-plugin.md#creating-the-package) does this for you.
:::

### Deleting old rows

If your plugin writes a row each time something happens, its table grows until somebody deletes the old ones. Delete them in the panel's [cleanup](../production/queues-and-files.md#schedule-halogenprune) using the :rust[`on_prune`]:go[`OnPrune`]:php[`onPrune`] method. Say that Stock alerts keeps a row for each email that it sent:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/on-prune]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/pruning/stock_alerts.go#extending/build-a-plugin/on-prune]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Pruning/StockAlerts.php#extending/build-a-plugin/on-prune]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

The function returns how many rows it deleted, and `halogen:prune` prints that number with your name for them, such as "Deleted 12 stock alert emails". :go[The panel's own hourly cleanup runs the function too. ]If the function fails, the command reports the error and goes on with the rest.

The function runs once for each panel that has the plugin. If two panels keep the rows for a different time, the shorter one decides.

### Calling an address that a user typed

If an admin may type the address of another service in your settings, such as where to send a notice, check that it is on the public internet. Otherwise a typed address could reach a server inside your own network. Check it when the admin saves it, and again before each request:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/typed-address]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/calling/stock_alerts.go#extending/build-a-plugin/typed-address]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Calling/LowStockNotice.php#extending/build-a-plugin/typed-address]{meta='title="app/Admin/Plugins/LowStockNotice.php"'}

:rust[`public_network::check` returns an `AddressError`]:go[`publicnetwork.Check` returns an error]:php[`PublicNetwork::check` throws an `AddressRefused`] that tells you what is wrong, so that you can show it below the field:

| :rust[Error]:go[Error]:php[Its `problem`] | The address |
|---|---|
| :rust[`NotUrl`]:go[`ErrNotURL`]:php[`AddressProblem::NotUrl`] | Isn't a URL with a host. |
| :rust[`NotHttps`]:go[`ErrNotHTTPS`]:php[`AddressProblem::NotHttps`] | Doesn't start with `https`. |
| :rust[`NotPublic`]:go[`ErrNotPublic`]:php[`AddressProblem::NotPublic`] | Is a private, local or reserved IP address, or writes its host as a number. |
| :rust[`UserInfo`]:go[`ErrUserInfo`]:php[`AddressProblem::UserInfo`] | Holds a user name or a password. |

:rust[`public_network::transport` prepares Laravel's HTTP client for the request.]:go[`publicnetwork.Transport` makes the connections. Keep it in a variable, so that your requests share them.]:php[`PublicNetwork::options` prepares Laravel's HTTP client for the request.] It looks up the host, refuses it if one of its addresses isn't public, and connects to the address that it looked up. It uses no proxy, and the answer to a redirect is the redirect itself:go[ because of `NoRedirect`].

For a service inside your network, let the application name its host. :rust[Both functions take the list of allowed hosts as their last argument.]:go[Both functions take the allowed hosts as their last arguments.]:php[Both methods take the list of allowed hosts as their last argument.] An allowed host may be private and may use `http`.

### Checking the settings at startup

:rust[The `boot` method runs when the application starts. Return an error to stop it, for example when a setting makes no sense or the plugin can't work with the panel:]:go[The `Boot` method runs when the application starts. Return an error to stop it, for example when a setting makes no sense or the plugin can't work with the panel:]:php[A function that you pass to `onBoot` runs when the application starts. Throw an exception to stop it, for example when a setting makes no sense or the plugin can't work with the panel:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-12]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/boot/stock_alerts.go#extending/build-a-plugin/reference-12]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Boot/StockAlerts.php#extending/build-a-plugin/reference-12]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

:::go
If you only want to check the values that the panel set on the plugin, write a `CheckSettings` method that returns an error. It needs neither the application nor the panel.
:::

:::php
The function runs on each request and for each `artisan` command, so keep it quick and don't run queries in it.
:::

The :rust[`AnyPanel`]:go[`PanelInfo`]:php[`PanelInfo`] value describes the finished panel. You may use it to check that the panel has a resource which yours needs:rust[, or that another plugin is there]:go[, or that another plugin is there]. It holds these values:

| To read | Rust | Go | PHP |
|---|---|---|---|
| Its name and address | `id`, `path`, `domain` | `ID`, `Path`, `Domain`, `BrandName` | `id`, `path`, `domain` |
| What draws it | `renderer` | `Renderer` | |
| Who logs in | `has_guard` | `HasGuard` | `guard` |
| Its languages | `locale`, `locales` | `Locale`, `Locales` | `locale`, `locales` |
| The languages of its records | `content_locales` | `ContentLocales` | `contentLocales` |
| Its tenants | `has_tenancy`, `tenant_model` | `HasTenancy`, `TenantModel` | `tenant` |
| Its resources | `resources`, `has_resource` | `Resources`, `HasResource` | `resources` |
| Its pages | | | `pages` |
| Its plugins | `plugin_ids`, `has_plugin` | `Plugins`, `HasPlugin` | |

:::php
`domain` is `null` for a panel that answers on every host. `tenant` is the class of the tenant's model, or `null`. `resources` and `pages` are lists of classes.
:::

:::go
`panel.Info()` returns the same value outside `Boot`. In `Register`, it only has what was added so far.
:::

The application may check its own panel in the same way, using [:rust[`on_boot`]:go[`OnBoot`]:php[`onBoot`]](../panels/index.md#running-code-when-the-panel-starts). :rust[That function runs after the plugins have started.]:go[That function runs after the plugins have started.]:php[These functions run in the order that you add them.]

## Adding JavaScript to the plugin

Many plugins need none. If yours stores a value for each record, first try a field of the panel, such as a [tags input](../forms/tags-input.md#store-related-values) or a [checkbox list](../forms/checkbox-list.md#store-related-values), with a [related value](../customization/custom-components.md#storing-a-value-in-another-table) that loads and saves it. The field looks and works like every other one, in every renderer. If no field fits, write a [custom element](../customization/custom-elements.md).

A plugin carries its built files :rust[inside the crate]:go[inside the module]:php[with its code], so the application has nothing to copy to `public`. :rust[Embed the directory]:go[Embed the directory]:php[Name the directory that they are in], and name the file that registers your components:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/embedded/module.go#extending/asset-modules/2]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Snippets.php#extending/asset-modules/2]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

The :rust[second]:go[second]:php[first] value is the directory in the address, so these files are at `/vendor/stock-alerts/`. Use your plugin's ID, so that no other module has the same name. The directory can't be `halogen` or start with `halogen-`.

:::php
In a package, name the directory with `__DIR__.'/../dist'`. Anyone may read the files in it, so keep only what the browser needs there.
:::

In a plugin, :rust[`schema`]:go[`Schema`]:php[`schema`] is required. Give it the same number as the plugin. The panel loads the file on the pages that use one of its components. If the module lists none, the panel loads it on every page.

### Bundling a library

An element in plain JavaScript needs no build. If yours imports a library, such as [Lit](../customization/custom-elements.md#using-a-library) or one that draws maps, build it into your module. Install the library and Vite in the directory of your sources:

```shell
npm install --save-dev lit vite
```

Then name the file that registers your elements, and leave out the two packages that the panel shares:

```ts {title="ui/vite.config.ts"}
import { defineConfig, esmExternalRequirePlugin } from 'vite';

export default defineConfig({
    plugins: [esmExternalRequirePlugin({ external: ['@halogenhq/core', '@halogenhq/core/registry'] })],
    define: { 'process.env.NODE_ENV': '"production"' },
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: {
            entry: 'src/stock-alerts.js',
            formats: ['es'],
            fileName: () => 'stock-alerts.js',
            cssFileName: 'style',
        },
    },
});
```

`define` is for libraries that read `process.env.NODE_ENV`, which a browser doesn't have. If you import CSS, it goes to `style.css`, which you [load with the JavaScript](#styling-the-plugin). The build needs Vite 8 or later.

`npx vite build` writes the module to `dist`, with a file of its own for each element that you import when a page needs it. Ship the whole directory. `licenses.md` holds the licenses of the packages in it, which most of them ask you to include. The [element contract](../shared/element-contract.md#building-with-vite) explains the other settings.

### Styling the plugin

To load CSS files together with the JavaScript, list them with :rust[`stylesheets`]:go[`Stylesheets`]:php[`stylesheets`]. If you use Tailwind classes, import this file, which has the panel's colors and sizes but none of its styles:

```css {title="ui/plugin.css"}
@import '@halogenhq/core/plugin.css';
@source './src';
```

Compile it and put the result beside your JavaScript. :rust[If a file that you list is missing, the application doesn't start.]:go[If a file that you list is missing, the application doesn't start.]:php[If a file that you list is missing, `php artisan optimize` fails, and the panel shows an error while `APP_DEBUG` is on.]

### Supporting more than one renderer

A custom element works in every panel. If you also have a component for one renderer, such as one that uses its [panel controls](../customization/panel-controls.md), add both. Give each module the ID of its renderer, which is `react`, `vue` or `svelte`, and the panel loads the ones that are made for it. Here, the notice has a component for React and a custom element:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/targets/stock_alerts.go#extending/asset-modules/5]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Targets/StockAlerts.php#extending/asset-modules/5]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

A panel that uses Vue or Svelte loads the custom element. To give it a component too, write one in that framework, build it into a file of its own and add a module with its ID.

If the plugin has a module for the panel's renderer, the panel skips all of the plugin's custom elements. The modules for that renderer must then list every component that the plugin shows.

## Storing data for a record [#keep-a-products-reorder-point]

Your team may want a different limit for some products. The products table belongs to the application, so the plugin keeps the number in a table of its own:

::include[../../rust/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"'}

::include[../../go/examples/shop/database/migrations/stock_alert_reorder_points.go#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/stock_alert_reorder_points.go"'}

::include[../../php/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.php#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.php"'}

:go[Add the migration to `All` in `database/migrations/migrations.go`. ]Then create the table:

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

A related value loads and saves that number with the product. [Custom Components](../customization/custom-components.md#storing-a-value-in-another-table) shows its code and the form field. The field has a component of its own, `StockAlertsReorderPoint`. Register it in the JavaScript file, and list it in the plugin's asset module:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-component]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/reorder-component]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/app/Admin/Plugins/StockAlerts.php#extending/build-a-plugin/reorder-component]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

:::php
The test of a plugin needs a JSON Schema for every component that it shows, also for one without settings:

```json {title="resources/js/halogen/stock-alerts-reorder-point.schema.json"}
{
  "title": "StockAlertsReorderPointProps",
  "type": "object",
  "additionalProperties": false
}
```
:::

The count then uses the limit of the product, or the setting if the product has none:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-low-on-stock]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/reorder-low-on-stock]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/app/Admin/Plugins/StockAlerts.php#extending/build-a-plugin/reorder-low-on-stock]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

## Adding a widget

A widget that you add in :rust[`register`]:go[`Register`]:php[`register`] appears on the :rust[dashboard of the panel]:go[dashboard of the panel]:php[[home page](../widgets/dashboards.md) of the panel, after its own widgets]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-9]{meta='title="src/admin/plugins/stock_alerts.rs" preview="A stat card labelled Out of stock showing 3."'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/widgets/stock_alerts.go#extending/build-a-plugin/reference-9]{meta='title="admin/plugins/stock_alerts.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Widgets/OutOfStock.php#extending/build-a-plugin/reference-9]{meta='title="app/Admin/Plugins/OutOfStock.php"'}

::include[../../php/examples/shop/docs/app/Plugins/Widgets/StockAlerts.php#extending/build-a-plugin/reference-9]{meta='title="app/Admin/Plugins/StockAlerts.php"'}

:rust[Use `widget_with` to set options of the widget, such as who may see it: `panel.widget_with::<OutOfStock>(|widget| widget.visible_for(ProductPolicy::create))`.]:go[Options such as `VisibleFor` belong to the value that `widgets.New` returns.]:php[Pass the widget itself to set its options, such as who may see it: `OutOfStock::make()->visibleFor('create', Product::class)`.]

:::php
If the panel has no dashboard as its home page, the widget doesn't appear anywhere. Say in your README that the plugin needs one.
:::

If a dashboard already shows the same figures, it may leave your widget out using :rust[`without`]:go[`WithoutPanelWidgets`]:php[`withoutPanelWidgets`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-10]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/dashboard/dashboard.go#extending/build-a-plugin/reference-10]{meta='title="admin/dashboard.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Widgets/ShopDashboard.php#extending/build-a-plugin/reference-10]{meta='title="app/Admin/Dashboards/ShopDashboard.php"'}

## Adding a public page

Use :rust[`authenticated_routes`]:go[`AuthenticatedRoutes`]:php[`authenticatedRoutes`] for a route that needs a user. For a route that anyone may open, use :rust[`routes`]:go[`Routes`]:php[`routes`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-14]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/routes/panel.go#extending/build-a-plugin/reference-14]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Snippets.php#extending/build-a-plugin/reference-14]{meta='title="app/Providers/AdminPanelProvider.php"'}

Guests can read everything that such a route returns, so it must not depend on who is logged in.

## Supporting any user model

:rust[The plugins above only work with the `User` of one application. If yours doesn't read anything from the user, accept every type:]:go[The plugins above only work with the `User` of one application. If yours doesn't read anything from the user, accept every type:]:php[Another application may have a user model of its own. If your plugin names no class of your application, it works in all of them:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-15]{meta='title="src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/statuslink/plugin.go#extending/build-a-plugin/reference-15]{meta='title="go/plugin.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Status/StatusLink.php#extending/build-a-plugin/reference-15]{meta='title="php/src/StatusLink.php"'}

[Publishing a Plugin](publish-a-plugin.md#make-it-generic-over-the-applications-user) shows what to do when you need to ask the user something.

## Changing the settings of the panel

Some settings of a panel add up. Every plugin may add links, groups and addresses for the [content security policy](../production/security.md#csp):

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-7]{meta='title="src/admin/plugins/supplier_catalog.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/supplier/supplier_catalog.go#extending/build-a-plugin/reference-7]{meta='title="admin/plugins/supplier_catalog.go"'}

::include[../../php/examples/shop/docs/app/Plugins/Supplier/SupplierCatalog.php#extending/build-a-plugin/reference-7]{meta='title="app/Admin/Plugins/SupplierCatalog.php"'}

If your plugin shows text, write it in English and ship its translations as [language files](../panels/languages.md#translating-your-own-texts) in a `lang` directory. The application may add a language that you don't have, and change your wording. Users see the English text where theirs is missing.

:::rust
Register the directory with `app.translations(laravel::embed!("lang"))` in the `register` method of the service provider that your plugin adds in `providers`.

Give a text with a number or a name to Halogen as `Label::count` or `Label::with`, so that each user reads it in their own language.
:::

:::go
Give your plugin an `Install(app *laravel.Registrar) error` method and register the embedded files with `app.Translations(files)`.

Give a text with a number or a name to Halogen as `LabelCount` or `LabelWith`, so that each user reads it in their own language.
:::

:::php
Register the directory with `loadJsonTranslationsFrom` in your service provider, as the [example above](#registering-migrations-and-services) does.

Halogen translates a label as it shows the page, so pass the English text. For a text with a number or a name, use `__` or `trans_choice` in a function that runs during the request, such as `propsUsing`. In `register`, the language of the user isn't known yet.
:::

Other settings have one value. A plugin may set one if nobody else does, such as these:

:::rust
- the look: `density`, `colors`, `theme_color` and `without_theme_switcher`
- the menu: `navigation_with` and `without_ui`
- the language: `locale_with`, `on_locale_changed` and `translation_driver`
- the user's name and picture: `user_name_with` and `user_avatar_with`
- forms and logins: `form_defaults` and `timebox`

If the panel or another plugin also sets it, the application doesn't start. For example, a plugin can't choose a `density` if the panel has one.
:::

:::go
- the look: `Density`, `Colors`, `ThemeColor` and `WithoutThemeSwitcher`
- the menu: `NavigationFunc` and `WithoutUI`
- the language: `LocaleFunc`, `OnLocaleChanged` and `TranslationDriver`
- the user's name and picture: `UserNameFunc` and `UserAvatarFunc`
- forms and logins: `FormDefaults`, `Timebox` and `WorkbookImports`

The order matters here. The panel may change a setting after `Plugins`, and its value then wins. If the panel set it before `Plugins`, or another plugin set it, the application doesn't start.
:::

:::php
- the look: `density`, `colors`, `themeColor` and `withoutThemeSwitcher`
- the menu: `navigationUsing`, `sidebar`, `topNavigation` and `withoutNavigation`
- the language and the time: `locale`, `localeUsing`, `translationDriver`, `timezone` and `timezoneUsing`
- the user's name and picture: `userNameUsing` and `userAvatarUsing`
- forms and logins: `formDefaults` and `timebox`

If the panel or another plugin also sets it, the application doesn't start, and the error names both of them. The order doesn't matter. For example, a plugin can't choose a `density` if the panel has one, so let the panel choose with a method of the plugin.
:::

:rust[`timebox`]:go[`Timebox`]:php[`timebox`] is the [least time that a login takes](../users/login.md#make-every-attempt-take-as-long). Set it only if your plugin makes checking a password slower. :rust[`form_defaults`]:go[`FormDefaults`]:php[`formDefaults`] changes [every form of the panel](../forms/fields.md#setting-panel-defaults), and not only the forms of your plugin.

Decisions about safety belong to the application. :rust[The application doesn't start if a plugin calls `guard`, `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock`, `assistant` or `content_security_policy_report_only`.]:go[The application doesn't start if a plugin calls `Guard`, `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock`, `Assistant` or `ContentSecurityPolicyReportOnly`.]:php[The application doesn't start if a plugin sets one of these:]

:::php
- where the panel is and what draws it: `path`, `domain`, `renderer`, `ssr`, `homeUrl` and `withoutUi`
- who gets in, and how: `accessFor`, `guard`, `login`, `registration`, `socialLogin`, `multiFactorAuthentication`, `impersonation`, `tenant` and the other methods for accounts
- what programs and AI may do: `accessTokens`, `api`, `mcp`, `oauth`, `assistant`, and `openToAi` on a resource
- how data is kept safe: `filesDisk`, `allowPublicFilesDisk`, `maxPendingUploadBytes`, `activityLog`, `sessionLock`, `withoutSessionLock`, `withoutHistoryEncryption`, `contentSecurityPolicyReportOnly`, and `contentSecurityPolicy` with `Directive::FrameAncestors`
- the languages of the application: `locales`, `contentLocale` and `onLocaleChanged`

If your plugin needs one of them, ask for it in your README.
:::

## Reacting to changes

A plugin may listen for the [events](../reference/events.md) that the panel sends when a record changes. :rust[By default, a listener runs once the change is saved. If your code must be saved together with the record, use `#[listener(at_dispatch)]`. If it fails, the record isn't saved either.]:go[By default, a listener runs once the change is saved. If your code must be saved together with the record, use `laravel.ListenAtDispatch`. If it fails, the record isn't saved either.]:php[Register the listener with `Event::listen` in your service provider. It runs once the change is saved.]

:::rust
If your plugin lists the background jobs of the application, leave [imports](../resources/importing.md) to Halogen. `halogen::import::is_run` tells you whether a workflow is an import. Don't offer to retry or cancel one, because the panel has its own **Try again** button.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `action::changed(ActionChange::new(..))`, which takes a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.
:::

:::go
If your plugin lists the background jobs of the application, leave [imports](../resources/importing.md) to Halogen. `imports.IsRun` tells you whether a workflow is an import. Don't offer to retry or cancel one, because the panel has its own **Try again** button.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `action.Changed` and `action.NewChange`, which take a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.
:::

:::php
If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `$this->changed(ActionChange::make(..))`, which takes a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.
:::

To follow the actions that run in the background, listen for `QueuedActionStarted` and `QueuedActionEnded`. Both hold the [run's ID, its tenant and its user](../reference/events.md#queued-action-events). :rust[The jobs themselves have names that begin with `halogen.actions.`, so a list of the application's jobs can leave them out.]:go[The jobs themselves have names that begin with `halogen.actions.`, so a list of the application's jobs can leave them out.]:php[The jobs themselves are classes of the `Halogen\Runs` namespace, so a list of the application's jobs can leave them out.]

If an action calls another service, :rust[use `without_database_transactions` on its definition]:go[use `WithoutDatabaseTransactions` on its definition]:php[use `withoutDatabaseTransactions` on its definition]. The database then doesn't stay locked while you wait for an answer. [Actions](../actions/index.md#call-a-service) shows how.

## Testing the plugin [#test-the-plugin]

:rust[`assert_plugin_conforms`]:go[`halogentest.AssertPluginConforms`]:php[`assertPluginConforms`] checks what the application checks at startup. It also compares the fixed data of each component with its JSON Schema.

Data that you load in a function is only known during a request, so check it with :rust[`assert_render_hook_props`]:go[`halogentest.AssertRenderHookProps`]:php[`assertRenderHookProps`, which also returns the data]. Then test your own code, such as who may download the list:

::include[../../rust/examples/shop/tests/admin/stock_alerts_plugin.rs#extending/build-a-plugin/7]{meta='title="tests/admin/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts_test.go#extending/build-a-plugin/7]{meta='title="admin/plugins/stock_alerts_test.go"'}

::include[../../php/examples/shop/tests/Samples/StockAlertsTest.php#extending/build-a-plugin/7]{meta='title="tests/Feature/StockAlertsPluginTest.php"'}

:::rust
A component without a schema file isn't compared.

The test creates a panel for the plugin, with the renderer that you name. If the plugin has modules for more than one renderer, run the test once for each. If yours needs tenants, resources or another ID, build the panel yourself and pass it to `assert_plugin_conforms_in::<StockAlerts, React, _, _>`.

A plugin in a crate of its own also sets `VERSION` and `MANIFEST_DIR`. The first tells `halogen:doctor` which release is installed, and the second tells the test where the JSON Schemas are. Both are `None` by default, which is right for a plugin inside your application.
:::

:::go
The test takes any panel that has the plugin, so you may add tenants or resources first. Its last argument is the directory with the JSON Schemas. The test fails if a component with fixed data has no schema there.
:::

:::php
The first value is the ID of the plugin, and the second is the directory with the JSON Schemas. The test fails if a component with fixed data has no schema there. It checks your `admin` panel, so name another one with `panel: 'suppliers'`. To read the schemas, install `opis/json-schema` as a development dependency.
:::

[Testing Plugins & APIs](../testing/plugins-and-apis.md) shows how to test a plugin on a panel of its own.

## Available methods

These belong to the plugin:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Name | `ID` | `ID` | `id` | Name the plugin. |
| Format | `SCHEMA` | `Schema` | `schema` | Say which version of Halogen's data format it was built for. |
| Content | `register` | `Register` | `register` | Add the content to the panel. |
| Settings | `Config` | `Install` | A file in `config` | Read settings of the application. |
| Services | `providers` | `Install` | A service provider | Register migrations, listeners and commands. |
| Startup | `boot` | `Boot` | `Panel::onBoot` | Stop the application if something is wrong. |
| Own settings | `boot` | `CheckSettings` | `Panel::onBoot` | Check the values that the panel set. |
| Old rows | `Panel::on_prune` | `OnPrune` | `Panel::onPrune` | Delete them when the panel cleans up. |
| Release | `VERSION` | | | Tell `halogen:doctor` the version. |
| Schemas | `MANIFEST_DIR` | An argument of the test | An argument of the test | Say where the JSON Schemas are, for the test. |

These help you write one:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Place | `Placement`, with `cluster` and `navigation_group` | `Placement`, with `Cluster` and `NavigationGroup` | Methods of your own | Let the panel place your pages. |
| Group | `Placement::sidebar_group` | `Placement.SidebarGroup` | `Cluster::of`, with `navigationGroup` | Put other links in the same group. |
| Other plugins | `AnyPanel::has_plugin`, in `boot` | `HasPlugin`, `PluginIDs` | `Panel::hasPlugin` | Check for a plugin that yours builds on. |
| Lists | `resources_with` | `ResourcesFunc` | `resourcesUsing` | Add columns, filters and actions to other resources. |
| Configured resource | `configured_resource`, `with_configuration` | `Placement` | The plugin in its constructor | Add a resource with a setting. |
| Panel | `AnyPanel` | `Info` | `PanelInfo`, in `onBoot` | Read what the panel has. |
| Records | `AnyPanel::records` | `Records` | `UserRecords::of` | Read and change records as the user, with the resource's policy. |
| Typed address | `public_network` | `publicnetwork` | `PublicNetwork` | Call an address that a user typed, on the public internet alone. |
| Current plugin | `halogen::plugin`, `halogen::plugin_now` | `halogen.PluginOf` | A parameter of its class | Read the settings of the open panel. |
| Current panel | `halogen::panel` | `CurrentPanel` | `CurrentPanel::id`, `CurrentPanel::is` | Know which panel is open. |
| Files | `AssetModule::embedded` | `NewEmbeddedAssetModule` | `AssetModule::embedded` | Load JavaScript from the plugin. |
| Styles | `stylesheets` | `Stylesheets` | `stylesheets` | Load CSS with the JavaScript. |
| File format | `schema` | `Schema` | `schema` | Say which version the JavaScript was built for. |
| Renderer | `RendererId` | `RendererID` | `renderer` | Load a file only in the panels of one renderer. |
| Test | `assert_plugin_conforms`, `assert_plugin_conforms_in` | `halogentest.AssertPluginConforms` | `assertPluginConforms` | Check the plugin. |
