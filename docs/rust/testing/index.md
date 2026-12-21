---
title: Testing a panel
description: Choose HTTP tests, framework fakes and browser checks for your panel’s behavior.
type: explanation
related:
  - testing/index
  - getting-started/how-it-works
prerequisites:
  - getting-started/how-it-works
---

Start with the decision you want to check. Use an HTTP request to find out which orders a staff member sees. Use a Laravel Rust fake to check what shipping an order dispatches. Open a browser to check where focus lands after the shipping dialog closes.

## A first request

Follow the [request](../../getting-started/how-it-works.md#request-lifecycle) through the panel. A read gives you page props to inspect. For a write, check the response and read the saved record.

```mermaid
flowchart LR
    Request[Typed test request] --> Policy[Authorization]
    Policy --> Page[Page props]
    Policy --> Validation[Write validation]
    Validation --> Write[Transaction]
    Page --> Response[Response assertions]
    Write --> Response
```

Shop's **Pending** tab should exclude shipped orders even when their numbers match the search. Import both testing preludes and use `create!` to give two orders the same number prefix. The factory supplies the pending status for the first order.

::include[../../../rust/examples/shop/docs/testing/tests/samples/index.rs#testing/index/2]{meta='title="tests/orders.rs"'}

`acting_as` sends the request as a staff member. The test checks the number column on `OrderResource`, then counts the rows and checks both route keys. A count of one alone would pass if the tab returned the shipped order instead.

## Why it works this way

Filament's component tests let you exercise a resource from the server. Halogen exposes the same decisions through HTTP. Your test uses the registered routes, policies and queries. It can inspect the Inertia response without depending on the markup a renderer chooses for a row.

Start with a boot check, a smoke test and a schema snapshot for each role. Add focused tests for the decisions your application makes. Install a fake before the request when you want to inspect dispatched work. Run the real listener when you want to check its effect.

## Guides

- [Set up isolated tests](set-up.md) and [smoke-test each resource](smoke-tests.md).
- Check [resource pages and writes](resources.md), [forms](forms.md), [tables](tables.md) and [actions](actions.md).
- Test [role permissions](authorization.md) and [pages, dashboards and widgets](pages-and-widgets.md).
- Inspect [events and notifications](events-and-notifications.md), [account flows](accounts.md) and [exports and imports](exports-and-imports.md).
- Check [extensions and stores](extensions.md) and [tenant isolation](tenancy.md).
- Exercise the [MCP server](mcp.md), [HTTP API](http-api.md) and [assistant](assistant.md).
- Test keyboard input, focus and rollback [in a browser](browser-tests.md).

## Reference

Look up the request builders, page assertions and fake helpers in the [test kit reference](reference.md).

## See also

- **Explanation** [The life of a write](../../getting-started/how-it-works.md#writes)
- **How-to** [Test frontend contracts and accessibility](../../shared/write-a-renderer.md#frontend-conformance)
- **Reference** [Server events](../../reference/events.md)
