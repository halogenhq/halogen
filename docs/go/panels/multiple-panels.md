---
title: "Run several panels"
description: Register separate panels, reuse resources and build URLs to the intended panel.
type: how-to
related:
  - tenancy
  - actions/placing-actions
  - pages/custom-pages
  - testing/pages-and-widgets
  - users-and-access/panel-access
prerequisites:
  - panels
filament: Panel
---

Give catalog staff and packers separate entry points while sharing the store's resource declarations. Configure the [first panel](index.md) before adding another.

## Declare the second panel

Give the panel an ID of its own as `halogen.NewPanel`'s first argument, which names its path, `/warehouse`, its routes, `halogen.warehouse.*`, and its root view:

::include[../../../go/examples/shop/docs/panels/multiple-panels/warehouse/panel.go#panels/multiple-panels/1]{meta='title="warehouse/panel.go"'}

List both panels in `Packages` in `bootstrap/app.go`, as `[]laravel.Package{console.New[models.User](), admin.Panel(), warehouse.Panel()}`. What they share, such as the renderer, registers once. Each `*halogen.Panel[models.User]` has its own path, access rule, middleware and routes. Reusing Orders doesn't narrow its query to the orders awaiting packing; put that restriction in the resource's `QueryFunc`.

Each call of `admin.Orders()` returns a resource value of its own, so the warehouse's orders take their own setters without changing the admin panel's. The application fails to start when two panels share a path and a domain.

Panels that show the bell take the same `databasenotifications` value, and panels with discussions the same `discussions` value. The application keeps one store of each, so it refuses to start when two panels bring different ones:

```text
halogen: the admin panel and the warehouse panel have different databasenotifications.Notifications stores, and an application has one: give both the same
```

## Generate its module

```shell
laravel make:halogen-panel Warehouse --renderer halogenhq.dev/halogen/react
```

The generator writes `warehouse/panel.go` with an access rule that admits nobody outside local development and tests, and `warehouse/panel_test.go`, which boots it, then prints the lines that list it in `bootstrap/app.go`. Add resources explicitly, and pass `--dir warehouse` when generating its pages and components.

## Build links to the destination panel

Build the URL from the resource and the destination panel rather than joining path strings:

::include[../../../go/examples/shop/docs/panels/multiple-panels/admin/panel.go#panels/multiple-panels/4]{meta='title="admin/panel.go"'}

`IndexURLIn`, `CreateURLIn`, `EditURLIn` and `ViewURLIn` build the URL of a resource's page in another panel from its route, on that panel's domain when it has one. The URL is checked when it's built, not at compilation: it fails when the application doesn't register the destination panel, and when the destination has tenants, whose pages a request of another panel names no tenant of. A resource's `IndexURL` and the other URL helpers without `In` target the panel serving the request.

## Mount a panel on a domain

A panel may also select a host:

::include[../../../go/examples/shop/docs/panels/multiple-panels/domain/panel.go#panels/multiple-panels/5]{meta='title="warehouse/panel.go"'}

Pass a host, without a scheme or path. An invalid value fails boot:

```text
halogen: the warehouse panel: its domain "https://warehouse.example.com" isn't a host, such as write.example.com
```

In production Laravel for Go answers only `APP_URL`'s host and its subdomains, so list a domain outside them in the application's trusted hosts. Cross-origin links perform a full document visit. Configure the session cookie's domain when the same login must reach both hosts.

## Configure a shared page per panel

A page is a value, so each panel configures its own with the page's setters, without another page type:

::include[../../../go/examples/shop/docs/panels/multiple-panels/rates/panel.go#panels/multiple-panels/7]{meta='title="warehouse/panel.go"'}

The warehouse serves the store's settings at `/warehouse/rates` under the label **Rates**, while the admin panel keeps them in its Store cluster. A custom page's registration takes its options the same way, as `halogen.NewCustomPage(StockCount{}).NavigationGroup("Warehouse")` in one panel.

A panel cannot combine a home dashboard with `HomeURL` or `HomeURLFunc`. The latter selects a destination for each user and follows the request's tenant.

## Use the active panel in application code

Shared code can branch on the panel that serves the request, or that dispatched the job, which `panels.CurrentPanel` returns:

::include[../../../go/examples/shop/docs/panels/multiple-panels/actions/shipped.go#panels/multiple-panels/8]{meta='title="admin/mark_as_shipped.go"'}

A job carries the ID of the panel whose request dispatched it, so `CurrentPanel` finds that panel in the job. It returns nil elsewhere, such as in a command. Prefer a shared policy for shared access rules. Panel-dependent presentation doesn't replace authorization.

## See also

- How-to: [Set up a tenant-aware panel](../tenancy/set-up.md)
- Reference: [Panel configuration](configuration.md)
- How-to: [Serve tenants on their own domains](../tenancy/domains.md)
- Explanation: [Testing a panel](../testing/index.md)
