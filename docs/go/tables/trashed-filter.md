---
title: TrashedFilter
description: Choose whether a list excludes deleted records, includes them alongside active records or shows the trash alone.
type: reference
related:
  - tables/filter-basics
  - users-and-access/authorization
  - actions/results
  - testing/resources
prerequisites:
  - tables
filament: TrashedFilter
---

`table.NewTrashedFilter()` lets a user find soft-deleted records in the resource's list.

## Usage

Give the products table a nullable `deleted_at` timestamp and the model a `DeletedAt` field of type `*time.Time`. Register the categories resource alongside Products for the category select. This version of Shop's catalog keeps deleted products for recovery.

::include[../../../go/examples/shop/docs/tables/trashed-filter/admin/products.go#tables/trashed-filter/1]{meta='title="admin/products.go"'}

**Binds to** the timestamp that `SoftDeletes` selects on the model. The callback returns the address of the nullable field, so its result is a `**time.Time`. The filter takes no column argument.

**Checked at boot** by the resource. If you add the filter without configuring the timestamp, registration reports the following problem.

```text
TrashedFilter needs SoftDeletes on its resource
```

## Options

The list starts with active products. With the default filter name, the URL uses `filter[trashed]`.

| Choice | Query value | Records shown |
|---|---|---|
| Without deleted records | Absent or unrecognized | Only products with a null deletion time |
| With deleted records | `1` or `true` | Both active and deleted products |
| Only deleted records | `0` or `false` | Only products with a deletion time |

The [filter](https://pkg.go.dev/halogenhq.dev/halogen/table#TrashedFilter) accepts three settings.

| Method | Effect |
|---|---|
| `Name("removed")` | Uses `filter[removed]` for this choice. |
| `Label("Deleted products")` | Changes the caption. A catalog key can supply the label too. |
| `AlwaysVisible()` | Keeps the control visible alongside the list. |

## Restoring and deleting for good

**Delete** sets the timestamp. On a deleted record, the menu drops **Delete** and offers the recovery actions that the [policy](../../users-and-access/authorization.md#policies-and-scopes) allows. **Restore** clears the timestamp. **Force delete** asks for confirmation and removes the record permanently. Foreign keys can still prevent removal of a product that an order references.

Both policy functions are required. Shop's `keepsCatalog` ability allows admins and denies staff.

::include[../../../go/examples/shop/policies/policies.go#tables/trashed-filter/3]{meta='title="policies/policies.go"'}

The filter changes which rows you can find. It grants neither ability. A user who may restore a product can also [restore it from the delete toast](../../actions/results.md#restore-a-deleted-record).

## Testing

Boot the test panel with the products resource above. The test creates two products, deletes one and opens the trash as the same admin.

::include[../../../go/examples/shop/docs/tables/trashed-filter/tests/products_test.go#tables/trashed-filter/4]{meta='title="tests/products_test.go"'}

Also visit the ordinary list and the list with `filter[trashed]=1`. Test `restore` and `force-delete` with each role, then read the product again to distinguish recovery from permanent deletion.

## See also

- **Reference** [Filter basics](filter-basics.md)
- **How-to** [Lay out filters](filter-layout.md)
- **Testing** [Test resource pages and writes](../testing/resources.md#test-the-trash)
