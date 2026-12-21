---
title: Introduction
description: Build an admin panel with typed declarations, server policies and a renderer that ships with your application.
type: explanation
related:
  - getting-started/installation
  - getting-started/quickstart
  - tutorial
  - concepts
---

Halogen builds admin panels for Laravel. It runs on Laravel Rust and Laravel Go, and Laravel PHP is next on the [roadmap](https://github.com/halogenhq/halogen/blob/main/roadmap/README.md). These pages cover Halogen for Laravel Go. Start with [one resource](quickstart.md) to see how a form, a table and a policy work together. Follow the [Shop tutorial](../tutorial/index.md) to build a store's workflow.

![Shop's orders list with customer names, status tabs and shipping actions.](../../../art/orders-light.webp)

In Shop, staff find orders by number or customer and mark them as shipped. Admins also maintain the catalog. The team works in a panel at `/admin`, and your storefront keeps its own routes and pages.

## Choose a starting point

A resource describes how the team works with one kind of record. `Customers` binds the form's and the table's controls to the fields of the customer model, names its policy and titles each record by its name:

::include[../../../go/examples/shop/docs/getting-started/index/admin/customers.go#getting-started/index/1]{meta='title="admin/customers.go"'}

The form asks for a name, a unique email address and a country. The table shows each email under the customer's name. Users search by name and sort by name or order count.

[Register the resource](../../resources/index.md) on a panel to serve its pages. The panel runs the policy and validates each submission on the server. The renderer draws a single-page application from the schema and the record values that the server sends. [Panel concepts](../concepts/index.md) explains how the parts fit together.

## Guides

- [Compare admin frameworks](alternatives.md) and the work involved in extending them.
- [Install Halogen](installation.md) and sign in to your panel.
- [Run the app locally](development.md) and diagnose startup failures.
- [Build a Products resource](quickstart.md) with a smoke test.
- Find the [Laravel Go guides](new-to-laravel.md) behind the panel.
- Translate [Filament concepts](coming-from-filament.md) to Go declarations.
- [Configure coding agents](coding-agents.md) to read the documentation and inspect a panel.
- Run [Shop and The Forge](example-apps.md) to explore finished applications.

## Reference

Check [compatibility](compatibility.md) before you choose a Go version, a database and a browser. Once a resource is registered, choose a [test](../../test-and-deploy/index.md) for the decisions each role depends on.

## Languages and shared pages

In Go, a resource binds its controls to field pointers. In Rust, it binds them to typed model columns. Each language has its own Shop application, whose build and tests check every sample, and the language switch keeps your section and heading where the other language has a counterpart.

Shared pages cover browser extensions, project policies and the JSON contract that every language uses. That contract describes the schema and the page props that a renderer receives.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- How-to: [Define and register a resource](../../resources/index.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Smoke-test every resource](../../test-and-deploy/set-up-tests.md#smoke-tests)
