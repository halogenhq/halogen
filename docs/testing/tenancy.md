---
title: Test tenant isolation
description: Send requests under a tenant, hold each tenant-owned resource to its tenant in one call, and run your own code and queued work there.
type: how-to
related:
  - panels/tenancy
  - panels/tenant-domains
  - panels/tenant-billing
  - testing/smoke-tests
prerequisites:
  - panels/tenancy
---

Check that a tenant's users reach their own tenant's records and nothing of another's, through every request the panel answers.

Before you start: [Set up tests](set-up.md), and a panel with [tenants](../panels/tenancy.md). The samples here read as Shop would if it ran several stores, each a tenant `Store` that owns its orders, products and customers.

## Send requests under a tenant

`tenant(&store)` sends the requests that follow under one tenant of the panel, after `app.halogen()` or `panel::<P>()`. The helpers build each URL as the tenant's route spells it: `/admin/{tenant}` by its slug, `/admin/store/{tenant}` with the panel's `tenant_route_prefix`, or the panel's path on the tenant's own host, as `http://lisbon.example.com/admin`, with a [tenant domain](../panels/tenant-domains.md). Every page of the panel answers there, its uploads, global search and broadcasting endpoint included:

- `app.halogen().tenant(&lisbon).index::<OrderResource>()` lists the Lisbon store's orders at `/admin/lisbon/orders`;
- the user must belong to the tenant: make them a member in the test, through the relation your tenant model declares;
- each record the test reads is made under the tenant, by giving its factory the tenant, or with `recycle(&lisbon)`, which every factory the record's own makes reuses. A factory left to itself makes a tenant of its own for the record, which a request under Lisbon never reaches.

A tenant that the user doesn't belong to answers `404` to every page and write, as one that doesn't exist does, so a user learns nothing of another store from its URL. The panel's own path redirects a member to their default tenant, `/admin` to `/admin/lisbon`. The pages before a tenant stay on the panel's path: the login, the multi-factor challenge, the confirm page and the end of an impersonation. A page of the panel carries the tenant in `panel.tenant`, and `panel.path` holds its path, as `/admin/lisbon`. `tenant` panics on a panel without tenants, which has no such routes.

## Hold a resource to its tenant

`assert_tenant_isolation::<R, _>(&app, &user, &own, &record)` takes a `record` of another tenant and sends every request of the panel that could reach it, as `user` under their tenant `own`, past their multi-factor challenge:

- the list, and the list searched for the record's title, which must leave it out;
- its View and edit pages, which must answer `404`;
- its update with its own values changed, and a Precognition request of it, `DeleteAction` and `DeleteBulkAction` on it, which must write nothing and answer no success;
- a create of each of the resource's relation managers under it, which must answer `404`;
- the options of every relationship field and filter of the panel's resources that relate to the record's model, searched for its title or not, which must leave it out;
- an upload to the resource's first file field for its edit page, which must be refused;
- an export of its key alone, which must export no row;
- the global search for its title, which must find no link to it.

Once every request is sent, the record must be as it was stored, and the model must hold as many records. For Shop's orders under two stores, the call reads `assert_tenant_isolation::<OrderResource, _>(&app, &manager, &lisbon, &porto_order).await?`, with `porto_order` an order of the Porto store.

## Check what a create belongs to

`assert_tenant_owns::<R, _>(&app, &user, &own, forged, foreign)` creates records under the user's own tenant:

- `forged` is a create whose ownership column names another tenant, as `FormData::new().set(Order::number, "10263").set(Order::store_id, porto.id)`. It must save one record, under `own`, since the panel takes the column from the request's tenant. The list under `own` must count it with its filters cleared, on one of its tabs at least, so a record that the list's default filter leaves out counts too;
- each of `foreign` is a create with a relationship value of another tenant, as an order for a customer of the Porto store. It must be refused with a validation error and save nothing.

Both functions read the records as the database stores them, past every query scope and tenant, through the `StoredRecords` that the model's `halogen::columns!` line implements, so a request that wrote anything fails the assertion even when the panel hides what it wrote. A failure names the request and what it reached, as "under another tenant, the `orders` record's edit page answered 200 OK".

Run both for every resource that a tenant owns. A resource that is `without_tenant_scope`, shared by every tenant, gets neither, and your own queries outside the panel keep to a tenant through `halogen::tenancy::key` or the resource's `scoped_query`, which tests of that code check.

## Run your own code under a tenant

A test's own code runs outside any request, so no tenant was identified there: a resource's own method finds none of a tenant-owned resource's records, and a URL that a resource or a page builds, such as `OrderResource::create_url_with(..)` or `action_url`, leads outside every tenant. `scope(async || ..)` runs the code as a request of the panel runs its code, in the panel and under the tenant that the `TestPanel` names, and returns what the code returns. `app.halogen::<User>().tenant(&lisbon).scope(async || OrderResource::create_url_with(|data| data.set(Order::customer_id, ana.id))).await?` builds the create page's URL under the Lisbon store, `/admin/lisbon/orders/create?…`, which the test then visits with `app.get(&url)`.

`scope` names no resource, so `app.halogen::<User>()` names the panel's user model. `import_row`, `export_rows` and `export_rows_with` run under their `TestPanel`'s tenant by themselves, and so does a record store's `assert_store_conforms` when it runs inside `scope`.

## Run queued work under the tenant

Halogen's queued work keeps the panel and the tenant of the request that queued it, and enters them as each of its jobs, its callback or its workflow's steps starts: a queued action's run, an export over a queue batch, an import's workflow, and a discussion's notification. A test that holds the work with the queue fake and runs it a piece at a time, with `app.job(..)`, `app.callback(..)` or `app.run_import_workflow::<R>(..)`, runs each under the request's tenant, so the work reaches that tenant's records alone, and the notification that ends it links under the tenant. An import that a test stores itself with `QueuedImport::store` takes the tenant it is stored under, so the test stores it inside `scope`.

The framework's queue hands each job the hidden context of the code that dispatched it, so your own job, dispatched from a hook of the panel, reads the tenant with `halogen::tenancy::key` as the request did. Test it by running the job under the fake and checking what it wrote.

## Test a subscription

A panel that [requires a subscription](../panels/tenant-billing.md) answers an unsubscribed tenant's visit and form's write with `303` to its billing page, which `assert_redirect_to` checks, and a request that expects JSON with `402`. The toast that says why shows on the next page the session reaches, which a request with `with_cookies_from(&visit)` opens and `assert_notified(Status::Warning, ..)` reads. The billing provider is your application's own type, which answers `is_subscribed` from the test's data.

## See also

- Guide: [Multi-tenancy](../panels/tenancy.md)
- Guide: [Serve tenants on their own domains](../panels/tenant-domains.md)
- Guide: [Smoke-test every resource](smoke-tests.md)
- Reference: [`halogen::testing`](reference.md#checks-of-a-whole-resource-or-panel)
