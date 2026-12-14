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

Build a packing station that accepts a scanned order number and tells the packer when the order ships. Your [asset module](../extending/asset-modules.md) draws the station. A Rust page supplies the data and handles each scan.

## Declare the page and handlers

Implement `CustomPage` for `ScanToShipPage`. The page checks `OrderPolicy::view_any` and loads orders shipped in the last 12 hours, latest first. The same file defines the input, response and `ShipScanned` handler.

::include[../../../rust/examples/shop/src/docs/pages/custom_pages.rs#pages/custom-pages/1]{meta='title="src/admin/pages/scan_to_ship.rs"'}

Register `.custom_page::<ScanToShipPage>()` on the panel. The slug gives the page its `scan-to-ship` path. Boot checks for duplicate or reserved paths and an empty title.

`title` supplies the heading, browser title and default navigation text. Override the last with `navigation_label`. Both return a `Label`, either text or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog) translated for the request.

Both reads start with `OrderResource::scoped_query`. The list sends only order numbers and shipping countries. The handler finds one order in the same scope and checks `OrderPolicy::ship` before changing its status and shipment time.

## Draw and register the component

Register the component as `ScanToShip` to match `COMPONENT`. Load the asset module on every panel that serves the page. See [Draw a custom page](../../shared/custom-pages.md) for the registry and header integration.

The [renderer](../concepts/schema-and-renderers.md) receives custom data under `props` alongside shared panel data. Serde's camel-case names give the component `shipped`, each row's `shippingCountry` and the handler's `shipUrl`.

## Validate query parameters

For a report with an adjustable time range, replace the unit query with `Query<ScanQuery>`. This variant returns only a list of order numbers. It omits the scanner handler and URL.

::include[../../../rust/examples/shop/src/docs/pages/custom_pages.rs#pages/custom-pages/2]{meta='title="src/admin/pages/scan_to_ship.rs"'}

`Query<T>` reads and validates the parameters before `props` runs. The page defaults to 12 hours and clamps the requested window to 1 through 72 hours. Keep `type Query = ()` for a fixed window.

## Authorize every write

A `PageHandler<P>` names its endpoint with a kebab-case `NAME`. Add it through `PageHandlers::add::<H>()` and build the destination with `H::url()` or `url_in::<P>()`.

The panel checks page access and handler authorization before validating input. The handler defaults to admitting page users. Check the operation on the resolved record in `handle`. A missing order returns `404`, denial returns `403` and invalid input returns `422`.

Implement `transaction` as in the station to wrap writes when the panel enables transactions. The scan returns a serialized `Shipped` message. Header actions use the shared `ActionResult` workflow.

## Add header actions

Generate an action for printing packing slips.

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

Add it to the `PageActions<Self>` builder in `header_actions`. The layout draws the actions with their groups, confirmations and key bindings. If your component draws the header, use the shared header integration.

## Generate and register a page

To scaffold another station, run the custom page generator.

```sh
laravel make:halogen-page ScanToShip --custom
```

It writes the page and title, component, registration and test. Set optional navigation constants for icon, group and sort. `MAX_CONTENT_WIDTH` and `REQUIRES_TENANT_SUBSCRIPTION` override the panel defaults.

For [multiple panels](../panels/multiple-panels.md), use `custom_page_with` and `PageOptions` to set the slug, title, navigation label, group, sort and badge per panel.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Build a schema page](schema-pages.md)
- How-to: [Translate the panel](../panels/languages.md)
- Reference: [Custom page wire props](../../shared/pages.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
