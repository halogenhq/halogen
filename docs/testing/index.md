---
title: Getting Started
description: Choose a panel test, check the release against its database and start the services that handle background work.
type: explanation
related:
  - test-and-deploy/set-up-tests
  - test-and-deploy/deployment
  - test-and-deploy/doctor
  - test-and-deploy/security
---

Test a workflow under the roles that use it. In Shop, staff can find a pending order and ship it once. Before a release takes traffic, check that its database, storage and workers support the same workflow.

Shop creates two orders whose numbers match the search. The **Pending** tab should return only one. Check its number as well as the count. A count alone would pass if the list showed only the shipped order.

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/index.rs#test-and-deploy/index/2]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/index/tests/orders_test.go#test-and-deploy/index/2]{meta='title="tests/orders_test.go"'}

## Testing

Use HTTP requests for policies, queries and writes. Install a Laravel fake before a request to inspect dispatched work. Run the listener itself when you need to check its effect. Open a browser for focus, keyboard controls and layout.

- [Set up tests](set-up-tests.md) with an isolated database, then run a smoke test for each role.
- [Test resources, forms and tables](test-resources.md) to check the values a page sends and the changes a save makes.
- [Test actions, accounts and events](test-actions.md) to verify a shipment, a sign-in or a tenant boundary.
- [Test plugins, APIs and the assistant](test-extensions.md) to check what a client can read and change.

## Deployment

The renderer ships inside the application binary. Build your own themes and asset modules before packaging the release.

1. [Review access and data exposure](security.md).
2. [Deploy the panel](deployment.md) and run migrations once.
3. [Run the doctor](doctor.md) against the migrated database.
4. [Restart workers and check shared storage](workers.md). Verify readiness before opening traffic.
5. [Measure performance](performance.md) on a busy list and its most common searches.
