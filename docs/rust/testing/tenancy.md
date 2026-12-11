---
title: Test tenant isolation
description: Check scoped reads, forged ownership, queued context and tenant subscriptions.
type: how-to
related:
  - testing/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - testing/set-up
---

Prove members can reach their own records and cannot read or change another tenant’s records. Shop’s running panel has no tenants; configure the [tenancy guide](../tenancy/index.md) declarations for these checks.

## Send requests under a tenant

Create membership and call `tenant(&store)` before requests. Paths use the tenant route key or configured slug; domain tenancy selects its host. Unknown tenants and non-members return `404`. Login and challenge routes stay outside tenancy. Selecting a tenant on an unconfigured panel panics.

## Check reads and writes across tenants

`assert_tenant_isolation::<R, _>(&app, &user, &own, &foreign_record)` probes lists, record pages, writes, Precognition, bulk deletion, relationship choices, uploads, exports and global search. It checks storage directly, bypassing scopes, to prove the record and table count stay unchanged. Run it for each tenant-owned model resource.

```rust,no_run,test_harness {title="tests/support/tenancy.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::tenancy::Tenant;
use halogen::testing::prelude::*;
use laravel::Application;

pub async fn assert_orders_stay_in_their_store<T: Tenant>(
    app: &Application,
    user: &User,
    own: &T,
    foreign_order: &Order,
) -> laravel::Result<()> {
    assert_tenant_isolation::<OrderResource, T>(app, user, own, foreign_order).await
}
```

## Check ownership on create

Pass forged ownership and foreign relationship inputs to `assert_tenant_owns`. These are `FormData<R::Model>` values with all unrelated required fields filled. The created record must belong to the selected tenant and appear in its unfiltered list; foreign relationships must fail without storing a record.

## Run your own code under a tenant

Outside requests, tenant-scoped queries return no rows and URLs have no selected tenant. Enter context through `tenant(&store).scope(async || ..)`. Import-row and export-row helpers enter context themselves. Store contract assertions need explicit scope.

## Run queued work under the tenant

Queued actions, imports, exports and notifications retain originating context. Use fakes and execute jobs or workflow steps to check ownership and generated links. Store `QueuedImport` inside scope. Application queries outside panel work must establish their own scope.

## Test subscription checks

Test subscribed and unsubscribed fixtures against the billing provider. Refused page and form requests redirect to billing with `303`; JSON returns `402`. Carry response cookies into a visit to inspect the warning notification.

## See also

- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Smoke-test every resource](../testing/smoke-tests.md)
- Reference: [Testing helpers and assertions](../testing/reference.md)
