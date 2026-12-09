---
title: Test tenant isolation
description: Check tenant-owned records, forged ownership, foreign relationships, tenant context, queued work and subscription checks.
type: how-to
related:
  - panels/tenancy
  - panels/tenant-domains
  - panels/tenant-billing
  - testing/smoke-tests
prerequisites:
  - panels/tenancy
---

Check that a tenant’s users reach their own records and cannot read or change another tenant’s records.

Before you start: [Set up tests](set-up.md) and configure [tenancy](../panels/tenancy.md) in your application. Shop’s panel serves one store; these checks apply when your application gives each store its own tenant.

## Send requests under a tenant

Call `tenant(&tenant)` after `app.halogen()` or `panel::<P>()`. It builds each request under that tenant, using the panel’s route key or `tenant_slug_attribute`:

- With the default path, a store whose tenant segment is `lisbon` opens its orders at `/admin/lisbon/orders`.
- With `tenant_route_prefix("store")`, the path is `/admin/store/lisbon/orders`.
- With a [tenant domain](../panels/tenant-domains.md), the request uses the tenant’s host, such as `http://lisbon.example.com/admin/orders`.

Create the user’s membership and the records’ ownership in the fixtures. A factory must reuse the tenant, through its relationship state or `recycle(&tenant)`. A factory that creates its own tenant makes records that the selected tenant cannot reach.

An unknown tenant or one the user does not belong to answers `404`. Visiting the panel’s own path sends a member to their default tenant. Login, the multi-factor challenge, password confirmation and the end of an impersonation stay outside the tenant. Pages carry the tenant in `panel.tenant` and its path in `panel.path`. Calling `tenant` on a panel without tenants panics.

## Check reads and writes across tenants

`assert_tenant_isolation::<R, _>(&app, &user, &own, &foreign_record)` exercises the resource through its registered panel. Pass a user who belongs to `own` and a record that belongs to another tenant. For tenant-owned orders, a test helper takes the tenant and order fixtures:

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

The model’s `halogen::columns!` declaration lets the assertion read the database outside query scopes. The check passes the user’s multi-factor challenge and verifies that:

- the list, both unsearched and searched for the foreign record’s title, omits it;
- its View and edit pages, update, Precognition update, `DeleteAction` and each relation manager’s create answer `404`;
- `DeleteBulkAction` writes nothing;
- relationship fields and filters across the panel omit the record, with and without a search;
- an upload to the resource’s first file field is refused;
- exporting its key exports no row, and global search finds no link to it.

Afterwards, the stored record and the model’s record count must be unchanged. A failure names the request and what it reached. Run the check for each tenant-owned resource. A resource shared through `without_tenant_scope` needs tests of its shared access instead.

## Check ownership on create

`assert_tenant_owns::<R, _>(&app, &user, &own, forged, foreign)` tests two create inputs, each a `FormData` of the resource’s model:

- `forged` supplies another tenant’s key in the ownership column. The create must save one record under `own`. Its list, with filters cleared, must count that record on at least one tab.
- `foreign` is an iterable of create inputs whose relationship fields name another tenant’s records. Each must fail validation and save nothing.

Supply all other required fields so that each refusal tests the foreign relationship. Both checks read stored records outside query scopes, so a write cannot pass because the panel hides its result.

## Run your own code under a tenant

Test code outside a request has no identified tenant. A tenant-owned resource’s scoped query finds no records there, and its URL helpers have no tenant segment.

Call `scope(async || ..)` on a `TestPanel` that selects the tenant to run that code in the panel and tenant context. Name the user model with `app.halogen::<User>()` when no request helper can infer it. Build URLs such as `OrderResource::create_url_with(..)` inside that scope, then visit the returned URL through `app.get`.

`import_row`, `export_rows` and `export_rows_with` enter their `TestPanel`’s context themselves. Run a tenant-aware store’s `assert_store_conforms` inside `scope`.

## Run queued work under the tenant

Queued actions, exports, import workflows and discussion notifications keep the request’s panel and tenant. Each job, callback and workflow step enters that context before reading records.

Hold queued work with the framework’s fake, then run it through `app.job(..)`, `app.callback(..)` or `app.run_import_workflow::<R>(..)`. Check that it writes only the original tenant’s records and that its completion notification links under that tenant. Store an import created by the test through `QueuedImport::store` inside `scope`, so it keeps that context too.

Your own jobs dispatched from panel hooks also carry the framework’s dispatch context. Run them under the fake and assert on what they wrote. Code that queries outside the panel must apply its tenant scope, through `halogen::tenancy::key` or the resource’s `scoped_query`.

## Test subscription checks

A panel that [requires a subscription](../panels/tenant-billing.md) redirects an unsubscribed tenant’s page visits and form writes to its billing page with `303`. A request that expects JSON answers `402`.

Check the redirect with `assert_redirect_to`. Visit the next page with `with_cookies_from(&visit)` to read the warning toast with `assert_notified(Status::Warning, ..)`. Configure the application’s billing provider to answer `is_subscribed` from the test’s data, and test subscribed and unsubscribed tenants separately.

## See also

- Guide: [Multi-tenancy](../panels/tenancy.md)
- Guide: [Serve tenants on their own domains](../panels/tenant-domains.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Reference: [`halogen::testing`](reference.md#checks-of-a-whole-resource-or-panel)
