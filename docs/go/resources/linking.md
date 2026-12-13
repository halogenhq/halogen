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

Build links from the resource and the action types so panel paths, route keys and modal destinations stay aligned with the declaration.

[Resources](index.md) explains page kinds. The helpers below read a record's route key and encode it as one path segment.

## Link to record pages

Call the resource's URL helper with the request's context and the record:

::include[../../../go/examples/shop/docs/resources/linking/admin/order_notifications.go#resources/linking/1]{meta='title="admin/order_notifications.go"'}

| Method | Destination |
|---|---|
| `IndexURL(ctx)` | List. |
| `CreateURL(ctx, fill...)` | Creation form. |
| `EditURL(ctx, record)` | Edit. |
| `ViewURL(ctx, record)` | Read-only record page. |

Each helper takes the record, a `*M`, and reads its route key itself: a product's URLs name it by its slug, which `RouteKeyName` gives, so no key of the wrong kind reaches the URL. `EditURL` on a resource that `WithoutEditPage` leaves without one returns an error.

Shop's links take `orders`, the value that the panel's `Resources` holds. A resource that a function builds afresh gives the same URLs: each helper boots it as the panel does, so its cluster, its parent and its form's fields are the registered resource's. A URL built outside a panel's request returns an error, since the request's context names the panel. A valid URL still needs policy and scope checks when visited.

## Retain panel and tenant context

The helpers target the panel of the request on `ctx`, under its tenant. Each has an `In` form that takes another panel, `IndexURLIn`, `CreateURLIn`, `EditURLIn` and `ViewURLIn`:

::include[../../../go/examples/shop/docs/resources/linking/admin/links.go#resources/linking/3]{meta='title="admin/links.go"'}

Tenant-aware URLs use that panel's tenant context, including domains. A panel with tenants answers its pages under a tenant alone, so a link to it from another panel's request returns an error; build it from a request of that panel, or enter a tenant with the panel's `InTenant` in a command or a job.

Clusters add their prefix. Simple resources turn Create and Edit destinations into modal query URLs, `?create=1` and `?edit={key}`. A nested resource's helpers route through its parent record. Prefer those helpers over string concatenation.

## Open an action modal

Build the action's destination with its type, as `ActionURL[A]` names it:

::include[../../../go/examples/shop/docs/resources/linking/mail/to_ship.go#resources/linking/4]{meta='title="mail/to_ship.go"'}

The link opens the list with the action's modal on the record; it doesn't itself run a server write. The list checks the action's authorization and the resource's scope as the modal opens. `A` is one of the resource's record actions, in its rows or a record page's header, and an action it doesn't list returns an error. `RunURL[A]` gives the endpoint that runs the action on the record without a modal, which a notification action's `RunURL` posts to, and returns an error for an action that collects input; use it when running the action at once is intended.

## Prefill creation

Supply initial form values through `CreateURL`'s functions, which set fields of the record with `FormData.Set`:

::include[../../../go/examples/shop/docs/resources/linking/admin/links.go#resources/linking/5]{meta='title="admin/links.go"'}

The URL carries them as `fill[customer_id]`. A value of a field that a create doesn't write from the request, or that the user may not change, is left out. Prefilled values remain input subject to form validation and server ownership rules. They don't grant access or replace trusted server defaults. Share only values appropriate for URL visibility.

Test links against the configured panel and tenant, including simple-resource modal destinations. `ActionURL` and `RunURL` name the action as its modal and its endpoint do: the definition's `Name`, or else its type's name in kebab case. Renaming the type changes a derived name, so give an action whose links are bookmarked a `Name` of its own.

## See also

- Reference: [Notification options](../notifications/reference.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
