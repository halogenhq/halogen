---
title: "Run several panels"
description: Register separate panels, reuse resources and build URLs to the intended panel.
type: how-to
related:
  - users-and-access/tenancy
  - actions/placing-actions
  - pages/custom-pages
  - testing/pages-and-widgets
  - users-and-access
prerequisites:
  - panels
filament: Panel
---

Open Orders directly at `/warehouse` for packers and keep the dashboard at `/admin` for the office. The two [panels](index.md) can share resource declarations while choosing their own home pages, navigation and entry rules.

## Declare the second panel

Give the panel an ID of its own as `halogen.NewPanel`'s first argument. The ID names its path, `/warehouse`, its routes, `halogen.warehouse.*`, and its root view. The warehouse uses top navigation and opens on the order list.

::include[../../../go/examples/shop/docs/panels/multiple-panels/warehouse/panel.go#panels/multiple-panels/1]{meta='title="warehouse/panel.go"'}

List both panels in `Packages` in `bootstrap/app.go`, as `[]laravel.Package{console.New[models.User](), admin.Panel(), warehouse.Panel()}`. Each panel needs its own [related resources](../reference/boot-resources.md#relationships): the warehouse registers Customers, since the order form selects a customer. The application fails to start when two panels share a path and a domain.

Each call of `admin.Orders()` returns a resource value of its own, so the warehouse's orders take their own setters without changing the admin panel's. Reusing Orders keeps its query. To show only orders awaiting packing, put that restriction in the resource's `QueryFunc`.

What the panels share registers once, such as the renderer. Panels that show the bell take the same `databasenotifications` store, and panels with discussions the same `discussions` store. The application keeps one store of each, so it refuses to start when two panels bring different ones:

```text
halogen: the admin panel and the warehouse panel have different databasenotifications.Notifications stores, and an application has one: give both the same
```

## Generate its module

```shell
laravel make:halogen-panel Warehouse --renderer halogenhq.dev/halogen/react
```

The generator writes `warehouse/panel.go` with an access rule that admits nobody outside local development and tests, and `warehouse/panel_test.go`, whose test fails on what would stop the panel from booting. It prints the line that lists the panel in `bootstrap/app.go`. Choose the access rule and add the resources. Pass `--dir warehouse` when you generate its pages and components.

## Build links to the destination panel

Build the URL from the resource and the destination panel, in place of joining path strings.

::include[../../../go/examples/shop/docs/panels/multiple-panels/admin/panel.go#panels/multiple-panels/4]{meta='title="admin/panel.go"'}

`IndexURLIn`, `CreateURLIn`, `EditURLIn` and `ViewURLIn` build the URL of a resource's page in another panel, on that panel's domain when it has one. The call checks the destination when it runs: it fails when the application doesn't register that panel, and when the destination has tenants, since a request of another panel names none of them. A resource's `IndexURL` and the other helpers without `In` target the panel that serves the request.

## Mount a panel on a domain

A panel may also select a host:

::include[../../../go/examples/shop/docs/panels/multiple-panels/domain/panel.go#panels/multiple-panels/5]{meta='title="warehouse/panel.go"'}

Pass a host to `Domain`, without a scheme or path. Another value fails the boot:

```text
halogen: the warehouse panel: its domain "https://warehouse.example.com" isn't a host, such as write.example.com
```

In production, Laravel Go answers only `APP_URL`'s host and its subdomains, so list a domain outside them in the application's trusted hosts. Cross-origin links load a full document. Configure the session cookie's domain when the same login needs to reach both hosts.

## Configure a shared page per panel

A page is a value, so each panel configures its own with the page's setters, without another page type.

::include[../../../go/examples/shop/docs/panels/multiple-panels/rates/panel.go#panels/multiple-panels/7]{meta='title="warehouse/panel.go"'}

The warehouse serves the store's settings at `/warehouse/rates` under the label **Rates**, while the admin panel keeps them in its Store cluster. The page keeps its policy in both panels. A [custom page's](../pages/custom-pages.md) registration takes its options the same way, as `halogen.NewCustomPage(StockCount{}).NavigationGroup("Warehouse")` in one panel.

A home dashboard can't share the panel root with `HomeURL` or `HomeURLFunc`. `HomeURLFunc` selects a destination for each user and follows the request's tenant.

## Use the active panel in application code

Shared code can branch on the panel that serves the request or dispatched the job, which `panels.CurrentPanel(ctx)` returns. The `shippedMessage` helper adds the shipping country in its warehouse branch.

::include[../../../go/examples/shop/docs/panels/multiple-panels/actions/shipped.go#panels/multiple-panels/8]{meta='title="admin/mark_as_shipped.go"'}

A queued job carries the ID of the panel whose request dispatched it, so `CurrentPanel` returns that panel in the job too. It returns nil elsewhere, such as in a command or a scheduled task. Prefer a shared policy for shared access rules. Presentation that depends on the panel doesn't replace authorization.

Use [action placement](../actions/placing-actions.md) to offer an action in one panel. Its policy still decides who can run it.

## See also

- How-to: [Set up a tenant-aware panel](../../users-and-access/tenancy.md#set-up)
- Reference: [Panel configuration](configuration.md)
- How-to: [Serve tenants on their own domains](../../users-and-access/tenant-pages.md#domains)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
