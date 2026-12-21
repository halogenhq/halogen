---
title: Design the empty state
description: Customize empty-list wording, offer a header action or replace the empty state with an application component.
type: how-to
related:
  - resources/list-page
  - actions/placing-actions
  - extending/render-hooks
  - resources/imports
prerequisites:
  - tables
filament: emptyState
---

Give users a way to fill an empty catalog. When a search hides every product, give them a way back to the list.

## What every empty list shows

An empty product list shows **No products** and offers creation when the policy allows it. An empty tab uses the same wording. A search or filter with no results shows **No products match** and **Reset**. The pager disappears in both cases.

## Word it for your list

In `ProductResource::table`, pair `Table::empty_state_heading` and `empty_state_description` with `Icon::PackageOpen`. The description tells staff who can add the first product.

::include[../../../rust/examples/shop/docs/tables/src/empty_state.rs#tables/empty-state/1]{meta='title="src/admin/resources/products.rs" preview="An empty product list under its Name header, with a package icon, No products in the catalog and Products show here once an admin adds them."'}

You can use catalog labels for the wording. Searches with no results keep their translated recovery message.

## Offer the action that fills the list

To import drafts, put `SyncSupplierCatalog` in both `Table::empty_state_action` and `index_header_actions`. Boot rejects an empty-state action missing from the list header's actions.

::include[../../../rust/examples/shop/docs/tables/src/empty_state.rs#tables/empty-state/2]{meta='title="src/admin/resources/products.rs"'}

The same file defines `SyncSupplierCatalog` as a `ResourceAction<ProductResource>` with no input. It checks `ProductPolicy::create` before calling your `supplier::sync_catalog()` and reports the number of drafts. A read-only table hides the trigger.

## Draw it with your own component

For a setup guide, define `CatalogEmpty` as a [render hook component](../../extending/render-hooks.md). Its `CatalogEmptyProps` serializes the Rust field `guide_url` as `guideUrl`.

::include[../../../rust/examples/shop/docs/tables/src/empty_state.rs#tables/empty-state/3]{meta='title="src/admin/components/catalog_empty.rs"'}

Bring both types into scope in the products resource. Pass the guide address to `Table::empty_state` in the resource's `table` method.

::include[../../../rust/examples/shop/docs/tables/src/empty_state.rs#tables/empty-state/4]

Register the same component name in the asset module. The imported component receives the address in its props.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

## See also

- How-to: [Customize the List page](../resources/list-page.md)
- How-to: [Import records](../resources/imports.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
