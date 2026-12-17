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

Stock alerts is one plugin with two parts. Admins read in the sidebar how many products run low on stock, and they download that list to reorder from. Each panel decides in code where the notice shows, and the deployment decides the threshold. The plugin builds on the [extension points](../extending/index.md) and on Shop's product policy.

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

## Add it to the panel

List `plugins.New()` on the panel with `Plugins`, or the value with its setters. Shop's `Install` reads `STOCK_ALERTS_THRESHOLD`, 10 units by default, and keeps it with the registrar's `Services`. A plugin in a module of its own adds its migrations and listeners from the same `Install`, as the [reference](reference.md#installation) shows. An application then installs it with `go get` and one line on the panel. [Install and configure a plugin](install.md) covers the application's side.

## Test the plugin

The conformance check, the download test and the notice test each check something different:

::include[../../../go/examples/shop/admin/plugins/stock_alerts_test.go#plugins/build/7]{meta='title="admin/plugins/stock_alerts_test.go"'}

- **Conformance** boots the panel with the plugin as the application lists it. It checks the plugin's schema version, its asset modules' components, and its resources' and render hooks' schemas against the contract. Then it validates the props that the plugin sets once against their schemas.
- **The download test** checks that a guest is sent to the login page and that staff are refused. An admin gets the CSV, with the seed's studio headphones and the product that the test creates.
- **The notice test** checks the computed props.

Conformance runs neither `Install` nor `Boot`: the application's start does. [Test server extensions and stores](../testing/extensions.md) covers the other checks of a plugin.

## Build React components into the plugin

A plugin that targets React builds its components with Vite's library mode into the embedded `dist` directory. Without `--element`, the generator writes an empty module for the panel's renderer. With `--module`, it also writes the renderer's Vite configuration that builds it.

Keep core, its registry, Inertia and the renderer's runtime external, under the specifiers that the shared [asset-module contract](../../shared/asset-module-contract.md) lists. Import the renderer's public primitives, and don't bundle a runtime of the plugin's own.

Each module declares its target and its schema version. A module for one renderer names it with `halogen.RendererID("react")`, so the plugin imports no renderer's package. A plugin carries a module for each renderer that it supports, and custom elements for the rest. A panel loads the plugin's modules for its renderer. It loads the custom-element modules only when the plugin has no module for that renderer.

The notice can then ship as a React component and as a custom element under one name, as [Targets](../extending/asset-modules.md#targets) shows. If two modules that a page loads list the same name, the boot fails.

## See also

- How-to: [Package and publish a plugin](publish.md)
- Reference: [Plugin registration and lifecycle](reference.md)
- Reference: [Register and serve asset modules](../extending/asset-modules.md)
- Testing: [Test server extensions and stores](../testing/extensions.md)
