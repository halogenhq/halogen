---
title: Build a plugin
description: Build stock alerts for Shop with a sidebar notice that each panel places, an authorized CSV download, each product's reorder point and tests.
type: how-to
related:
  - plugins/reference
  - plugins/publish
  - extending/render-hooks
  - extending/custom-elements
  - testing/index
prerequisites:
  - extending
filament: Plugins
---

Stock alerts is one plugin with three parts. Admins read in the sidebar how many products run low on stock, and they download that list to reorder from. Each product can have a reorder point, which the plugin keeps in a table of its own. Each panel decides in code where the notice shows, and the deployment decides the threshold. The plugin builds on the [extension points](../extending/index.md) and on Shop's product policy.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

The generator writes these files, then prints the line that lists the plugin on the panel:

- The plugin and its notice, in `admin/plugins/stock_alerts.go`.
- Its asset module's embedded directory, in `admin/plugins/stock_alerts/dist`.
- The notice's props schema, in `resources/js/halogen/stock-alerts-notice.schema.json`.
- A conformance test.

`--element` draws the notice as a custom element, which every renderer hosts. `--module` writes a repository with a Go module of its own under `packages/`, which [Package and publish a plugin](publish.md) covers. `--dir` names the panel's package, which is `admin` when you leave it out.

The generated declaration gives the plugin its ID and its schema version:

