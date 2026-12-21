---
title: Testing a panel
description: Check what each role sees and changes through HTTP requests, framework fakes and browser tests.
type: explanation
related:
  - testing/forms
  - testing/browser-tests
  - getting-started/tutorial
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

Start with a decision the panel makes for a user. An HTTP test can tell you which orders a staff member sees. A framework fake can tell you which events a write dispatched. A browser test can tell you where focus goes when a modal closes.

## A first request

Shop's `tests.New(t)` boots the application with its seed in an isolated database. Create a staff member and two orders that match the same search. Only one belongs in **Pending**.

::include[../../../go/examples/shop/docs/testing/index/tests/orders_test.go#testing/index/2]{meta='title="tests/orders_test.go"'}

`ActingAs` supplies the user for the [request](../../getting-started/how-it-works.md#request-lifecycle). The request reaches the policies before the page reads its props or a write validates its input, and a write's response comes after its transaction commits. `AssertOK` checks that the list opened. `halogentest.ReadList` reads its table, whose assertions chain: `AssertTableColumnExists` looks up the column by its name in the schema, and the record assertions take the order's route key, its number.

Both numbers contain `8700`. If the tab stops filtering, the search still finds both orders and the count fails. If the list hides both, the assertion for the pending number fails too.

## Why it works this way

The test reaches the panel through the same routes and policies the browser uses. The assertions read the Inertia response, so you can test a policy or a query without depending on how a renderer lays out a row. `halogentest` checks every page it reads against the [page contract](../../shared/pages.md). A list and a relation manager's table share one set of assertions, so a check that you write for a list reads the same for an order's items.

Start each resource with a smoke test and a schema snapshot for each role. Add cases for the decisions specific to your application, including refusals. For a side effect, install the framework fake before the request and check it afterward. Use a real listener when its work is what you want to observe.

## Guides

- [Set up tests](set-up.md) with a database per test and a user of each role.
- [Smoke-test every resource](smoke-tests.md), and check that each panel boots and matches the database.
- [Test resource pages and writes](resources.md) for lists, create and edit pages, validation and conflicts.
- [Test forms](forms.md) for field access, validation errors and changes to live fields.
- [Test tables](tables.md) for sorting, searching, filters, tabs and pagination.
- [Test actions](actions.md) for record, bulk, header and queued runs, their modals and their undo.
- [Test authorization](authorization.md) for what each role reaches and a snapshot of what it sees.
- [Test pages, dashboards and widgets](pages-and-widgets.md) for their access, forms, uploads and widget data.
- [Test events, notifications and collaboration](events-and-notifications.md) through Laravel Go's fakes.
- [Test account flows](accounts.md) for challenges, passkeys, confirmations and impersonation.
- [Test exports and imports](exports-and-imports.md) row by row, through the dialogs and through the queue.
- [Test server extensions and stores](extensions.md) for plugins, component props, record stores and renderers.
- [Test tenant isolation](tenancy.md) for scoped reads, forged ownership and subscriptions.
- [Test the MCP server](mcp.md) for an AI client's tools, confirmations, refusals and tasks.
- [Test the HTTP API](http-api.md) for a script's grants, problems, version preconditions and queued runs.
- [Test in a browser](browser-tests.md) for keyboard interaction, feedback and accessibility.

## Reference

The [`halogentest` package](https://pkg.go.dev/halogenhq.dev/halogen/halogentest) supplies the panel assertions. Use them alongside Laravel Go's HTTP assertions. Check the status and destination first so a redirect to login doesn't look like a missing table.

## See also

- Explanation: [Types, boot checks and request checks](../../getting-started/how-it-works.md#type-safety)
- How-to: [Write an action](../../actions/index.md#write-an-action)
- Testing: [Test frontend contracts and accessibility](../../shared/write-a-renderer.md#frontend-conformance)
