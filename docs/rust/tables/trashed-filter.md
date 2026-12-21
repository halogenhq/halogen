---
title: TrashedFilter
description: Include or isolate soft-deleted records in a resource list.
type: reference
related:
  - resources/soft-deletes
  - tables/filters
  - actions/built-in-actions
  - testing/resources
prerequisites:
  - tables
filament: TrashedFilter
---

`TrashedFilter` lets users show active records, deleted records or both on a [soft-deleting resource](../resources/soft-deletes.md).

## Usage

Set `soft_deletes = Product::deleted_at` on `ProductResource`. Add **Deleted products** to the table filters and group the delete, restore and permanent delete actions on each row.

::include[../../../rust/examples/shop/docs/tables-filters/src/trashed_filter.rs#tables/trashed-filter/1]{meta='title="src/admin/resources/products.rs"'}

**Binds to:** the resource's nullable deletion timestamp. The filter takes no column argument.

**Compiles only on:** a table of the declared model. Halogen checks the resource's soft-delete setting at boot. Omitting it produces this error.

```text
ProductResource's `TrashedFilter` lists the trash, and the resource deletes its records for good: soft-delete them with `soft_deletes = Product::deleted_at`
```

## Options

Use the [shared filter options](../../tables/filters.md) to name and place the control. The filter has no configurable default. The list starts outside the trash. The following values go under `filter[trashed]`.

| Choice | URL value | Result |
|---|---|---|
| Without deleted records | absent or unrecognized | Shows active products. |
| With deleted records | `1` or `true` | Includes the trash alongside active products. |
| Only deleted records | `0` or `false` | Restricts the list to the trash. |

## Restoring and deleting for good

A deleted row loses **Delete**. `RestoreAction` checks `restore` and `ForceDeleteAction` checks `force_delete`. Add those abilities alongside the other methods of `ProductPolicy`. Each takes the user and product and allows only admins.

::include[../../../rust/examples/shop/docs/tables-filters/src/trashed_filter.rs#tables/trashed-filter/3]{meta='title="src/models/product.rs"'}

## Testing

On the registered soft-deleting resource, request `filter[trashed]=0` as an admin. The test creates one product with a deletion timestamp and one without. It checks their slugs against the result.

::include[../../../rust/examples/shop/docs/tables-filters/tests/samples/trashed_filter.rs#tables/trashed-filter/4]{meta='title="tests/products.rs"'}

Test the two writes separately under their respective policies. [Test resource pages and writes](../testing/resources.md) explains how to send each request.

## See also

- How-to: [Lay out filters](../../tables/filters.md#filter-layout)
- Reference: [Filter basics](../../tables/filters.md)
- Explanation: [Tables, queries and filters](../../tables/index.md)
- Testing: [Test tables](../testing/tables.md)
