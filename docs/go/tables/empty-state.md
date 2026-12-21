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

Give users a way to fill an empty catalog, and a way back to the list when a search hides every product. The [List page](../resources/list-page.md#explain-an-empty-list) shows the empty state where the rows would be.

## What every empty list shows

An empty product list shows **No products**, from the resource's label, and **New product** when the policy allows creation. An empty tab uses the same wording. A search or a filter with no results shows **No products match** and **Reset**. Neither shows a pager.

## Word it for your list

In the products' `Table`, pair `EmptyStateHeading` and `EmptyStateDescription` with `EmptyStateIcon(schema.IconPackageOpen)`. The description tells staff who adds the first product.

::include[../../../go/examples/shop/docs/tables/empty-state/admin/products.go#tables/empty-state/1]{meta='title="admin/products.go"'}

The wording takes words or a catalog's label. A search with no results keeps its translated way back.

## Offer the action that fills the list

`EmptyStateAction[A]()` takes the type of an action of the list's header, which the resource holds in `IndexHeaderActions`. An empty state's action that the header doesn't hold fails the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's empty state offers the admin.SyncSupplierCatalog action, which isn't one of its IndexHeaderActions: add it there
```

`SyncSupplierCatalog` is an `action.Resource`, which runs on no record, wrapped by `action.NewResourceAction`, whose `Label` and `Icon` set its button. Its `Authorize` checks `CreateProduct` before it syncs the supplier's catalog and reports the number of drafts, so a member of the staff sees no **Sync supplier catalog**. A read-only table hides the button too.

::include[../../../go/examples/shop/docs/tables/empty-state/action/products.go#tables/empty-state/2]{meta='title="admin/products.go"'}

## Draw it with your own component

For a setup guide, declare the props of a [render hook's component](../../extending/render-hooks.md). `CatalogEmptyProps` encodes `GuideURL` as `guideUrl`, and props that don't encode as JSON fail the boot.

::include[../../../go/examples/shop/docs/tables/empty-state/component/catalog_empty.go#tables/empty-state/3]{meta='title="admin/catalog_empty.go"'}

Pass the component's name and its props to `Table.EmptyState` in the products' `Table`.

::include[../../../go/examples/shop/docs/tables/empty-state/component/catalog_empty.go#tables/empty-state/4]{meta='title="admin/products.go"'}

Register the same name in the asset module. The imported component receives the address in its props.

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

## See also

- How-to: [Customize the List page](../resources/list-page.md)
- How-to: [Insert content with render hooks](../../extending/render-hooks.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test tables](../testing/tables.md)
