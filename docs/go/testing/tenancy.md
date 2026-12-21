---
title: Test tenant isolation
description: Check scoped reads, forged ownership, queued context and tenant subscriptions.
type: how-to
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - testing/set-up
---

Prove that members reach their own store's records and can't read or change another store's. Use a panel with [tenants](../../users-and-access/tenancy.md), set up as [the tenancy guide](../../users-and-access/tenancy.md#set-up) shows, at `/shops/{tenant}`. Shop's running panel has no tenants.

## Send requests under a tenant

Make the user a member of the store, then send requests to the store's paths, such as `/shops/audio/orders` for the store whose route key is `audio`. A panel with tenant domains takes the tenant from the request's host instead.

An unknown tenant answers `404`, and so does a store that the user isn't a member of. The login and the multi-factor challenge stay outside the tenant, at the panel's own path.

## Check reads and writes across tenants

`halogentest.AssertTenantIsolation(t, client, panel, resource, &user, own, &foreign)` sends every request that the panel accepts for `foreign`, a record of another tenant, as `user` under `own`:

- The list and its search leave the record out, and its View and Edit pages answer `404`.
- Its update, a Precognition request, the delete action, a bulk delete and a relation manager's create change nothing.
- The relationship fields and filters that choose records leave it out.
- An upload for its Edit page is refused, an export of its key holds no row, and the global search finds no link to it.

The assertion then reads storage past every scope, and the record and the table's count must be unchanged.

Run it for each resource whose records a tenant owns. A helper in your test package keeps the panel and the resource in one place:

::include[../../../go/examples/shop/docs/testing/tenancy/tests/tenancy.go#testing/tenancy/1]{meta='title="tests/tenancy.go"'}

A resource over a record store takes `halogentest.AssertStoreTenantIsolation`, with a `StoredRecords` that reads the store past its scope. [Check a record store](extensions.md#check-a-record-store) covers the store's own checks.

## Check ownership on create

`halogentest.AssertTenantOwns(t, client, panel, resource, &user, own, forged, foreign...)` takes maps of a create's input. Fill every other required field in each map, so a failure names the ownership rule.

- `forged` names another tenant in the ownership column, as a forged request would. The create must save one record, which the list under `own` counts without its filters, since the panel took the column from the tenant.
- Each map of `foreign` holds a relationship value of another tenant, such as another store's customer. Each must fail its validation and save nothing.

## Run your own code under a tenant

Outside a request, a tenant-scoped query reads no rows, and a resource's URLs have no tenant. `halogentest.InTenant(t, ctx, panel, &store)` returns a context inside the panel under that store, as the panel's `InTenant` does. Use it to test a resource's `ScopedQuery`, its URL helpers or a command of your own. `halogentest.ImportRow` takes the panel and the tenant's route key itself.

## Run queued work under the tenant

The jobs that a request dispatches carry its panel and its tenant. Queued actions, exports, imports and notifications run under the tenant they were started from, and `tenancy.Key(ctx)` reads the tenant's key in your own jobs and listeners.

Under `queuetest.New(client)`, attempt the recorded jobs with `client.Attempt`, then check what they own and the links they build. A query of your own outside the panel's work enters the tenant with `InTenant`.

## Test subscription checks

Test a subscribed store and an unsubscribed one against your billing provider. A page or a write that `RequiresTenantSubscription` refuses never reaches its handler. A request that expects JSON gets `402`, and any other a `303` to the store's billing page with a warning toast. Follow the redirect with the response's cookies to read the toast.

## See also

- How-to: [Set up a tenant-aware panel](../../users-and-access/tenancy.md#set-up)
- Testing: [Test server extensions and stores](extensions.md)
- Testing: [Smoke-test every resource](smoke-tests.md)
- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
