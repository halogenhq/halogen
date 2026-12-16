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

Keep resource queries and writes inside the selected store. Configure [tenant membership](set-up.md) before declaring which records that store owns.

## Choose an ownership declaration

`TenantOwnershipRelationship` takes a pointer into the model's probe, and the kind of field it points to decides how the store owns the records:

| Declaration | Query and creation behavior |
|---|---|
| A column of the tenant's key, `func(c *models.Coupon) *int64 { return &c.StoreID }` | Filter by the key and fill it on create |
| A belongs-to relationship, `func(i *models.OrderItem) **models.Order { return &i.Order }` | Follow the registered parent's owned resource |
| A belongs-to-many relationship to the tenants, `func(s *models.Supplier) *[]models.Store { return &s.Stores }` | Filter through its join table and attach on create |
| `WithoutTenantScope` | Share records between all tenants |

A resource in a tenant panel must make that choice. Missing ownership fails boot:

```text
halogen: the shops panel's tags resource doesn't say which tenant owns its records: name what holds it with TenantOwnershipRelationship, or share them across tenants with WithoutTenantScope
```

## Own records through a tenant key

Keep the ownership column out of the editable form:

::include[../../../go/examples/shop/docs/tenancy/ownership/coupons/coupons.go#tenancy/ownership/2]{meta='title="admin/coupons.go"'}

The request supplies the tenant key regardless of submitted input. The boot refuses form fields, editable or searchable columns and filters over that key:

```text
halogen: the shops panel's coupons resource: its form field store_id writes the column store_id, which holds the record's tenant: the panel writes it from the request's tenant, so remove the field
```

For parent ownership, point at a belongs-to relationship and register the parent's tenant-owned resource, which provides the ownership condition. Don't combine ownership with `WithoutTenantScope`, which the boot refuses beside it.

## Share a resource deliberately

::include[../../../go/examples/shop/docs/tenancy/ownership/categories/categories.go#tenancy/ownership/3]{meta='title="admin/categories.go"'}

A shared resource still applies its `QueryFunc` and policies. A resource over a record store enforces its own tenant access and uses no model ownership declaration.

## Own records through a join table

A supplier may belong to selected stores:

::include[../../../go/examples/shop/docs/tenancy/ownership/suppliers/suppliers.go#tenancy/ownership/4]{meta='title="admin/suppliers.go"'}

The relationship targets the tenant model through a join table of the two keys, `store_supplier`. A relationship of another kind, such as a has-many, fails the boot. Creation attaches the record to the current store. A `CreateRecordFunc` that attaches it itself leaves one link, since Halogen attaches only a store the record lacks. Additional memberships need application code or an authorized action.

## Keep values unique within a tenant

On a resource whose tenant is in a column or a join table, `Unique` checks only the selected tenant's records. Two stores can each use coupon code `WELCOME10`; a duplicate within one store fails. Use `UniqueWhere` for another boundary, and keep the database's unique index on the same columns, as `coupons`' index on `store_id` and `code` is.

A resource owned through a parent can't use `Unique` alone, because its table has no tenant key: the boot names the field and the parent relationship, and asks for `UniqueWhere` or direct ownership.

## Query and write within the boundary

The resource's reads apply tenant ownership before its `QueryFunc`, and its writes find the record within that scope, so a record of another store is a `404`. Halogen's queued actions, imports and exports run under the tenant of the request that dispatched them, and a job of yours reads it with `tenancy.Key`, as the JSON that its payload carries.

Direct model queries remain unscoped. Use the resource's `ScopedQuery(ctx)` when you need all of its restrictions, or filter by the key that `tenancy.Key[int64](ctx)` returns for an application query.

Code that no request of the panel runs, such as a console command or a scheduled task, has no selected tenant: iterate the stores and call the panel's `InTenant(ctx, &store)` for each, which gives the resources' `ScopedQuery` and URL helpers that store, and the jobs it dispatches carry it.

## See also

- How-to: [Set up a tenant-aware panel](set-up.md)
- How-to: [Validate input](../forms/validation.md)
- How-to: [Require a tenant subscription](billing.md)
- Explanation: [Tenant boundaries](index.md)
