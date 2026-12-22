---
title: Panels
description: Register a panel, choose who can enter it and give each team its own routes and pages.
type: explanation
related:
  - panels/configuration
  - panels/navigation
  - panels/pages
  - users-and-access
  - test-and-deploy/set-up-tests
filament: Panel
api:
  rust: halogen::Panel
  go: halogenhq.dev/halogen.Panel
---

A panel brings the pages for one group of users together under a common URL and admission policy.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#panels/index/1]{meta='title="admin/panel.go"'}

:::rust
Register `providers.add(admin::panel())` in `src/app.rs`. A `Panel<User>` has the identity `Admin` and serves `/admin` by default.
:::

:::go
Add `admin.Panel()` to `laravel.Options.Packages` in `bootstrap/app.go`. A panel's default path is its ID prefixed with `/`, so Shop opens at `/admin`.
:::

## Choosing a panel boundary

Like Filament, Halogen groups page registrations, navigation and appearance by panel. Use one panel when the team shares a workspace. A resource policy can let staff read products while only admins can edit them. Use a second panel when the warehouse needs its own entry point, home page or admission rule.

If each store needs the same pages with separate records, use [tenancy](../users-and-access/tenancy.md).

Each panel runs as an Inertia application. Its renderer supplies the browser bundle. Halogen checks the registrations together at boot, so it can catch a link to a missing resource before anyone follows it.

## Middleware

Leave the panel on its own stack, mounted through :rust[`routing().routes()`]:go[`app.Bare`]. Adding the application's web group runs Inertia twice and can cause repeated `409` responses.

Shop measures how long it takes to serve a request, including a visit to the login form.

::include[../../rust/examples/shop/src/http/middleware/server_timing.rs#panels/index/middleware-1]{meta='title="src/http/middleware/server_timing.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/metrics/timing.go#panels/index/middleware-1]{meta='title="metrics/timing.go"'}

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/middleware-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/admin/panel.go#panels/index/middleware-2]{meta='title="admin/panel.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Browser requests | `middleware` | `Middleware` | Runs inside the session and locale middleware. |
| Admitted requests | `auth_middleware` | `AuthMiddleware` | Runs before verification and second-factor checks. |
| Tenant requests | `tenant_middleware` | `TenantMiddleware` | Runs after membership checks. |
| Public routes | `routes` | `Routes` | Adds endpoints under the panel path. |
| Protected routes | `authenticated_routes` | `AuthenticatedRoutes` | Requires panel admission. |

Before writing session data, check :rust[`halogen::is_session_read_only(request)`]:go[`halogen.IsSessionReadOnly(ctx)`]. Allow for a missing user on reads opened by [guest access](../users-and-access/authorization.md). Here the stricter cache rule applies inside the second layer.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/middleware-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/cache/panel.go#panels/index/middleware-3]{meta='title="admin/panel.go"'}

The HTTP API and the MCP server run none of these middlewares. Put a rule that they share in a policy.

Both route groups stay at the panel root even when a tenant has a path prefix. Check record access in the handler. For live validation, mark the route :rust[`.precognitive()`]:go[`.Precognitive()`].

## Multiple panels

Generate a starting point with :rust[`laravel make:halogen-panel Warehouse`]:go[`laravel make:halogen-panel Warehouse --renderer halogenhq.dev/halogen/react`]. Give the warehouse its own ID and register it beside the admin panel.

::include[../../rust/examples/shop/src/warehouse/mod.rs#panels/index/multiple-panels-1]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/warehouse/panel.go#panels/index/multiple-panels-1]{meta='title="warehouse/panel.go"'}

:::rust
Call `id::<Warehouse>()` immediately after `Panel::new`. Pages, plugins and boot callbacks bind to the ID in use when you add them. Set `path` separately.
:::

:::go
Pass the ID to `halogen.NewPanel`. Use `Path` to override the path it supplies.
:::

Use :rust[`url_in`]:go[`IndexURLIn`] to build an order list link against the destination panel so the link follows a change of host.

:::go
For other destinations use `CreateURLIn`, `EditURLIn` or `ViewURLIn`.
:::

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/admin/panel.go#panels/index/multiple-panels-4]{meta='title="admin/panel.go"'}

Set :rust[`domain`]:go[`Domain`] to restrict the host. Two panels can't share both host and path.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-5]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/domain/panel.go#panels/index/multiple-panels-5]{meta='title="warehouse/panel.go"'}

Configure a shared page at registration to give it a different slug and menu label in each panel. The page keeps its policy.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-7]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/rates/panel.go#panels/index/multiple-panels-7]{meta='title="warehouse/panel.go"'}

Use :rust[`is_panel`]:go[`CurrentPanel`] for wording that depends on the active panel. A queued job carries the dispatching panel's ID.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-8]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/actions/shipped.go#panels/index/multiple-panels-8]{meta='title="admin/mark_as_shipped.go"'}

## Failed requests [#errors]

A failed visit takes the user to an error page. A rejected save can explain the problem on the form. Use :rust[`error_notification`]:go[`ErrorNotification`] to set a title and body by HTTP status. Validation marks the fields that need attention. For other errors, match the toast to the status and the limits your server enforces.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/errors-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/errors/admin/panel.go#panels/index/errors-1]{meta='title="admin/panel.go"'}

Boot rejects a non-error status or `422`, which belongs to field errors. Use :rust[`without_error_notifications`]:go[`WithoutErrorNotifications`] to show an error page for a failed write. A denial with a public message keeps that message. If a session expires during a save, use **Log in** in the toast and retry after signing in.

For a denied visit, give the user a way to request access. Translate the fallback description for `403` responses that carry no public message.

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/errors-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/errors/catalog/panel.go#panels/index/errors-3]{meta='title="admin/panel.go"'}

## Guides

- Organize [navigation](navigation.md) and [keyboard shortcuts](command-palette.md).
- Set [branding and layout](branding.md) and [languages and time zones](languages.md).
- Build [settings and custom pages](pages.md).
- Send [notifications](notifications.md), [refresh open pages](realtime.md) and [edit together](collaboration.md).

## Reference

[Panel configuration](configuration.md) lists registration, request and storage options.