::include[../../../go/examples/shop/docs/plugins/build/plugins/stock_alerts.go#plugins/build/2]{meta='title="admin/plugins/stock_alerts.go"'}

`Register` takes a `*halogen.Panel[models.User]`. The plugin serves the panels of Shop's users, and the compiler refuses it on a panel of another user type. `Schema` is the schema version that the bundle was built for. It has nothing to do with the plugin's own release numbers.

## Add stock alerts and a download

Replace the generated declaration with the store's feature:

::include[../../../go/examples/shop/admin/plugins/stock_alerts.go#plugins/build/3]{meta='title="admin/plugins/stock_alerts.go"'}

On each visit, the hook's `PropsFunc` computes the count and the download's URL for the users whom `policies.CreateProduct` lets create products. The function also receives the [`halogen.HookPage`](../extending/render-hooks.md#read-the-pages-record), which names the page's resource and record. The notice counts the whole catalog on every page, so it ignores the page.

The route sits in `AuthenticatedRoutes`, behind the panel's login and access rule. It checks the same ability with `auth.Authorize` before it answers with the CSV: hiding the notice protects no endpoint. The route's name, `stock-alerts.low-stock`, joins the panel's prefix, so `urls.Route` knows it as `halogen.admin.stock-alerts.low-stock`. The query reads Shop's whole catalog under its catalog policy. A plugin for a catalog with tenants scopes it to the tenant.

The notice and the download share `lowOnStock`, the query of the active products that run low. A product runs low below its own reorder point, or below the deployment's threshold when it has none, as [Count the products below their point](#count-the-products-below-their-point) shows. The asset module lists `StockAlertsReorderPoint` beside the notice, the component of the reorder point's field.

## Let each panel place the notice

The plugin's fields hold what the application decides in code, and its setters build them, like Filament's fluent plugin objects. `RenderHook` sets where the notice goes, and `Register` reads it from the value. A panel that wants the notice before its resources lists the plugin with that value:

::include[../../../go/examples/shop/docs/plugins/build/admin/panel.go#plugins/build/4]{meta='title="admin/panel.go"'}

`plugins.New()` alone shows the notice at the end of the sidebar's navigation.

A field holds no secret and nothing that the deployment decides: those belong to `Install`, which reads them from the environment and keeps them with the registrar's `Services`. A plugin's page, handler, hook or job reads the value of the request's panel with `halogen.PluginOf[*plugins.StockAlerts](ctx)`, as [the reference](reference.md#reading-the-plugin) shows. It reads the settings with `laravel.ServicesOf[*plugins.Settings](ctx)`.

The application keeps every choice that weakens the panel's security. The boot refuses a plugin whose `Register` calls `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock` or `ContentSecurityPolicyReportOnly`. If your plugin needs one of these [settings](reference.md#settings-that-only-the-host-sets), ask for it in your README.

## Refuse what the plugin can't run with

`Install` reads the deployment's settings once for the application, before the panel's checks. Its error stops the startup. Stock alerts refuses a threshold below one unit, since no product could run below it:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's stock-alerts plugin: STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10
```

A refusal that depends on the panel goes in a `Boot(app *laravel.Registrar, panel halogen.PanelInfo) error` method. `Boot` runs for every panel that lists the plugin, once that panel passes its boot check. `PanelInfo` is the panel as its plugins made it: its path, its renderer, its tenancy, and with `HasPlugin`, the other plugins that it lists. The [reference](reference.md#boot) lists all of it.

Only the first panel's value installs. Read the deployment's settings again from `app.Env()` in `Boot`, so that every panel's value checks them against its own panel.

A value that the application configured in code may also be wrong. Check it in a `CheckSettings() error` method. Its error joins the panel's boot problems, so `halogentest.AssertPanelBoots` finds it too.

## Describe the notice's props

Commit a JSON Schema of the notice's props:

```json {title="resources/js/halogen/stock-alerts-notice.schema.json"}
{
    "$schema": "https://json-schema.org/draft/2020-12/schema",
    "title": "StockAlertsNoticeProps",
    "description": "What `StockAlertsNotice` receives as `props`.",
    "type": "object",
    "properties": {
        "count": {
            "type": "integer",
            "minimum": 0,
            "description": "How many active products run low.",
            "maximum": 9007199254740991
        },
        "threshold": {
            "type": "integer",
            "minimum": -2147483648,
            "maximum": 2147483647,
            "description": "The number of units that they have fewer of."
        },
        "url": {
            "type": "string",
            "description": "Where their list downloads, as a CSV file."
        }
    },
    "required": [
        "count",
        "threshold",
        "url"
    ],
    "additionalProperties": false
}
```

Generate the browser's type from it:

```shell
npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen
```

`NoticeProps` and the schema describe the same JSON: the struct's `json` tags are the schema's property names. `halogentest.AssertPluginConforms` checks each component of the plugin's asset modules. It validates the props that the panel sets once with `Props` against the component's `<name>.schema.json`, in the `fs.FS` that it takes, and fails on a component that has no schema there.

The notice computes its props with `PropsFunc` on each visit, so no boot sees them. `halogentest.AssertRenderHookProps` reads them from the page's partial reload of `renderHookProps`, at the `propsKey` that the notice's registration carries, and checks them against the schema.

## Draw the notice in the browser

The shared [custom-element guide](../../shared/custom-elements.md) covers the element's properties, events and rendering. The module registers `StockAlertsNotice`, the name that the plugin's asset module lists with `Components`. Ship the module, the element and `stock-alerts.css` in the embedded `dist` directory. `//go:embed all:stock_alerts/dist` compiles it into the binary, and the panel serves it at `/vendor/stock-alerts/`.

Style the element with the panel's own utilities. A stylesheet that imports `@halogenhq/core/plugin.css` and compiles with the Tailwind CLI gets utilities such as `bg-inset`, `text-muted-foreground` and `p-section`. They read the panel's tokens and come before the panel's and the theme's utilities. [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows the files and the command.

To draw a renderer's own controls, use [custom components](../../shared/custom-components.md) instead, and build them as the last section describes.

## Give the elements words in each locale

An element that shows words of its own, such as the notice's link, takes them from a catalog that the plugin ships, so they read in each request's locale:

- Give the plugin a key type and a catalog of [`i18n.NewCatalog`](../panels/languages.md#label-your-own-fields-from-a-catalog), with the embedded JSON messages of `en` and of each other locale that it ships. Register it from `Register` with `panel.Catalog(text)`. The boot refuses a catalog that lacks `en` or one of its keys there, and a key that the catalog doesn't declare. In a locale of the panel that the plugin doesn't ship, and for a key that a locale leaves out, its words read in `en`. List the plugin's locales in its README.
- Put the catalog's `i18n.Label`s in the props, and describe each as a `string` in the component's schema. A custom field's, column's, entry's, filter's or layout's props and a render hook's `PropsFunc` encode in each request's locale. A render hook's `Props` encode once, in `en`.
- Leave a message's `:name` placeholders, as in `:count products run low`, for the element to fill with what it shows.

[Give the component words](../extending/custom-components.md#give-the-component-words) covers the props' side.

## Add it to the panel

List `plugins.New()` on the panel with `Plugins`, or the value with its setters. Shop's `Install` reads `STOCK_ALERTS_THRESHOLD`, 10 units by default, and keeps it with the registrar's `Services`. A plugin in a module of its own adds its migrations and listeners from the same `Install`, as the [reference](reference.md#installation) shows. An application then installs it with `go get` and one line on the panel. [Install and configure a plugin](install.md) covers the application's side.

## Keep a product's reorder point

A product that sells fast needs reordering above ten units, and a slow one below it. Give each product a reorder point of its own, and keep it in a table of the plugin's, so that Shop's `products` table needs no column for it. A field on the product form edits the point as a [related value](../extending/custom-components.md#keep-a-related-value-in-your-own-tables), and the notice and the CSV read it.

### Create the plugin's table

::include[../../../go/examples/shop/database/migrations/stock_alert_reorder_points.go#plugins/build/reorder-points-table]{meta='title="database/migrations/stock_alert_reorder_points.go"'}

A product has at most one row, keyed by its ID, and deleting the product deletes its row. Shop lists the migration with its own in `database/migrations/migrations.go`. A plugin in a module of its own adds it from `Install` with `Migrations`.

### Load and save the point

::include[../../../go/examples/shop/admin/plugins/reorder_points.go#plugins/build/reorder-points]{meta='title="admin/plugins/reorder_points.go"'}

`ReorderPoints` implements `form.RelatedValue[models.Product, *int]`, where nil leaves the product to the deployment's threshold. `Load` reads the points of a page's products with one query and returns them in the products' order. `Save` writes the point, or deletes the row for nil. It returns a `form.Change` for the activity log, or nil when the point stays the same.

The product carries the point in a field that no column holds. Shop's `models.Product` declares ``ReorderBelow *int `json:"reorder_below" db:"-"` ``: `db:"-"` keeps it out of the table's columns, and its json name is the point's key in the form's state, the input and the record's attributes. The form's field and the View page's entry both take `&p.ReorderBelow`.

The component is a custom element of the plugin's module. Register `StockAlertsReorderPoint` in `stock-alerts.js` beside the notice, and list it with the asset module's `Components`, as `Register` does. The element draws a number input of whole units and writes `null` when it's empty. The panel draws the field's label, helper text and error around it.

### Count the products below their point

::include[../../../go/examples/shop/admin/plugins/stock_alerts.go#plugins/build/reorder-low-on-stock]{meta='title="admin/plugins/stock_alerts.go"'}

A product runs low below its own point, or below the threshold when it has none. The notice's count and the CSV both come from this query, and the notice's `threshold` prop stays the deployment's.

### Add the field to the product form

::include[../../../go/examples/shop/admin/products.go#plugins/build/reorder-point-field]{meta='title="admin/products.go"'}

`form.NewRelatedCustomField[models.Product]` takes the probe's `ReorderBelow` field, the component's name and the related value. The setters decide as they do on a column's field. `Rules(rule.Min(1))` refuses a point below one unit, `VisibleFor(policies.CreateProduct)` shows the field to admins, and `DisabledWhen` locks it on an archived product.

The list and the View page show the point too. `table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{})` fills a page's cells with one `Load` once the rows show, since the column is [lazy](../tables/relationship-columns.md#lazy). `entries.NewRelatedTextEntry(&p.ReorderBelow)` shows the point that the View page loads through the field. Shop gives both `VisibleFor(policies.CreateProduct)`, since the column loads the points itself, apart from the field.

### What the server does with the point

The field's rules, its visibility, `EditableFor`, `HiddenOn` and its conditions decide what reaches `Save`, as they do for a column's field. A save leaves an archived product's point as it was.

- A user who doesn't see the field reads no point on any page, through the [HTTP API](../integrations/http-api.md) or through the [MCP server](../integrations/mcp-server.md).
- `Save` runs after the product's row, inside the save's transaction. That holds on create and edit, in a relation manager's modals and through the HTTP API and MCP. An error rolls the whole save back, and a `*web.InputError` shows as the field's errors.
- The Edit page's [version](../resources/stale-saves.md) covers the point. A save from a version that another save overtook writes nothing, and the conflict flash holds the stored point in `theirs`.
- The [activity log](../resources/activity-log.md) records the `form.Change` that `Save` returns.
- The boot refuses an [import](../resources/imports.md) column of the field and a field that a column of `Product` holds, and returns what a `Problems` method reports.

## Test the plugin

The conformance check, the download test and the notice test each check something different:

::include[../../../go/examples/shop/admin/plugins/stock_alerts_test.go#plugins/build/7]{meta='title="admin/plugins/stock_alerts_test.go"'}

- **Conformance** boots the panel with the plugin as the application lists it. It checks the plugin's schema version, its asset modules' components, and its resources' and render hooks' schemas against the contract. Then it validates the props that the plugin sets once against their schemas.
- **The download test** checks that a guest is sent to the login page and that staff are refused. An admin gets the CSV, with the seed's studio headphones and the product that the test creates.
- **The notice test** checks the computed props.

Conformance runs neither `Install` nor `Boot`: the application's start does. [Test server extensions and stores](../testing/extensions.md) covers the other checks of a plugin.

Both Shops answer [`related-value.json`](https://github.com/halogenhq/halogen/blob/main/conformance/http/samples/related-value.json) for the reorder point. An admin creates a product with a point, is refused a point of zero, and edits it. A save from an overtaken version merges, and an archived product keeps its point. Staff read no point on the View page. An MCP client reads the point with the product's version and saves another, and its second save from that version is stale.

## Build React components into the plugin

A plugin that targets React builds its components with Vite's library mode into the embedded `dist` directory. Without `--element`, the generator writes an empty module for the panel's renderer. With `--module`, it also writes the renderer's Vite configuration that builds it.

Keep core, its registry, Inertia and the renderer's runtime external, under the specifiers that the shared [asset-module contract](../../shared/asset-module-contract.md) lists. Import the renderer's public primitives, and don't bundle a runtime of the plugin's own.

Each module declares its target and its schema version. A module for one renderer names it with `halogen.RendererID("react")`, so the plugin imports no renderer's package. A plugin carries a module for each renderer that it supports, and custom elements for the rest. A panel loads the plugin's modules for its renderer. It loads the custom-element modules only when the plugin has no module for that renderer.

The notice can then ship as a React component and as a custom element under one name, as [Targets](../extending/asset-modules.md#targets) shows. If two modules that a page loads list the same name, the boot fails.

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- How-to: [Keep a related value in your own tables](../extending/custom-components.md#keep-a-related-value-in-your-own-tables)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
