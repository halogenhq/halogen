---
title: Halogen for Rust developers
description: Understand admin panels, the Laravel for Rust services Halogen uses, and the Rust patterns in resource declarations.
type: concept
related:
  - core-concepts/index
  - tutorial/index
  - getting-started/installation
  - core-concepts/request-lifecycle
---

An admin panel gives your team pages for managing application records. Halogen builds those pages on Laravel for Rust's models, policies and services. You write Rust declarations for the form, list and operations; the framework supplies the application underneath them.

## The team's application

Shop's customers buy products; its team manages the catalog and ships orders at `/admin`. The panel serves that second audience. Its lists support finding records, its forms create and edit them, and actions such as **Mark as shipped** perform business operations.

A resource connects those repeated pages to a model. Its policy decides what the panel user may do. The dashboard brings figures and charts together without making the team visit each list.

## The framework underneath the panel

[Laravel for Rust](https://laravel.com/rust) is a full-stack framework built on Axum and Tokio. Its application structure includes routing, middleware, sessions, database access and background work. Halogen uses those services:

| Framework part | Role in a panel |
|---|---|
| [Models](https://laravel.com/rust/docs/0.x/models.md) | `#[model]` structs read and write tables and declare typed columns and relationships. Halogen writes through model setters so model events run. |
| [Migrations](https://laravel.com/rust/docs/0.x/migrations.md) | Compiled Rust migrations create the tables and indexes. `halogen:doctor` checks the database against panel declarations. |
| [Authorization](https://laravel.com/rust/docs/0.x/authorization.md) | Policies answer whether a user may perform an operation, using `bool` or `Access` with a denial reason. |
| [Service providers](https://laravel.com/rust/docs/0.x/packages.md) | `providers.add(admin::panel())` registers the panel's routes, middleware and assets. |
| [Inertia](https://laravel.com/rust/docs/0.x/inertia.md) | Page responses carry schema and record props for the renderer's single-page application. |
| [Queues](https://laravel.com/rust/docs/0.x/queues.md) and [workflows](https://laravel.com/rust/docs/0.x/workflows.md) | Queued actions, exports and mail run in jobs; imports use durable workflows. |
| [Factories](https://laravel.com/rust/docs/0.x/factories.md) and [testing](https://laravel.com/rust/docs/0.x/testing.md) | Factories create records, and test applications run panel requests with isolated configuration and databases. |

Your application selects its database driver. Halogen enables the framework's driver-neutral database feature; its macros generate model operations in your crate. Applications can use PostgreSQL, MySQL, MariaDB or SQLite.

## Rust patterns in declarations

Builders consume and return `self`, so one field is an expression such as `TextInput::new(Product::sku).required().max_length(32)`. The typed column determines which components and options accept it. A text-length rule on an integer input fails compilation.

Components go in tuples to preserve their individual types. A single field still needs a trailing comma: `form.components((TextInput::new(Product::name),))`.

Traits express the kinds of extensions. `Action<OrderResource>` ties an action to the orders resource; derives such as `halogen::HasLabel` supply enum labels. Closures receive typed arguments when they compute values per record.

Builder calls are synchronous. Database work in an action or widget is asynchronous. The `#[halogen::resource]` macro reads named functions such as `form`, `table` and `record_actions` from an implementation block and generates the resource's request handling.

## Framework reading before your first resource

Read the framework's [Installation](https://laravel.com/rust/docs/0.x/installation.md) and [Directory structure](https://laravel.com/rust/docs/0.x/structure.md) guides to create an app and find its files. Then use the model, migration and authorization guides linked above for the types a resource builds on. The testing guide explains application setup and factories.

You can leave queues and Inertia internals until a task needs them. The [Tutorial](../tutorial/index.md) introduces each framework part while building Shop. It doesn't require experience with PHP Laravel or Filament.

## Why it works this way

Reusing the application's models and services lets the panel participate in its existing writes, events and background work. The panel doesn't need a separate ORM or job runner. Policies are ordinary Laravel for Rust policies that application code can call too.

The trade-off is learning the framework alongside Halogen. These docs focus on panel declarations and link the framework guides for the services beneath them.

## See also

- How-to: [Installation](installation.md)
- Concept: [Core concepts](../core-concepts/index.md)
- Concept: [How a panel handles a request](../core-concepts/request-lifecycle.md)
