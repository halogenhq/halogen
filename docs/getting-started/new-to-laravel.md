---
title: Halogen for Rust developers
description: What an admin panel is, what Laravel for Rust gives Halogen, the Rust you'll meet in its API, and which framework guides to read first.
type: concept
related:
  - core-concepts/index
  - tutorial/index
  - getting-started/installation
  - core-concepts/request-lifecycle
---

You know Rust, and you need a back office for an app. This page covers the two things these docs assume from there: what an admin panel is, and what Laravel for Rust, the framework Halogen builds on, gives a panel. It ends with the framework guides worth reading before the [tutorial](../tutorial/index.md), and why Halogen leans on the framework rather than on its own machinery.

## What an admin panel is

Most apps have two audiences. Customers use the product; the team behind it runs it. The team needs to find a customer, fix an order, publish a product, refund a payment and see how the week went. An admin panel is the app they do it in: lists of records they search, sort and filter, forms that create and edit them, actions such as **Mark as shipped**, and dashboards of figures and charts, each limited to what the user's role allows.

Those pages repeat across every model, so a panel framework builds them from declarations. With Halogen you declare a resource for a model, its form and its table, its actions and its policy, and Halogen serves the pages, validates the input, writes the records, and checks the policy on every request. Shop's products resource is 111 lines of Rust and holds no HTML, SQL or JavaScript.

A panel is usually not the public site. Shop's customers never see `/admin`; its team logs in there.

## What Laravel for Rust gives a panel

[Laravel for Rust](https://laravel.com/rust) is a full-stack web framework built on Axum and Tokio, with the structure and the names of Laravel, PHP's framework: routing, middleware, sessions, a database layer, queues, mail and testing. Halogen is a package of it, as Filament is of Laravel. Each part a panel uses comes from the framework:

| The framework's part | What the panel does with it |
|---|---|
| [Models](https://laravel.com/rust/docs/0.x/models.md) | A `#[model]` struct reads and writes a table, with typed columns such as `Product::name` and relations such as `Product::category`. Halogen's builders take those columns, and its writes go through the model's setters, so the model's events run. |
| [Migrations](https://laravel.com/rust/docs/0.x/migrations.md) | Rust files that create and change the tables, compiled into your binary. `halogen:doctor` compares them with what the panel does. |
| [Authorization](https://laravel.com/rust/docs/0.x/authorization.md) | A policy is a struct whose `#[policy]` methods answer `bool` or `Access`, an allow or a denial with a reason. A resource names its policy and calls it on every read and write. |
| [Service providers](https://laravel.com/rust/docs/0.x/packages.md) | A panel is a service provider: `providers.add(admin::panel())` in `src/app.rs` mounts its routes, its middleware and its renderer's assets. |
| [Inertia](https://laravel.com/rust/docs/0.x/inertia.md) | Each panel page is an Inertia response whose props carry the schema that the renderer draws, so the panel is a single-page app with no API of its own to write. |
| [Queues](https://laravel.com/rust/docs/0.x/queues.md) and [workflows](https://laravel.com/rust/docs/0.x/workflows.md) | Exports, imports, queued actions and emails run as jobs, and imports as durable workflows. |
| [Factories](https://laravel.com/rust/docs/0.x/factories.md) and [testing](https://laravel.com/rust/docs/0.x/testing.md) | `#[laravel::test]` gives each test a fresh app and database, and factories make its records. Halogen's test helpers send the panel's requests through it. |

Halogen itself names no database driver. Its macros generate the database code inside your crate, where your app's driver feature, `database-postgres`, `database-mysql` or `database-sqlite`, completes it. The same panel runs on PostgreSQL, MySQL, MariaDB and SQLite.

## The Rust you'll meet in Halogen's API

Halogen's API is builders over typed values, and a few patterns recur on every page:

- **Builder chains.** `TextInput::new(Product::sku).required().max_length(32)`: each option takes `self` and returns it, so a field is one expression.
- **Tuples of components.** `form.components((TextInput::new(..), Toggle::new(..)))` takes a tuple, so each component keeps its own type. A single component still sits in a tuple, with its trailing comma: `(Toggle::new(Product::featured),)`.
- **Typed columns.** `Product::name` is a value whose type knows its model and its Rust type. The column's type decides which builders and options accept it, and a mismatch is a compile error.
- **Traits for kinds of things.** An action implements `Action<OrderResource>`, a widget implements `Widget`, an enum derives `halogen::HasLabel`. The type parameter ties each to what it serves, so `MarkAsShipped` compiles on the orders' resource alone.
- **Closures with typed arguments.** `icon_using(|order: &Order| Some(order.status.icon()))` computes a value per record. The closure's argument is the record.
- **`async` where the work is.** An action's `handle`, a widget's `content` and the policy methods that read the database are `async`; the builders are not.
- **Attribute macros.** `#[halogen::resource]` turns an `impl` block into a resource, and reads its functions by name, such as `form`, `table` and `record_actions`. A misspelled one is a compile error that names the one it means.

## What to read first

The framework's docs live at [laravel.com/rust](https://laravel.com/rust). Before the tutorial, these are worth an hour:

1. [Installation](https://laravel.com/rust/docs/0.x/installation.md), to create an app and run it.
2. [Directory structure](https://laravel.com/rust/docs/0.x/structure.md), for where models, policies and tests live.
3. [Models](https://laravel.com/rust/docs/0.x/models.md) and [Migrations](https://laravel.com/rust/docs/0.x/migrations.md), since every resource stands on a model.
4. [Authorization](https://laravel.com/rust/docs/0.x/authorization.md), for policies and `Access`.
5. [Testing](https://laravel.com/rust/docs/0.x/testing.md), for `#[laravel::test]` and factories.

Read [Queues](https://laravel.com/rust/docs/0.x/queues.md) and [Inertia](https://laravel.com/rust/docs/0.x/inertia.md) when a feature needs them. The [tutorial](../tutorial/index.md) links each framework guide at the step that uses it.

## Why it works this way

Halogen could have brought its own ORM, auth and job runner. It doesn't, because the framework already has them, and a panel built on the app's own models, policies and queues can't drift from the app: the rule that decides who edits a product is the same `ProductPolicy` the rest of your code calls. When a panel needs something the framework lacks, Halogen asks for it upstream before building its own. The cost is that you learn a framework along with the panel; the docs keep that small by linking the framework's guides rather than retelling them.

## See also

- Tutorial: [Introduction](../tutorial/index.md), which builds Shop
- How-to: [Installation](installation.md)
- Concept: [Core concepts](../core-concepts/index.md)
- Concept: [How a panel handles a request](../core-concepts/request-lifecycle.md)
