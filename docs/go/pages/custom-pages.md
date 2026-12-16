---
title: "Integrate a custom page"
description: Return typed props and authorized handlers for a custom component inside the panel shell.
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

Build a packing station that takes a scanned order number and tells the packer when the order ships. Your [asset module](../extending/asset-modules.md) draws the station, and a Go page supplies its data and handles each scan. For a page of fields, tables and widgets that needs no component, [build a schema page](schema-pages.md).

## Declare the page and handlers

A custom page is a type that implements `halogen.CustomPageDefinition`: its component, its slug, its title, its `Authorize` and its `Props`. `halogen.NewCustomPage` turns it into a `*halogen.CustomPage`, the value that one panel registers, with its sidebar item and its handlers.

`ScanToShip` checks `policies.ViewAnyOrders` and loads the orders shipped in the last 12 hours, latest first. The same file defines the input, the response and the `ShipScanned` handler, and `ScanToShipPage` puts the page in the Sales group with the barcode icon.

::include[../../../go/examples/shop/docs/pages/custom-pages/admin/scan_to_ship.go#pages/custom-pages/1]{meta='title="admin/scan_to_ship.go"'}

List `ScanToShipPage()` in the panel's `CustomPages`. The slug gives the page its `scan-to-ship` path. The boot refuses:

- a slug that isn't kebab case, or that another page or resource takes, or one of the panel's own paths;
- an empty component, or one in Halogen's own `Halogen/` namespace;
- a component that none of the panel's asset modules lists;
- a query type that isn't a struct.

`Title` gives the heading, the browser tab's title and the sidebar item's text, in the request's locale. The registration's `Title` and `NavigationLabel` override them in one panel, with words or a [catalog's label](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale on every visit.

Both reads start from the orders resource's `ScopedQuery`. `model.Query[models.Order]()` alone would skip the resource's scope. The list sends the order numbers and shipping countries alone, since the props reach the browser. The handler finds one order in the same scope and checks `policies.ShipOrder` before it changes the order's status and shipment time.

## Draw and register the component

Register the component as `ScanToShip`, its `Component`, list it in the module's `Pages`, and load the module on every panel that serves the page. [Draw a custom page](../../shared/custom-pages.md) covers the registry and the header.

The [renderer](../concepts/schema-and-renderers.md) receives the page's data under `props`, beside the panel's shared data. The `json` tags give the component `shipped`, each row's `shippingCountry` and the handler's `shipUrl`.

## Validate query parameters

A report over a time range of the user's choosing takes a query type as `Props`' third argument, in place of `struct{}`. This variant returns the order numbers alone, without the scanner's handler and URL.

::include[../../../go/examples/shop/docs/pages/custom-pages/query/scan_to_ship.go#pages/custom-pages/2]{meta='title="admin/scan_to_ship.go"'}

Laravel for Go's `r.Query` reads `ScanQuery` from the query string by its `json` tags before `Props` runs. An optional parameter that doesn't fit its field stays at its zero value, and a required one that fails is a `400`. The page defaults to 12 hours and clamps the window to 1 through 72 hours, so a visit can't ask for an unbounded report.

## Authorize every write

A `halogen.PageHandler` names its endpoint with a kebab-case `Name` and takes a struct that validation reads the body into. Add it with the registration's `Handler`, and build its URL with `halogen.HandlerURL(ctx, page, handler)`. `halogen.PageURL(ctx, page)` gives the page's own URL.

The panel checks the page's `Authorize`, and the handler's own `Authorize` when it has one, before it validates the input with the input's `Rules`. A handler admits the page's users by default, so check the operation on the record you find in `Handle`. A missing order is a `404`, a denial a `403` and invalid input a `422`.

When the panel's `DatabaseTransactions` is on, each handler and each header action runs in a transaction, so an error rolls back every query it ran. The scan returns a `Shipped` message as JSON. Header actions return an `*action.Result` and share the actions' workflow.

## Add header actions

Generate an action that prints packing slips.

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

Pass `action.NewPageAction(PrintPackingSlips{})` to the registration's `HeaderActions`. The boot refuses a record action there, and the same action twice. The layout draws the actions with their groups, confirmations and key bindings, and runs each at `{panel}/{slug}/actions/{action}` under the page's `Authorize` and the action's own. A component that draws its own header takes them through the shared header integration. [Place actions on pages](../actions/placing-actions.md) covers the other places.

## Generate and register a page

Scaffold another station with the custom page generator.

```sh
laravel make:halogen-page ScanToShip --custom
```

It writes the page's declaration, the props' `.schema.json`, the component and its registration in the application's asset module. When the application has no asset module yet, it creates one with its Vite configuration and the `build:halogen` and `watch:halogen` scripts. It prints the lines that list the page and load the module. `--element` writes the component as a custom element, which every renderer hosts.

The registration shapes the sidebar item:

- `NavigationIcon`, `NavigationSort` and `NavigationGroup` set its icon, its position and its group.
- `NavigationBadgeFunc` gives it a badge, and `WithoutNavigation` leaves it out.
- `Cluster` files the page in a [cluster](../panels/clusters.md).

`MaxContentWidth` overrides the panel's width, and `RequiresTenantSubscription` and `WithoutTenantSubscription` the panel's subscription requirement.

Each panel registers a value of its own, so a page that two panels share carries each panel's words: `halogen.NewCustomPage(ScanToShip{}).Title("Packing")` in one panel and the page's own title in the other. [Run several panels](../panels/multiple-panels.md) shows a page registered in two.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Build a schema page](schema-pages.md)
- How-to: [Translate the panel](../panels/languages.md)
- Reference: [Custom page wire props](../../shared/pages.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
