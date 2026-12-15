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

Build a packing station that takes a scanned order number and tells the packer when the order ships. Your [asset module](../extending/asset-modules.md) draws the station, and a Rust page supplies its data and handles each scan.

## Declare the page and handlers

A custom page is two impls on one unit struct. `PanelPage` gives what every page of the panel has: its user, its slug, its title and its sidebar item, as a dashboard's does. `CustomPage` gives what this kind adds: the component, the props, the query and the handlers.

`ScanToShipPage` sits in the Sales group with the barcode icon. It checks `OrderPolicy::view_any` and loads the orders shipped in the last 12 hours, latest first. The same file defines the input, the response and the `ShipScanned` handler.

::include[../../../rust/examples/shop/docs/pages/src/custom_pages.rs#pages/custom-pages/1]{meta='title="src/admin/pages/scan_to_ship.rs"'}

Register `.custom_page::<ScanToShipPage>()` on the panel. The slug gives the page its `scan-to-ship` path. The boot check refuses a path that another page takes or the panel reserves, and an empty title.

`title` gives the heading, the browser's title and the sidebar item's text, which `navigation_label` overrides, and `navigation_group` names the item's group. Each returns a `Label`, the group an optional one: words, or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog) worded for the request.

Both reads start from `OrderResource::scoped_query`. The list sends the order numbers and shipping countries alone. The handler finds one order in the same scope and checks `OrderPolicy::ship` before it changes the order's status and shipment time.

## Draw and register the component

Register the component as `ScanToShip`, its `COMPONENT`, and load the asset module on every panel that serves the page. [Draw a custom page](../../shared/custom-pages.md) covers the registry and the header.

The [renderer](../concepts/schema-and-renderers.md) receives the page's data under `props`, beside the panel's shared data. Serde's camel-case names give the component `shipped`, each row's `shippingCountry` and the handler's `shipUrl`.

## Validate query parameters

A report over a time range of the user's choosing takes `Query<ScanQuery>` in place of the unit query. This variant returns the order numbers alone, without the scanner's handler and URL.

::include[../../../rust/examples/shop/docs/pages/src/custom_pages.rs#pages/custom-pages/2]{meta='title="src/admin/pages/scan_to_ship.rs"'}

`Query<T>` reads and validates the parameters before `props` runs. The page defaults to 12 hours and clamps the window to 1 through 72 hours. `type Query = ()` keeps a fixed window.

## Authorize every write

A `PageHandler<P>` names its endpoint with a kebab-case `NAME`. Add it with `PageHandlers::add::<H>()`, and build its URL with `H::url()`, or `H::url_in::<W>()` in the panel `W`.

The panel checks the page's access and the handler's `authorize` before it validates the input. A handler admits the page's users by default, so check the operation on the record you find in `handle`. A missing order is a `404`, a denial a `403` and invalid input a `422`.

When the panel's [`database_transactions`](../panels/configuration.md) is on, each handler and each header action runs in a transaction, so an error rolls back every query it ran. The scan returns a serialized `Shipped` message. Header actions share the `ActionResult` workflow.

## Add header actions

Generate an action that prints packing slips.

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

Add it to the `PageActions<Self>` builder in `header_actions`. The layout draws the actions with their groups, confirmations and key bindings. A component that draws its own header takes them through the shared header integration.

## Generate and register a page

Scaffold another station with the custom page generator.

```sh
laravel make:halogen-page ScanToShip --custom
```

It writes the page's `PanelPage` and `CustomPage`, the component, its registration and a test. The `PanelPage` shapes the sidebar item:

- `NAVIGATION_ICON`, `NAVIGATION_SORT` and `fn navigation_group` set its icon, its position and its group.
- `NAVIGATION_PARENT_ITEM` nests it, and `SHOULD_REGISTER_NAVIGATION = false` leaves it out.
- `CLUSTER` files the page in a [cluster](../panels/clusters.md).

On the `CustomPage`, `MAX_CONTENT_WIDTH` and `REQUIRES_TENANT_SUBSCRIPTION` override the panel's defaults.

On [several panels](../panels/multiple-panels.md), `custom_page_with` and `PageOptions` set the slug, the title, the navigation label, the group, the sort and the badge in each.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Build a schema page](schema-pages.md)
- How-to: [Translate the panel](../panels/languages.md)
- Reference: [Custom page wire props](../../shared/pages.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
