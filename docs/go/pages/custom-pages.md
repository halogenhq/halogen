---
title: "Integrate a custom page"
description: Serve typed props and handlers to a custom page in the panel.
type: how-to
related:
  - pages/schema-pages
  - extending/asset-modules
  - extending/custom-elements
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - concepts/schema-and-renderers
filament: Custom pages
---

Build a packing station with a registered component. The [asset module](../extending/asset-modules.md) provides the interface. The server supplies its props, checks access and runs the handlers.

## Declare the page and handlers

Implement `halogen.CustomPageDefinition` to supply the component name, access check and JSON props. `halogen.NewCustomPage` returns a `*halogen.CustomPage` for one panel. Register the typed handlers on that value.

::include[../../../go/examples/shop/docs/pages/custom-pages/admin/scan_to_ship.go#pages/custom-pages/1]{meta='title="admin/scan_to_ship.go"'}

List `ScanToShipPage()` in the panel's `CustomPages`. `Component` matches the frontend registry name, and `Slug` is a kebab-case route segment. The boot refuses a slug that isn't kebab case or that another page or resource has, an empty component or one in Halogen's own `Halogen/` namespace, and a component that none of the panel's asset modules lists.

`Title` supplies the heading and the browser tab's title in the request's locale, and the sidebar item's text defaults to it. The registration's `Title` and `NavigationLabel` take words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), which resolves in the request's locale on every visit.

The example loads shipped orders through the orders resource's `ScopedQuery`, then checks the shipping ability again for a scanned order. `model.Query[models.Order]()` alone wouldn't apply the resource's restrictions. Initial props are data sent to the browser, so omit values the user cannot read.

## Draw and register the component

[Draw a custom page](../../shared/custom-pages.md) covers the component, registry call and header controls. The server sends custom props under the page's `props` object alongside the shared panel props; the `json` tags name them, camelCase.

The component's own source and build belong to your asset module. Register the page component under `ScanToShip`, matching `Component`, list it in the module's `Pages`, and load that module on every panel that registers this page.

## Validate query parameters

Use a query type when the page has filters:

::include[../../../go/examples/shop/docs/pages/custom-pages/query/scan_to_ship.go#pages/custom-pages/2]{meta='title="admin/scan_to_ship.go"'}

The page reads its query string into its third type parameter, `ScanQuery`, before `Props` runs, by the fields' `json` tags, and a parameter that doesn't fit its field leaves it at its zero value. Use `struct{}` when the page takes no query. Bound page sizes and date ranges so an authenticated visit cannot request an unbounded report.

## Authorize every write

`halogen.PageHandler` declares a kebab-case `Name`, an input struct that validation reads the body into, and an output that encodes as JSON. Add it through the registration's `Handler`, and build its URL with `halogen.HandlerURL(ctx, page, handler)`.

The panel checks page admission and the handler's own `Authorize`, when it has one, then validates the input, with its `Rules`, before `Handle`. Without `Authorize`, a handler allows the users admitted to the page; record operations must still resolve records within scope and check the operation's policy. Validation returns `422`; denials return `403`.

With the panel's `DatabaseTransactions`, each handler runs in a transaction. A custom handler returns its typed JSON result. Typed header actions instead return an `*action.Result` and use the shared action workflow.

## Add header actions

The registration's `HeaderActions` takes page actions, such as `action.NewPageAction(PrintPackingSlips{})`, with their groups, confirmation modals and key bindings. Generate a page action with:

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

The page's layout draws registered header actions, which run at `{panel}/{slug}/actions/{action}` under the page's `Authorize` and the action's own. A custom component that draws its own header uses the shared header integration rather than issuing unauthenticated action requests.

## Generate and register a page

```sh
laravel make:halogen-page ScanToShip --custom
```

The generator writes the server declaration with its `Title`, the props' schema, the component and its registration in the application's asset module, the Vite configuration and the `build:halogen` script that build it, then prints the lines that list the page and load the module. The registration's `NavigationIcon`, `NavigationGroup`, `NavigationSort` and `NavigationBadgeFunc` place its sidebar item, `MaxContentWidth` overrides the panel's width, and `RequiresTenantSubscription` and `WithoutTenantSubscription` the panel's subscription requirement.

Each panel registers a value of its own, so a page that two panels share carries each panel's words: `halogen.NewCustomPage(ScanToShip{}).Title("Packing")` in one panel and the page's own title in the other. [Run several panels](../panels/multiple-panels.md) shows a page registered in two.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Translate a panel](../panels/languages.md)
- Reference: [Page components and shared props](../../shared/pages.md)
- How-to: [Run several panels](../panels/multiple-panels.md)
