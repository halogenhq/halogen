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

Build an admin panel in Laravel for Rust or Laravel for Go. Start with [one resource](quickstart.md) to see how a form, a table and a policy work together. Follow the [Shop tutorial](../tutorial/index.md) to build a store workflow.

![Shop's orders list with customer names, status tabs and shipping actions.](../../../art/orders-light.webp)

In Shop, staff find orders by number or customer and mark them as shipped. Admins also maintain the catalog. The team works in a panel at `/admin`. Your storefront can use its own routes and pages.

## Choose a starting point

A resource describes how the team works with one kind of record. Here `CustomerResource` names the model, its policy and the column to use for record titles.

::include[../../../rust/examples/shop/src/docs/getting_started/index.rs#getting-started/index/1]{meta='title="src/admin/resources/customers.rs"'}

The form asks for a name, a unique email address and a country. The table shows each email under the customer's name. Users can search by name and sort by name or order count.

Register the resource on a panel to serve its pages. Laravel for Rust runs the policy and validates submissions. The renderer draws a single-page application from the schema and record values the server sends. [Panel concepts](../concepts/index.md) explains how the parts fit together.

## Guides

- [Compare admin frameworks](alternatives.md) and the work involved in extending them.
- [Install Halogen](installation.md) and sign in to your panel.
- [Run the app locally](development.md) and diagnose startup failures.
- [Build a Products resource](quickstart.md) with a smoke test.
- Find the [Laravel for Rust guides](new-to-laravel.md) behind the panel.
- Translate [Filament concepts](coming-from-filament.md) to Rust declarations.
- [Configure coding agents](coding-agents.md) to read the documentation and inspect a panel.
- Run [Shop and The Forge](example-apps.md) to explore finished applications.

## Reference

Check [compatibility](compatibility.md) before choosing a toolchain, database and browser. Once a resource is registered, choose a [test](../testing/index.md) for the decisions each role depends on.

## The editions and shared pages

Choose the Rust edition for typed model columns or the Go edition for field pointers. Each uses its own Shop application. The edition switcher keeps your section and heading where a counterpart exists.

Shared pages cover browser extensions, project policies and the JSON contract both editions use. That contract describes the schema and page props a renderer receives.

## See also

- **Tutorial** [Build the Shop](../tutorial/index.md)
- **How-to** [Define and register a resource](../resources/create-a-resource.md)
- **Explanation** [Policies and record scopes](../concepts/authorization.md)
- **Testing** [Smoke-test resources](../testing/smoke-tests.md)
