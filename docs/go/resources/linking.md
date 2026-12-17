---
title: Link to pages and actions
description: Build resource URLs across panels, open action modals, and prefill create forms.
type: how-to
related:
  - resources/labels-and-urls
  - notifications/reference
  - panels/multiple-panels
  - resources/record-pages
prerequisites:
  - resources
---

Use a resource's URL helpers to link to its [pages](index.md) and actions. Halogen reads the [panel's path and the resource's slug](labels-and-urls.md), and encodes each record's route key as one path segment.

## Link to record pages

`AboutOrder` passes the order to `EditURL` and adds the link to a notification, which marks itself read when the user follows **Open the order**.

::include[../../../go/examples/shop/docs/resources/linking/admin/order_notifications.go#resources/linking/1]{meta='title="admin/order_notifications.go"'}

| Method | Opens |
|---|---|
| `IndexURL(ctx)` | The resource's list |
| `CreateURL(ctx, fill...)` | An empty creation form |
| `EditURL(ctx, record)` | The editable record |
| `ViewURL(ctx, record)` | The read-only record |

Each helper takes the record, a `*M`, and reads its route key itself: a product's URLs name it by its slug, so no key of the wrong kind reaches the URL. `EditURL` on a resource that `WithoutEditPage` leaves without one returns an error.

Shop's links take `orders`, the value that the panel's `Resources` holds. A resource that a function builds afresh gives the same URLs, since each helper boots it as the panel does, with the registered resource's cluster, parent and form fields. A URL built outside a panel's request returns an error, since the request's context names the panel. Visiting the link still checks scope and policy.

## Retain panel and tenant context

The helpers target the panel of the request on `ctx`, under its tenant. Each has an `In` form that takes another panel: `IndexURLIn`, `CreateURLIn`, `EditURLIn` and `ViewURLIn`.

::include[../../../go/examples/shop/docs/resources/linking/admin/links.go#resources/linking/3]{meta='title="admin/links.go"'}

The target panel supplies the tenant's path or domain. A panel with tenants answers its pages under a tenant alone, so a link to it from another panel's request returns an error. Build it from a request of that panel, or enter a tenant with the panel's `InTenant` in a command or a job.

Clusters contribute their prefix. [Simple resources](simple-resources.md) turn Create and Edit into the list's modal URLs, `?create=1` and `?edit={key}`. A [nested resource](nested-resources.md)'s helpers route through its parent record, and a [record page](record-pages.md) uses the record it belongs to. Prefer the helpers to string concatenation.

## Open an action modal

For an email about an order awaiting shipment, pass the `MarkAsShipped` type to `ActionURL`.

::include[../../../go/examples/shop/docs/resources/linking/mail/to_ship.go#resources/linking/4]{meta='title="mail/to_ship.go"'}

Following the link opens the list with the action's modal on the record, or a confirmation for an action that has none, and runs nothing until the user submits it. The list checks the action's authorization and the resource's scope as the modal opens. `A` is one of the resource's record actions, in its rows or a record page's header, and an action that it doesn't list returns an error.

`RunURL[A]` gives the endpoint that runs the action on the record without a modal, which a notification action's `RunURL` posts to. It returns an error for an action that collects input, so keep it for an action that runs at once.

## Prefill creation

Start an order from a customer with `CreateURL`. Its function sets `CustomerID` with `FormData.Set`.

::include[../../../go/examples/shop/docs/resources/linking/admin/links.go#resources/linking/5]{meta='title="admin/links.go"'}

The URL carries the value as `fill[customer_id]`. A value of a field that a create doesn't write from the request, or that the user may not change, is left out. A prefilled value stays input: the server validates it and supplies ownership, and it grants no access. Prefill only values that you can expose in a URL.

Test the links in the intended panel and tenant, including a simple resource's modal URLs. `ActionURL` and `RunURL` name the action as its modal and its endpoint do: the definition's `Name`, or else its type's name in kebab case. Renaming the type changes a derived name, so give an action whose links are bookmarked a `Name` of its own.

## See also

- Reference: [Notification options](../notifications/reference.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
