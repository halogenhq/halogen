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

Create two stores and a member of the first. Check a record the member can reach, then try one owned by the second store. Use a [tenant panel](../../users-and-access/tenancy.md) for these tests. Shop's default admin panel has no tenant.

## Send requests under a tenant

Create the membership before selecting `tenant(&store)` on the test panel. Halogen uses the store's route key or configured slug in the path. Domain tenancy selects the host instead. Calling `tenant` on a panel without tenancy panics.

Check `404` for an unknown store and for a store the user hasn't joined. Login and second-factor challenges use the outer panel path.

## Check reads and writes across tenants

For a tenant-owned orders resource, put this helper in your test support module. It accepts any `T: Tenant`. Pass the application, member, member's store and an order from the other store.

::include[../../../rust/examples/shop/docs/testing/tests/samples/tenancy.rs#testing/tenancy/1]{meta='title="tests/support/tenancy.rs"'}

Call the helper from a test with both stores populated. `assert_tenant_isolation` probes the list, individual pages, writes, Precognition, bulk deletion, relationship options, uploads, exports and global search. It reads storage outside the scope to check that the foreign order and table count stayed intact. Repeat for each tenant-owned model resource.

## Check ownership on create

Give `assert_tenant_owns` two kinds of `FormData<R::Model>`. Fill every unrelated required field so a validation failure identifies the ownership rule.

- Name the other store in the ownership column. The created record must belong to the selected store and appear in its unfiltered list.
- Choose a related record from the other store. Validation must fail without adding a row.

## Run your own code under a tenant

A tenant-scoped query outside a request has no rows to return. URL helpers also lack a selected tenant. Wrap your code in `tenant(&store).scope(async || ..)`. Row helpers for imports and exports establish context themselves. [Record store checks](extensions.md#check-a-record-store) need an explicit scope.

## Run queued work under the tenant

Use fakes to capture actions, imports, exports and notifications. Store a `QueuedImport` inside the scope. Run the jobs or workflow steps and check the owning store and links. Panel work restores its originating tenant. Give independent application queries their own scope.

## Test subscription checks

Exercise the billing provider with a subscribed store and one without a subscription. Expect a `303` to billing for refused visits and form submissions. Carry the response cookies into the next visit to check the warning toast. A JSON request gets `402`.

## See also

- **Explanation** [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- **Testing** [Smoke-test every resource](../testing/smoke-tests.md)
- **Reference** [Testing helpers and assertions](../testing/reference.md)
