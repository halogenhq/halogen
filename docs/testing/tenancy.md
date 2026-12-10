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

Check that tenant members can reach their own records and can't read or change records owned by another tenant.

Before you start: [Set up tests](set-up.md) and configure [tenancy](../panels/tenancy.md). Shop's panel has no tenant configured; these checks apply to applications that give stores separate tenant contexts.

## Send requests under a tenant

Call `tenant(&store)` after `app.halogen()` or `panel::<P>()`. Requests use the tenant's route key or configured slug attribute. Default paths look like `/admin/lisbon/orders`; `tenant_route_prefix("store")` adds `/store/` before the tenant segment. A [tenant domain](../panels/tenant-domains.md) instead produces a host such as `http://lisbon.example.com/admin/orders`.

Create membership and ownership fixtures explicitly. Reuse the tenant through a factory relationship state or `recycle(&store)` so related records belong to the selected store.

Unknown tenants and non-members receive `404`. The panel's outer path redirects a member to their default tenant. Login, multi-factor challenge, password confirmation and impersonation stop routes stay outside the tenant. Page props identify the selected tenant in `panel.tenant` and its base path in `panel.path`. Selecting a tenant on a panel without tenancy panics.

## Check reads and writes across tenants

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

`assert_tenant_isolation::<R, _>(&app, &user, &own, &foreign_record)` selects the panel registering `R`. Supply a member of `own` and a record owned by another tenant. The helper passes the user's multi-factor challenge and checks that:

- ordinary and searched lists omit the record;
- View, edit, update, Precognition update, deletion and relation-manager creates can't reach it;
- bulk deletion writes nothing;
- relationship fields and filters omit it, with and without search;
- uploads can't target it;
- exporting its key produces no row, and global search exposes no link.

The helper reads the model's table directly, past every query scope and tenant condition, on the model's connection. It verifies that both the record and the table's record count stay unchanged. Failures name the request that crossed the boundary. Run it for every tenant-owned resource; test shared access explicitly for resources using `without_tenant_scope`.

## Check ownership on create

`assert_tenant_owns::<R, _>(&app, &user, &own, forged, foreign)` checks create inputs typed as `FormData<R::Model>`.

The `forged` input names another tenant in the ownership column. Creation must store the record under `own`, and an unfiltered list must count it on at least one tab. The `foreign` iterable supplies relationship values from other tenants; each input must fail validation without creating a record.

Fill all other required fields so each rejection tests the relationship boundary. Storage assertions bypass query scopes, so a hidden misplaced record can't make the check pass.

## Run your own code under a tenant

Outside a request, test code has no identified tenant. Tenant-scoped queries return no records and resource URL helpers have no tenant segment.

Select the tenant on a `TestPanel` and call `scope(async || ..)` to enter its panel and tenant context. Use `app.halogen::<User>()` if no request infers the user model. Build URLs such as `OrderResource::create_url_with(..)` inside the scope, then visit them with `app.get`.

`import_row`, `export_rows` and `export_rows_with` enter context themselves. Run a tenant-aware record store's contract assertion inside `scope` too.

## Run queued work under the tenant

Queued actions, exports, import workflows and discussion notifications keep the originating panel and tenant. Jobs, callbacks and workflow steps enter that context before reading records.

Hold work with framework fakes and execute it through `app.job(..)`, `app.callback(..)` or `app.run_import_workflow::<R>(..)`. Check affected ownership and notification links. Store a test-created `QueuedImport` inside `scope` so it keeps its context.

Jobs dispatched from panel hooks also inherit dispatch context. Application code that queries outside a panel must apply its own tenant scope through `halogen::tenancy::key` or the resource's `scoped_query`.

## Test subscription checks

For a panel [requiring a subscription](../panels/tenant-billing.md), check subscribed and unsubscribed fixtures separately. Unsubscribed page visits and form writes redirect to billing with `303`; JSON requests return `402`.

Use `assert_redirect_to`, then visit with `with_cookies_from(&response)` to inspect the warning with `assert_notified(Status::Warning, ..)`. Configure the billing provider's `is_subscribed` result from the fixture data.

## See also

- Guide: [Multi-tenancy](../panels/tenancy.md)
- Guide: [Serve tenants on their own domains](../panels/tenant-domains.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Reference: [`halogen::testing`](reference.md#checks-of-a-whole-resource-or-panel)
