---
title: Building a Plugin
description: Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.
type: how-to
api:
  rust: halogen::Plugin
  go: halogenhq.dev/halogen.Plugin
related:
  - plugins/index
  - plugins/publish-a-plugin
  - customization/render-hooks
  - customization/custom-components
  - testing/plugins-and-apis
---

## Introduction

A plugin collects parts of a panel that belong together. Write one when more than one panel needs the same feature, or when you want to share it with other people.

A plugin receives the panel and calls the same methods on it as you do. If you know how to add something to your panel, you know how to add it in a plugin. Only a few settings about safety are [left to the application](#changing-the-settings-of-the-panel).

This page builds Stock alerts. It counts the products that are running low, shows the number in the sidebar, and lets an admin download the list.

## Creating the plugin

This command writes a plugin into your application:rust[ and adds it to your panel]:

```shell
laravel make:halogen-plugin StockAlerts --element
```

With `--element`, its component is a [custom element](../customization/custom-elements.md). Leave the option out to write it in React.

:::go
Then add the plugin to the panel yourself, with the line that the command prints:

```text
.Plugins(plugins.StockAlerts{})
```
:::

The new plugin shows its element at the end of the sidebar. It embeds the JavaScript file and lists the element in it:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/plugins/stock_alerts.go#extending/build-a-plugin/2]{meta='title="admin/plugins/stock_alerts.go"'}

Every plugin has these parts:

- :rust[`ID`]:go[`ID`] is a name that no other plugin on the panel has. Use lowercase words with hyphens.
- :rust[`SCHEMA`]:go[`Schema`] is the version of Halogen's data format that your JavaScript was built for. The command fills it in. If Halogen moves to another version, the application doesn't start until you update the plugin.
- :rust[`register`]:go[`Register`] receives the panel and adds your content to it.

:::rust
`Config` is the type of the [settings](#adding-settings). Use `()` if there are none.
:::

## Adding the content [#registration]

The finished plugin adds a notice, a page to download the list and its own JavaScript. :go[It already counts with `lowOnStock` and lists a second component. Both belong to a table that you [add below](#keep-a-products-reorder-point), so write that part too before you start the application.]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/3]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/3]{meta='title="admin/plugins/stock_alerts.go"'}

The policy is checked twice. The [render hook](../customization/render-hooks.md) checks it before it shows the notice, and the download checks it again. A user can open the address of the download directly, so hiding the notice isn't enough.

### Drawing the notice

The element that the command wrote only shows a fixed text. Change it to draw the values that the server sends:

```js {title="stock_alerts/dist/stock-alerts-notice.js"}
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

The command doesn't write a stylesheet. Create the one that the plugin lists, because the application doesn't start without it:

```css {title="stock_alerts/dist/stock-alerts.css"}
.stock-alerts-notice {
    padding: 0.5rem 1rem;
    color: var(--muted-foreground);
}
```

### Finding the right method

These are the methods that plugins use most:

| To add | Rust | Go |
|---|---|---|
| [Resources](../resources/index.md) and [pages](../panels/custom-pages.md) | `resource`, `page`, `custom_page` | `Resources`, `Pages`, `CustomPages` |
| [Links and groups](../panels/navigation.md) in the sidebar | `navigation_item`, `navigation_group`, `navigation_groups` | `NavigationItems`, `NavigationGroups` |
| [Content on existing pages](../customization/render-hooks.md) | `render_hook`, `render_hook_with` | `RenderHooks` |
| [JavaScript and CSS](../customization/custom-components.md#registering-the-component) | `asset_module`, `stylesheet` | `AssetModules`, `Stylesheet` |
| [Columns, filters and actions](../resources/listing-records.md#extend-several-lists) on many lists | `resources_with` | `ResourcesFunc` |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` |
| [Permissions](../users/authorization.md#answering-before-the-policies) and [second factors](../users/multi-factor-authentication.md#writing-your-own-factor) | `authorize_with`, `multi_factor_authentication_provider` | `AuthorizeFunc`, `MultiFactorAuthenticationProvider` |

:::rust
Only call methods of the panel in `register`. Halogen also runs it once with the default settings, before it reads the environment, to find the plugins that yours adds. Don't write files or send requests there.
:::

:::go
The panel calls `Register` as soon as you pass the plugin to `Plugins`, in the order that you list them.
:::

### Adding to the lists of the panel

A plugin may add a column, a filter or an action to resources that it didn't write. Use :rust[`resources_with`]:go[`ResourcesFunc`], and choose the resources by their slug. This one marks the products that sold out:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/resources-with]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/lists/stock_alerts.go#extending/build-a-plugin/resources-with]{meta='title="admin/plugins/stock_alerts.go"'}

Halogen calls the function once for each resource when the application starts, after every plugin has added its own. The user must still be allowed to open the list.

The second argument has six methods. [Extending several resources](../resources/listing-records.md#extend-several-lists) shows each of them:

| To add | Rust | Go |
|---|---|---|
| A column or a filter | `add_column`, `add_filter` | `AddColumn`, `AddFilter` |
| A button on each row or above a record | `add_record_action`, `add_record_header_action` | `AddRecordAction`, `AddRecordHeaderAction` |
| A button above the list or for the selection | `add_header_action`, `add_bulk_action` | `AddHeaderAction`, `AddBulkAction` |

Names must be unique on each list, so start yours with the name of the plugin if another one may use the same word.

## Letting the panel choose

A plugin may have methods of its own, so that each panel can use it differently. Stock alerts has one for the place of the notice:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/admin/panel.go#extending/build-a-plugin/4]{meta='title="admin/panel.go"'}

Give such a setting a default, so that the plugin also works without it. The Catalog links plugin lets each panel choose a sidebar group for its Storefront link:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-1]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/links/catalog_links.go#extending/build-a-plugin/reference-1]{meta='title="admin/plugins/catalog_links.go"'}

### Placing pages in the sidebar

If your plugin has resources or pages, let the panel put them in a [group or a cluster](../panels/navigation.md#clusters). `Placement` keeps that choice for you:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/placement]{meta='title="src/admin/plugins/tag_manager.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/placement/tag_manager.go#extending/build-a-plugin/placement]{meta='title="admin/plugins/tag_manager.go"'}

:::rust
A resource receives the placement as its configuration. The `configuration` in its attribute names the type, `with_configuration` gives it a value, and `configured_resource` adds the result to the panel. For a page, use `page_with` or `custom_page_with` and call `placement` in its function.
:::

:::go
Resources, pages and custom pages all have a `Placement` method, which takes a pointer to it.
:::

If the panel sets both, the cluster wins. :rust[`sidebar_group`]:go[`SidebarGroup`] returns the group for your other links, or :rust[`None`]:go[an empty `i18n.Label`] when there isn't one. For a cluster, it returns the group that the cluster is in.

:::go
If your plugin builds on another one, `panel.HasPlugin[*plugins.StockAlerts]()` tells you in `Register` whether the panel already added it. `panel.PluginIDs()` returns the IDs of all of them.
:::

### Reading the plugin during a request [#reading-the-plugin]

Your routes and pages may need the settings of the panel that is open. Read the plugin with :rust[`halogen::plugin`]:go[`halogen.PluginOf`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-2]{meta='title="src/admin/plugins/catalog_links.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/reading/catalog_links.go#extending/build-a-plugin/reference-2]{meta='title="admin/plugins/catalog_links.go"'}

Other functions tell you about the request:

- :rust[`halogen::user_name`]:go[`halogen.UserNameOf`] returns the name of a user, as the panel shows it.
- :rust[`halogen::i18n::locale`]:go[`i18n.Locale`] returns the language of the page.
- :rust[`halogen::tenancy::id`]:go[`tenancy.ID`] returns a text that names the open [tenant](../users/tenancy.md), such as `Store:3`.
- :rust[`halogen::tenancy::key_as::<i64>()`]:go[`tenancy.Key[int64](ctx)`] returns its key alone, for a query. You don't need to know the model of the tenant. :rust[If you do, `tenancy::key::<Store>()` returns the key in the type of the model.]

### Reading records as the user

If your plugin shows records of a resource that it didn't write, don't query the table yourself. Ask the panel for the records that the user may see:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#reference/panel-methods/records]{meta='title="src/admin/pending_orders.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/reading/orders.go#reference/panel-methods/records]{meta='title="admin/pending_orders.go"'}

:rust[`halogen::panel`]:go[`halogen.For[models.User]().CurrentPanel(ctx)`] returns the open panel. :rust[`records`]:go[`Records`] takes a user and the slug of a resource. It follows the policy of the resource, and only returns records of the open tenant.

## Adding settings

Some settings belong to the application and not to one panel, such as the number of units at which stock is low. Read those from the environment:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-4]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/settings/stock_alerts.go#extending/build-a-plugin/reference-4]{meta='title="admin/plugins/stock_alerts.go"'}

:::rust
Set `Config` to this type, and the panel passes it to `register` and `boot`.
:::

:::go
`Install` is optional. The application calls it once, even if several panels use the plugin. Read the settings later with `laravel.ServicesOf`.
:::

### Registering migrations and services

A plugin in a :rust[crate]:go[module] of its own may also bring migrations, listeners and commands. :rust[Add a service provider in `providers`:]:go[Register them in `Install`:]

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-5]{meta='title="rust/src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/banner/plugin.go#extending/build-a-plugin/reference-5]{meta='title="go/plugin.go"'}

:::rust
Laravel registers each type of provider once, even if several panels use the plugin.

If your plugin adds another plugin only when a setting is on, always add the other plugin's providers in `providers`. Halogen looks for them with your default settings, so it can't find them in `register`.
:::

### Checking the settings at startup

The :rust[`boot`]:go[`Boot`] method runs when the application starts. Return an error to stop it, for example when a setting makes no sense or the plugin can't work with the panel:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-12]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/boot/stock_alerts.go#extending/build-a-plugin/reference-12]{meta='title="admin/plugins/stock_alerts.go"'}

:::go
If you only want to check the values that the panel set on the plugin, write a `CheckSettings` method that returns an error. It needs neither the application nor the panel.
:::

The :rust[`AnyPanel`]:go[`PanelInfo`] value describes the finished panel.

For example, the code above asks whether the panel has tenants. You may also check that another plugin is there, or that the panel has a resource which yours needs. These are the values that you may read:

| To read | Rust | Go |
|---|---|---|
| Its name and address | `id`, `path`, `domain` | `ID`, `Path`, `Domain`, `BrandName` |
| What draws it | `renderer` | `Renderer` |
| Its languages | `locale`, `locales` | `Locale`, `Locales` |
| Its tenants | `has_tenancy`, `tenant_model` | `HasTenancy`, `TenantModel` |
| Its resources | `resources`, `has_resource` | `Resources`, `HasResource` |
| Its plugins | `plugin_ids`, `has_plugin` | `Plugins`, `HasPlugin` |

:::go
`panel.Info()` returns the same value outside `Boot`. In `Register`, it only has what was added so far.
:::

The application may check its own panel in the same way, using [:rust[`on_boot`]:go[`OnBoot`]](../panels/index.md#running-code-when-the-panel-starts). That function runs after the plugins have started.

## Adding JavaScript to the plugin

A plugin carries its built files inside the :rust[crate]:go[module], so the application has nothing to copy. Embed the directory, and name the file that registers your components:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/2]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/embedded/module.go#extending/asset-modules/2]{meta='title="admin/plugins/stock_alerts.go"'}

The second value is the directory in the address, so these files are at `/vendor/stock-alerts/`. Use your plugin's ID, so that no other module has the same name. The directory can't be `halogen` or start with `halogen-`.

In a plugin, :rust[`schema`]:go[`Schema`] is required. Give it the same number as the plugin. The panel loads the file on the pages that use one of its components. If the module lists none, the panel loads it on every page.

### Styling the plugin

:rust[`stylesheets`]:go[`Stylesheets`] loads CSS files together with the JavaScript. If you use Tailwind classes, import this file, which has the panel's colors and sizes but none of its styles:

```css {title="ui/plugin.css"}
@import '@halogenhq/core/plugin.css';
@source './src';
```

Compile it and put the result beside your JavaScript. If a file that you list is missing, the application doesn't start.

### Supporting more than one renderer

A custom element works in every panel. If you also have a React version that looks better in a React panel, add both. The panel loads the modules that are made for its renderer:

::include[../../rust/examples/shop/docs/extending/src/asset_modules.rs#extending/asset-modules/5]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/docs/extending/asset-modules/targets/stock_alerts.go#extending/asset-modules/5]{meta='title="admin/plugins/stock_alerts.go"'}

If the plugin has a module for the panel's renderer, the panel skips all of the plugin's custom elements. The React modules must then list every component that the plugin shows. The custom elements are used in every other panel.

## Storing data for a record [#keep-a-products-reorder-point]

Your team may want a different limit for some products. The plugin can't add a column to a table that isn't its own, so it keeps the number in a second table:

::include[../../rust/examples/shop/database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"'}

::include[../../go/examples/shop/database/migrations/stock_alert_reorder_points.go#extending/build-a-plugin/reorder-points-table]{meta='title="database/migrations/stock_alert_reorder_points.go"'}

:go[Add the migration to `All` in `database/migrations/migrations.go`. ]Then create the table:

```shell
laravel migrate
```

A related value loads and saves that number with the product. [Custom Components](../customization/custom-components.md#storing-a-value-in-another-table) shows its code and the form field. The field has a component of its own, `StockAlertsReorderPoint`. Register it in the JavaScript file, and list it in the plugin's asset module:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-component]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/reorder-component]{meta='title="admin/plugins/stock_alerts.go"'}

The count then uses the limit of the product, or the setting if the product has none:

::include[../../rust/examples/shop/src/admin/plugins/stock_alerts.rs#extending/build-a-plugin/reorder-low-on-stock]{meta='title="src/admin/plugins/stock_alerts.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts.go#extending/build-a-plugin/reorder-low-on-stock]{meta='title="admin/plugins/stock_alerts.go"'}

## Adding a widget

A widget that you add in :rust[`register`]:go[`Register`] appears on the dashboard of the panel:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-9]{meta='title="src/admin/plugins/stock_alerts.rs" preview="A stat card labelled Out of stock showing 3."'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/widgets/stock_alerts.go#extending/build-a-plugin/reference-9]{meta='title="admin/plugins/stock_alerts.go"'}

:rust[Use `widget_with` to set options of the widget, such as who may see it: `panel.widget_with::<OutOfStock>(|widget| widget.visible_for(ProductPolicy::create))`.]:go[Options such as `VisibleFor` belong to the value that `widgets.New` returns.]

If a dashboard already shows the same figures, it may leave your widget out using :rust[`without`]:go[`WithoutPanelWidgets`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-10]{meta='title="src/admin/dashboard.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/dashboard/dashboard.go#extending/build-a-plugin/reference-10]{meta='title="admin/dashboard.go"'}

## Adding a public page

Use :rust[`authenticated_routes`]:go[`AuthenticatedRoutes`] for a route that needs a user. For a route that anyone may open, use :rust[`routes`]:go[`Routes`]:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-14]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/routes/panel.go#extending/build-a-plugin/reference-14]{meta='title="admin/panel.go"'}

Guests can read everything that such a route returns, so it must not depend on who is logged in.

## Supporting any user model

The plugins above only work with the `User` of one application. If yours doesn't read anything from the user, accept every type:

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-15]{meta='title="src/lib.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/statuslink/plugin.go#extending/build-a-plugin/reference-15]{meta='title="go/plugin.go"'}

[Publishing a Plugin](publish-a-plugin.md#make-it-generic-over-the-applications-user) shows what to do when you need to ask the user something.

## Changing the settings of the panel

Some settings of a panel add up. Every plugin may add links, groups and addresses for the [content security policy](../production/security.md#csp):

::include[../../rust/examples/shop/docs/extending/src/build_a_plugin.rs#extending/build-a-plugin/reference-7]{meta='title="src/admin/plugins/supplier_catalog.rs"'}

::include[../../go/examples/shop/docs/extending/build-a-plugin/supplier/supplier_catalog.go#extending/build-a-plugin/reference-7]{meta='title="admin/plugins/supplier_catalog.go"'}

If your plugin shows text, write it in English and ship its translations as [language files](../panels/languages.md#translating-your-own-texts) in a `lang` directory. The application may add a language that you don't have, and change your wording. Users see the English text where theirs is missing.

:::rust
Register the directory with `app.translations(laravel::embed!("lang"))` in the `register` method of the service provider that your plugin adds in `providers`.
:::

:::go
Give your plugin an `Install(app *laravel.Registrar) error` method and register the embedded files with `app.Translations(files)`.
:::

 Give a text with a number or a name to Halogen as :rust[`Label::count` or `Label::with`]:go[`LabelCount` or `LabelWith`], so that each user reads it in their own language.

Other settings have one value. A plugin may set one of these if nobody else does:

- the look: :rust[`density`, `colors`, `theme_color` and `without_theme_switcher`]:go[`Density`, `Colors`, `ThemeColor` and `WithoutThemeSwitcher`]
- the menu: :rust[`navigation_with` and `without_ui`]:go[`NavigationFunc` and `WithoutUI`]
- the language: :rust[`locale_with`, `on_locale_changed` and `translation_driver`]:go[`LocaleFunc`, `OnLocaleChanged` and `TranslationDriver`]
- the user's name and picture: :rust[`user_name_with` and `user_avatar_with`]:go[`UserNameFunc` and `UserAvatarFunc`]
- forms and logins: :rust[`form_defaults` and `timebox`]:go[`FormDefaults`, `Timebox` and `WorkbookImports`]

:::rust
If the panel or another plugin also sets it, the application doesn't start. For example, a plugin can't choose a `density` if the panel has one.
:::

:::go
The order matters here. The panel may change a setting after `Plugins`, and its value then wins. If the panel set it before `Plugins`, or another plugin set it, the application doesn't start.
:::

Decisions about safety belong to the application. The application doesn't start if a plugin calls :rust[`guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock`, `assistant` or `content_security_policy_report_only`]:go[`GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock`, `Assistant` or `ContentSecurityPolicyReportOnly`].

## Reacting to changes

A plugin may listen for the [events](../reference/events.md) that the panel sends when a record changes. By default, a listener runs once the change is saved. If your code must be saved together with the record, use :rust[`#[listener(at_dispatch)]`]:go[`laravel.ListenAtDispatch`]. If it fails, the record isn't saved either.

If your plugin lists the background jobs of the application, leave [imports](../resources/importing.md) to Halogen. :rust[`halogen::import::is_run`]:go[`imports.IsRun`] tells you whether a workflow is an import. Don't offer to retry or cancel one, because the panel has its own **Try again** button.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with :rust[`action::changed(ActionChange::new(..))`]:go[`action.Changed` and `action.NewChange`], which take a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.

If an action calls another service, use :rust[`without_database_transactions`]:go[`WithoutDatabaseTransactions`] on its definition. The database then doesn't stay locked while you wait for an answer. [Actions](../actions/index.md) shows how.

## Testing the plugin [#test-the-plugin]

:rust[`assert_plugin_conforms`]:go[`halogentest.AssertPluginConforms`] checks what the application checks at startup. It also compares the fixed data of each component with its JSON Schema. Data that you load in a function is only known during a request, so check it with :rust[`assert_render_hook_props`]:go[`halogentest.AssertRenderHookProps`]. Then test your own code, such as who may download the list:

::include[../../rust/examples/shop/tests/stock_alerts_plugin.rs#extending/build-a-plugin/7]{meta='title="tests/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/admin/plugins/stock_alerts_test.go#extending/build-a-plugin/7]{meta='title="admin/plugins/stock_alerts_test.go"'}

:::rust
The comparison with the JSON Schema needs the `contract-checks` feature of `halogen` in your [test dependencies](../testing/index.md). A component without a schema file isn't compared.

The test creates a panel for the plugin. If yours needs tenants, resources or another ID, build the panel yourself and pass it to `assert_plugin_conforms_in::<StockAlerts, React, _, _>`.

A plugin in a crate of its own also sets `VERSION` and `MANIFEST_DIR`. The first tells `halogen:doctor` which release is installed, and the second tells the test where the JSON Schemas are. Both are `None` by default, which is right for a plugin inside your application.
:::

:::go
The test takes any panel that has the plugin, so you may add tenants or resources first. Its last argument is the directory with the JSON Schemas. The test fails if the schema of a component is missing.
:::

[Testing Plugins & APIs](../testing/plugins-and-apis.md) shows how to test a plugin on a panel of its own.

## Available methods

These belong to the plugin:

| Option | Rust | Go | Does |
|---|---|---|---|
| Name | `ID` | `ID` | Name the plugin. |
| Format | `SCHEMA` | `Schema` | Say which version of Halogen's data format it was built for. |
| Content | `register` | `Register` | Add the content to the panel. |
| Settings | `Config` | `Install` | Read settings of the application. |
| Services | `providers` | `Install` | Register migrations, listeners and commands. |
| Startup | `boot` | `Boot` | Stop the application if something is wrong. |
| Own settings | `boot` | `CheckSettings` | Check the values that the panel set. |
| Release | `VERSION` | Not needed | Tell `halogen:doctor` the version. |
| Schemas | `MANIFEST_DIR` | An argument of the test | Say where the JSON Schemas are, for the test. |

These help you write one:

| Option | Rust | Go | Does |
|---|---|---|---|
| Place | `Placement`, with `cluster` and `navigation_group` | `Placement`, with `Cluster` and `NavigationGroup` | Let the panel place your pages. |
| Group | `Placement::sidebar_group` | `Placement.SidebarGroup` | Put other links in the same group. |
| Other plugins | `AnyPanel::has_plugin`, in `boot` | `HasPlugin`, `PluginIDs` | Check for a plugin that yours builds on. |
| Lists | `resources_with` | `ResourcesFunc` | Add columns, filters and actions to other resources. |
| Configured resource | `configured_resource`, `with_configuration` | `Placement` | Add a resource with a setting. |
| Panel | `AnyPanel` | `Info` | Read what the panel has. |
| Records | `AnyPanel::records` | `Records` | Read records as the user. |
| Current plugin | `halogen::plugin` | `halogen.PluginOf` | Read the settings of the open panel. |
| Files | `AssetModule::embedded` | `NewEmbeddedAssetModule` | Load JavaScript from the plugin. |
| Styles | `stylesheets` | `Stylesheets` | Load CSS with the JavaScript. |
| File format | `schema` | `Schema` | Say which version the JavaScript was built for. |
| React only | `RendererId("react")` | `halogen.RendererID("react")` | Load a file only in a React panel. |
| Test | `assert_plugin_conforms`, `assert_plugin_conforms_in` | `halogentest.AssertPluginConforms` | Check the plugin. |
