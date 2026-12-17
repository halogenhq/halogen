---
title: Link to pages and actions
description: Build typed resource URLs across panels, open action modals, and prefill create forms.
type: how-to
related:
  - resources/labels-and-urls
  - notifications/reference
  - panels/multiple-panels
  - resources/record-pages
prerequisites:
  - resources
---

Use a resource's URL helpers to link to [pages](index.md) and actions. Halogen reads the [panel path and slug](labels-and-urls.md) and encodes each record key as a path segment.

## Link to record pages

In `about_order`, pass the order number to `ResourcePage::Edit`. The function adds the resulting link to a notification and marks it read when the user follows **Open the order**.

::include[../../../rust/examples/shop/docs/resources-structure/src/linking.rs#resources/linking/1]{meta='title="src/notifications.rs"'}

| Variant | Opens |
|---|---|
| `Index` | Resource list |
| `Create` | Empty creation form |
| `Edit(&key)` | Editable record |
| `View(&key)` | Read-only record |

The key must match the model's route key. Products use slugs. Passing the integer ID fails compilation.

::include[../../../rust/examples/shop/tests/compile_fail/resources/linking/link_record_pages_2.rs#resources/linking/2]{lang="rust,compile_fail"}

Use `&product.slug` instead. URL construction returns an error if the panel lacks the registration. Visiting the link still checks scope and policy.

## Retain panel and tenant context

`url` targets `Admin`. With your `Warehouse` panel ID type in scope, choose that panel with `url_in::<Warehouse>`.

::include[../../../rust/examples/shop/docs/resources-structure/src/linking.rs#resources/linking/3]{meta='title="src/admin/links.rs"'}

The target panel supplies the tenant path or domain. Jobs dispatched during a tenant request retain its context. Without a tenant, the panel path starts default-tenant resolution.

Clusters contribute their prefix. [Simple resources](simple-resources.md) use query parameters for Create and Edit. [Nested links](nested-resources.md) take the parent key first. [Record pages](record-pages.md) use the record they belong to.

## Open an action modal

For an email about an order awaiting shipment, import `MarkAsShipped` and pass its type to `OrderResource::action_url`.

::include[../../../rust/examples/shop/docs/resources-structure/src/linking.rs#resources/linking/4]{meta='title="src/mail/to_ship.rs"'}

Following the link opens the action's modal on the record, or a confirmation for an action that has none. Shipping still requires submission and authorization. Use a notification's `run` only for immediate actions that take no input.

## Prefill creation

Start an order from a customer with `create_url_with`. The closure sets `Order::customer_id` to the customer's ID.

::include[../../../rust/examples/shop/docs/resources-structure/src/linking.rs#resources/linking/5]{meta='title="src/admin/links.rs"'}

Only prefill values you can expose in a URL. The server still validates input and supplies ownership. Test the generated links in the intended panel and tenant. Give bookmarked actions stable IDs if you rename their types.

## See also

- Reference: [Notification options](../notifications/reference.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
