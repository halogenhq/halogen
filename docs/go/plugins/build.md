---
title: Build a plugin
description: Build stock alerts for Shop with a sidebar notice that each panel places, an authorized CSV download, deployment settings and a conformance test.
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

Build Stock alerts as one plugin: admins read in the sidebar how many products run low on stock, and download their list to reorder them. Each panel decides in code where the notice shows, and the deployment decides the threshold. The plugin builds on [extension points](../extending/index.md) and Shop's product policy.

## Generate the plugin

```shell
laravel make:halogen-plugin StockAlerts --element
```

The generator writes the plugin with its notice in `admin/plugins/stock_alerts.go`, the embedded directory of its asset module in `admin/plugins/stock_alerts/dist`, the notice's props schema in `resources/js/halogen/stock-alerts-notice.schema.json` and a conformance test, then prints the line that lists the plugin on the panel. `--element` draws the notice as a custom element, which every renderer hosts; `--module` writes a Go module of its own under `packages/`. `--dir` names the panel's package, `admin` unless you pass another.

The generated declaration gives the plugin its ID and its schema version:

::include[../../../go/examples/shop/docs/plugins/build/plugins/stock_alerts.go#plugins/build/2]{meta='title="admin/plugins/stock_alerts.go"'}

`Register` takes a `*halogen.Panel[models.User]`, so the plugin serves the panels of Shop's users, and the compiler refuses it on a panel of another user type. `Schema` is the schema version that the bundle was built for, which is apart from any release number of the plugin.

## Add stock alerts and a download

Replace the generated declaration with the store's feature:

::include[../../../go/examples/shop/admin/plugins/stock_alerts.go#plugins/build/3]{meta='title="admin/plugins/stock_alerts.go"'}

The hook computes the count and the download's URL on each visit with `PropsFunc`, for the users whom `policies.CreateProduct` lets create products. Its function also receives the [`halogen.HookPage`](../extending/render-hooks.md#read-the-pages-record) that names the page's resource and record; the notice counts the whole catalog on every page, so it leaves the page aside. The route sits in `AuthenticatedRoutes`, behind the panel's login and access rule, and checks the same ability again with `auth.Authorize` before it answers with the CSV, since a hidden notice protects no endpoint. Its name, `stock-alerts.low-stock`, joins the panel's prefix, which makes it `halogen.admin.stock-alerts.low-stock` for `urls.Route`. The query reads Shop's whole catalog under its catalog policy; a plugin for a catalog with tenants scopes it to the tenant.

## Let each panel place the notice

The plugin's fields hold what the application decides in code, and its setters build them, as Filament's fluent plugin objects do. `RenderHook` takes the notice's place, and `Register` reads it from the value. A panel that wants the notice before its resources lists the plugin with its value:

::include[../../../go/examples/shop/docs/plugins/build/admin/panel.go#plugins/build/4]{meta='title="admin/panel.go"'}

A choice that weakens the panel's security stays with the application. The boot refuses a plugin whose `Register` calls `GuestAccess`, `AllowPublicFilesDisk`, `WithoutHistoryEncryption`, `WithoutSessionLock` or `ContentSecurityPolicyReportOnly`, so ask for the [setting](reference.md#settings-that-only-the-host-sets) in your README instead.

`plugins.New()` alone shows the notice at the end of the sidebar's navigation. A field holds no secret and nothing that the deployment decides: those belong to `Install`, which reads them from the environment and keeps them with the registrar's `Services`. A plugin's page, handler, hook or job reads the value of the request's panel with `halogen.PluginOf[*plugins.StockAlerts](ctx)`, as [the reference](reference.md#reading-the-plugin) shows, and its settings with `laravel.ServicesOf[*plugins.Settings](ctx)`.

## Refuse what the plugin can't run with

`Install` reads the deployment's settings once for the application, before the panel's checks, and its error stops the startup. Stock alerts refuses a threshold below one unit, which no product could run below:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's stock-alerts plugin: STOCK_ALERTS_THRESHOLD is 0, but a product runs low below a number of units, such as 10
```

A refusal that depends on the panel belongs in a `Boot(halogen.PanelInfo) error` method, which runs once the panel's boot check has passed, on the panel as its plugins made it: its path, its renderer, its tenancy, or another plugin with `HasPlugin`, as the [reference](reference.md#boot) lists them. A value that the application configured in code and that can't hold is a `CheckSettings() error`, which joins the panel's boot problems, so `halogentest.AssertPanelBoots` finds it too.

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

`NoticeProps` and the schema describe the same JSON, its `json` tags the schema's property names. `halogentest.AssertPluginConforms` validates the props that the panel sets once with `Props`, on each component of the plugin's asset modules, against the component's `<name>.schema.json` in the `fs.FS` that it takes, and fails on a component that has no schema there. The notice computes its props with `PropsFunc` on each visit, so no boot sees them: `halogentest.AssertRenderHookProps` reads them from the page's partial reload of `renderHookProps`, at the `propsKey` that the notice's registration carries, and checks them against the schema.

## Draw the notice in the browser

The shared [custom-element guide](../../shared/custom-elements.md) covers the element's properties, events and rendering. The module registers `StockAlertsNotice`, the name that the plugin's asset module lists with `Components`. Ship the module, the element and `stock-alerts.css` in the embedded `dist` directory, which `//go:embed all:stock_alerts/dist` compiles into the binary and the panel serves at `/vendor/stock-alerts/`.

Style the element with the panel's own utilities: a stylesheet that imports `@halogenhq/core/plugin.css` and compiles with the Tailwind CLI gives it `bg-inset`, `text-muted-foreground` or `p-section`, which read the panel's tokens, below the panel's and the theme's utilities. [Styling a plugin](../extending/asset-modules.md#styling-a-plugin) shows the files and the command.

Draw a renderer's own controls with [custom components](../../shared/custom-components.md) instead, and build them as the last section describes.

## Add it to the panel

List `plugins.New()` on the panel with `Plugins`, or the value with its setters. Shop's `Install` reads `STOCK_ALERTS_THRESHOLD`, 10 units by default, and keeps it with the registrar's `Services`. A plugin in a module of its own adds its migrations and listeners from the same `Install`, as the [reference](reference.md#installation) shows, so an application installs it with `go get` and one line on the panel. [Install and configure a plugin](install.md) covers the application's side.

## Test the plugin

The conformance check and the endpoint and notice tests cover different guarantees:

::include[../../../go/examples/shop/admin/plugins/stock_alerts_test.go#plugins/build/7]{meta='title="admin/plugins/stock_alerts_test.go"'}

Conformance boots the panel with the plugin as the application lists it, checks the plugin's schema version, its asset modules' components and its resources' and render hooks' schemas against the contract, and validates the props it sets once against their schemas. The download test checks that a guest is sent to the login page, that staff are refused and that an admin gets the CSV of the seed's studio headphones and the product it creates. The notice test checks the computed props. The application's start runs `Install` and `Boot`, which the conformance check doesn't.

## Build React components into the plugin

A plugin that targets React builds its components with Vite's library mode into the embedded `dist` directory. Without `--element`, the generator writes an empty module for the panel's renderer, and with `--module` the renderer's Vite configuration that builds it. Keep core, its registry, Inertia and the renderer's runtime specifiers external, as the shared [asset-module contract](../../shared/asset-module-contract.md) lists them, and import the renderer's public primitives rather than bundling a runtime of the plugin's own.

Declare each module's target and schema version. A module for one renderer names it with `halogen.RendererID("react")`, so the plugin imports no renderer's package. A plugin carries a module for each renderer it supports and custom elements for the others: a panel loads the plugin's modules for its renderer, and its custom-element modules only when the plugin has no module for that renderer. The notice can then ship as a React component and as a custom element under one name, as [Targets](../extending/asset-modules.md#targets) shows. Two modules that a page loads and that list one name fail the boot.

## See also

- How-to: [Install and configure a plugin](install.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Explanation: [Testing a panel](../testing/index.md)
