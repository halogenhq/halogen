---
title: Tenant boundaries
description: Learn how membership, ownership and policies limit the records a shop's team can reach.
type: explanation
related:
  - tenancy/set-up
  - tenancy/domains
  - tenancy/ownership
  - testing/tenancy
prerequisites:
  - concepts/authorization
filament: Tenancy
---

Sam works at Audio. Olivia manages both Audio and Books. Each can open Audio's panel, but only Olivia can switch to Books. Even Olivia should see only Audio's coupons while working in Audio.

## The request boundary

A [tenant-aware panel](set-up.md) takes the store from a path like `/shops/audio` or a [host name](domains.md). After the account checks, Halogen looks up the store and calls the member's `CanAccessTenant`. A missing store and a store outside the member's team both give a `404`.

The selected key travels in the request context. A callback registered with `TenantMiddleware` runs after identification and before the subscription check. A store can therefore keep a billing page available while other pages require a subscription.

## Record boundaries

Each model resource declares who owns its records. Use `TenantOwnershipRelationship` with a column for coupons that belong to one store, a parent relation for records owned through another resource, or a join table for suppliers serving several stores. On creation Halogen fills the direct key or attaches the store through the join table.

Use `WithoutTenantScope` for a shared catalog. A record store must restrict its own reads and writes. In either case [policies](../users-and-access/policies.md) decide which operations a member may perform.

## Why it works this way

Membership answers which store a user may enter. Ownership restricts the records a resource can find there, even when a user knows another store's record key. A policy can then let Sam read a coupon and reserve changes for Olivia.

A model query has no automatic store restriction. In a tenant request, use the registered resource's `ScopedQuery(ctx)` for counts and lookups. For a direct query, read `tenancy.Key[int64](ctx)`, check the boolean result and filter by the key. Never assume a store was selected in a console command.

## Guides

- [Set up a tenant-aware panel](set-up.md) to define team membership and the first store a user sees.
- [Serve tenants on their own domains](domains.md) to put the store name in the host.

## Reference

- [Tenant and membership interfaces](https://pkg.go.dev/halogenhq.dev/halogen/tenancy)
- [Panel and resource declarations](../reference/server-api.md#the-crate-root)

## See also

- Explanation: [Policies and record scopes](../concepts/authorization.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Testing: [Test authorization](../testing/authorization.md)
