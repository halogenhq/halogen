---
title: Introduction
description: Build an admin panel with typed declarations, server policies and a renderer that ships with your application.
type: explanation
related:
  - getting-started/installation
  - getting-started/quickstart
  - concepts/request-lifecycle
  - concepts
---

Halogen is an admin panel framework for Laravel for Rust and Laravel for Go. You declare resources, forms, tables and actions on the server. A renderer draws their versioned schema as a single-page application.

![Shop's orders list with customer names, status tabs and shipping actions.](../../../art/orders-light.webp)

The panel is the team's application area: Shop's staff find orders and ship them, while admins maintain its catalog. Your public storefront and other application routes can remain separate.

## Choose a starting point

Use the quickstart for one working resource, or read the Laravel foundations first if the framework is new to you. Check requirements before adding dependencies.

A resource binds controls to the fields of a model and names its policy:

::include[../../../go/examples/shop/docs/getting-started/index/admin/customers.go#getting-started/index/1]{meta='title="admin/customers.go"'}

List that resource on a panel to serve its pages. Its policy governs access, and its form supplies server validation. [How a panel handles a request](../concepts/request-lifecycle.md) explains those boundaries.

## Guides

- [Install Halogen](installation.md) adds the panel, renderer and first login.
- [Run and develop a panel](development.md) covers the local development loop.
- [Build your first resource](quickstart.md) adds Products and a smoke test.
- [Laravel foundations](new-to-laravel.md) introduces the services beneath a panel.
- [Configure coding agents](coding-agents.md) to read the documentation and inspect a panel.

## Reference

[Requirements and compatibility](compatibility.md) lists the language, framework, database and browser requirements. Follow [Test forms](../testing/forms.md) once the first resource is registered.

## The editions and shared pages

Read the Go edition when writing a Laravel for Go application. The Rust edition covers the same subjects with its own declarations. The edition switcher preserves the section and heading where a counterpart exists.

The shared section documents the wire, browser extensions and project policies once for both editions. Go samples are files of Go Shop, which its build and tests check. Wire definitions come from the neutral JSON Schema contract, rather than a backend language's types.

## See also

- Tutorial: [Build your first resource](quickstart.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Testing: [Test forms](../testing/forms.md)
