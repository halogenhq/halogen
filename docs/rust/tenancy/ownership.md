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

Choose one ownership rule for each model-backed resource.

| Declaration | Records the store can reach | On creation |
|---|---|---|
| Tenant key column | Rows with the store's key | Fill the key from the request |
| Belongs-to parent | Rows whose parent belongs to the store | Check ownership through the parent |
| Belongs-to-many tenant relation | Rows joined to the store | Attach the store through the pivot |
| `without_tenant_scope` | Shared rows | Leave ownership unset |

A missing declaration stops the panel at boot.

```text
the `categories` resource doesn't say whose its records are, in a panel whose tenants are `Store`: own them with `tenant = Store, tenant_ownership_relationship = ..`, or share them between every tenant with `without_tenant_scope`
```

## Own records through a tenant key

On `CouponResource`, set `tenant = Store` and `tenant_ownership_relationship = Coupon::store_id`. The form takes a code up to 32 characters and a discount from 1 to 100. The table lets users search the code and shows the discount with a percent sign.

::include[../../../rust/examples/shop/docs/tenancy/src/ownership.rs#tenancy/ownership/2]{meta='title="src/admin/resources/coupons.rs"'}

`CouponPolicy` lets team members list coupons and limits writes to admins. The request supplies `store_id` regardless of submitted input. Halogen rejects a form field, editable or searchable column, or filter over that key at boot. Rust rejects optional keys, mismatched key types and incomplete declarations.

For ownership through a parent, supply its typed belongs-to relation and register the parent's tenant-owned resource. The parent must supply the ownership condition. A missing registration fails boot. Choose either ownership or `without_tenant_scope`.

## Share a resource deliberately

Add `without_tenant_scope` to share the category list. This simple resource uses `Category::name` for the required input, list column and record title.

::include[../../../rust/examples/shop/docs/tenancy/src/ownership.rs#tenancy/ownership/3]{meta='title="src/admin/resources/categories.rs"'}

`CategoryPolicy` and the resource query still apply. [Record stores](../../resources/record-stores.md) handle tenant access themselves and take no model ownership declaration.

## Own records through a join table

Set `tenant_ownership_relationship = Supplier::stores` to share suppliers with a subset of stores. The resource collects the supplier's name and email. `SupplierPolicy` allows listing and reserves creation, updates and deletion for admins.

::include[../../../rust/examples/shop/docs/tenancy/src/ownership.rs#tenancy/ownership/4]{meta='title="src/admin/resources/suppliers.rs"'}

The belongs-to-many relation must target `Store`. Its pivot can hold only the two keys. Rust rejects another target or extra pivot data.

Creation attaches the selected store. A [`create_record`](../../resources/lifecycle-hooks.md#replacing-writes) that attaches it itself leaves one link, since Halogen attaches only a store the record lacks. Use application code or an authorized action to add another membership. Requests from stores outside the relation can't find the supplier.

## Keep values unique within a tenant

On directly owned coupons, `unique()` checks the current store. Two stores can each use `WELCOME10`. A second copy in either store fails validation. Match the database constraint to that scope. For global uniqueness, supply an explicit [`Rule::unique`](../forms/validation.md).

A parent-owned table lacks a direct tenant key. Automatic `unique()` fails boot with the field and parent relation. Use an explicit rule that covers the intended records or choose direct ownership.

## Query and write within the boundary

Generated queries apply ownership before your resource query hook. Saves check ownership inside the transaction. A write that moves a record outside the store rolls back with `403`. The boundary also applies to relation mutations and background resource operations.

Direct model queries have no automatic tenant scope. Use `CouponResource::scoped_query(&user)?` for the resource restrictions. For an application query, read `halogen::tenancy::key::<Store>()?` and filter on it explicitly.

Jobs dispatched from a tenant request inherit its context. Queued actions, imports and exports carry the panel and tenant. For console commands and schedules without a selected tenant, iterate stores and filter each query. Tests can establish the context with `.tenant(&store).scope(async || ..)`.

## See also

- **Explanation** [Tenant boundaries](index.md)
- **How-to** [Scope resource queries](../resources/scoping.md)
- **Testing** [Test tenant isolation](../testing/tenancy.md)
