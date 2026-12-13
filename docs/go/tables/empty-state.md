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

Give an empty catalog a useful explanation and an authorized action that can populate it.

Before you start, declare a resource and its table as described in [Tables, queries and filters](index.md).

## What every empty list shows

An unfiltered list with no rows shows **No products**, using the resource's label, and **New product** when creation is allowed. Searches and filters with no matches show **No products match** and **Reset**. An empty tab uses the ordinary empty state. No empty state displays a pager.

## Word it for your list

Set `EmptyStateHeading`, `EmptyStateDescription` and `EmptyStateIcon` in the resource's table. These settings apply to ordinary emptiness; the no-match state keeps its translated recovery wording.

::include[../../../go/examples/shop/docs/tables/empty-state/admin/products.go#tables/empty-state/1]{meta='title="admin/products.go"'}

## Offer the action that fills the list

Call `EmptyStateAction[A]()` with the type of a list-header action, and give the resource that action in `IndexHeaderActions`. An empty state's action that the header doesn't hold stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's empty state offers the admin.SyncSupplierCatalog action, which isn't one of its IndexHeaderActions: add it there
```

The action is an `action.Resource`, which runs on no record, wrapped by `action.NewResourceAction`, where `Label` and `Icon` set its button. Its `Authorize` still runs, so a member of the staff, whom `CreateProduct` denies, sees no **Sync supplier catalog**.

::include[../../../go/examples/shop/docs/tables/empty-state/action/products.go#tables/empty-state/2]{meta='title="admin/products.go"'}

## Draw it with your own component

Declare the props of a render hook's component, and pass the component's name and its props to `Table.EmptyState`. Props that don't encode as JSON stop the boot. The component's registration belongs in the asset module, and [Insert content with render hooks](../extending/render-hooks.md) explains that contract.

::include[../../../go/examples/shop/docs/tables/empty-state/component/catalog_empty.go#tables/empty-state/3]{meta='title="admin/catalog_empty.go"'}

::include[../../../go/examples/shop/docs/tables/empty-state/component/catalog_empty.go#tables/empty-state/4]{meta='title="admin/products.go"'}

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenComponent } from '@halogenhq/core/registry';

registerHalogenComponent('CatalogEmpty', () =>
    import('./halogen/components/catalog-empty'),
);
```

## See also

- How-to: [Insert content with render hooks](../extending/render-hooks.md)
- Reference: [Filter basics](filter-basics.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
