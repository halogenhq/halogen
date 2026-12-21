---
title: "Assign tenant ownership to records"
description: Declare direct, parent or pivot ownership, protect tenant keys and carry the selected store into background queries.
type: how-to
related:
  - tenancy/set-up
  - resources/scoping
  - forms/validation
  - testing/tenancy
prerequisites:
  - tenancy
  - concepts/authorization
filament: Tenancy
---

Keep coupons within one store, share categories across all stores and make suppliers available to selected stores. Start by [identifying the store](set-up.md) on each request.

## Choose an ownership declaration

`TenantOwnershipRelationship` takes a pointer into the model's probe. The kind of field it points to decides how the store owns the records:

| Declaration | Records the store can reach | On creation |
|---|---|---|
| A column of the tenant's key, `func(c *models.Coupon) *int64 { return &c.StoreID }` | Rows with the store's key | Fill the key from the request |
| A belongs-to relationship, `func(i *models.OrderItem) **models.Order { return &i.Order }` | Rows whose parent belongs to the store | Check ownership through the parent |
| A belongs-to-many relationship to the tenants, `func(s *models.Supplier) *[]models.Store { return &s.Stores }` | Rows joined to the store | Attach the store through the join table |
| `WithoutTenantScope` | Shared rows | Leave ownership unset |

Each resource of a panel with tenants makes that choice, and a missing one fails the boot:

```text
halogen: the shops panel's tags resource doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope
```

## Own records through a tenant key

Point at the coupon's `StoreID` and keep that column out of the form:

::include[../../../go/examples/shop/docs/tenancy/ownership/coupons/coupons.go#tenancy/ownership/2]{meta='title="admin/coupons.go"'}

The request supplies the tenant key, whatever the input holds. The boot refuses a form field, an editable or searchable column and a filter over that key:

```text
halogen: the shops panel's coupons resource: its form field store_id writes the column store_id, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

For ownership through a parent, point at a belongs-to relationship and register the parent's tenant-owned resource, which gives the ownership condition. The boot refuses ownership beside `WithoutTenantScope`.

## Share a resource deliberately

`WithoutTenantScope` shares the categories between every store:

::include[../../../go/examples/shop/docs/tenancy/ownership/categories/categories.go#tenancy/ownership/3]{meta='title="admin/categories.go"'}

A shared resource still applies its `QueryFunc` and its policy. A resource over a [record store](../../resources/record-stores.md) handles tenant access in the store and takes no ownership declaration.

## Own records through a join table

A supplier may belong to selected stores:

::include[../../../go/examples/shop/docs/tenancy/ownership/suppliers/suppliers.go#tenancy/ownership/4]{meta='title="admin/suppliers.go"'}

The relationship targets the tenant model through a join table of the two keys, `store_supplier`. A relationship of another kind, such as a has-many, fails the boot.

Creation attaches the record to the selected store. A [`CreateRecordFunc`](../../resources/lifecycle-hooks.md#replacing-writes) that attaches it itself leaves one link, since Halogen attaches only a store the record lacks. Another membership needs application code or an authorized action. A request from a store outside the relationship can't find the supplier.

## Keep values unique within a tenant

On a resource whose tenant is in a column or a join table, `Unique` checks only the selected store's records. Two stores can each use the coupon code `WELCOME10`, and a second copy within one store fails validation. Use `UniqueWhere` for another boundary. Keep the database's unique index on the same columns, as `coupons`' index on `store_id` and `code` is.

A resource owned through a parent has no tenant key in its table, so `Unique` alone fails the boot. The error names the field and the parent relationship, and asks for `UniqueWhere` or direct ownership.

## Query and write within the boundary

The resource's reads apply tenant ownership before its `QueryFunc`, and its writes find the record within that scope, so a record of another store answers `404`. Halogen's queued actions, imports and exports run under the tenant of the request that dispatched them. A job of yours reads it with `tenancy.Key`, from the JSON that its payload carries.

Direct model queries stay unscoped. Use the resource's [`ScopedQuery(ctx)`](../resources/scoping.md) for all of its restrictions, or filter by the key that `tenancy.Key[int64](ctx)` returns in an application query.

Code that no request of the panel runs, such as a console command or a scheduled task, has no selected tenant. Iterate the stores and call the panel's `InTenant(ctx, &store)` for each. The context it returns gives the resources' `ScopedQuery` and URL helpers that store, and the jobs it dispatches carry it.

## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Scope resource queries](../resources/scoping.md)
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
