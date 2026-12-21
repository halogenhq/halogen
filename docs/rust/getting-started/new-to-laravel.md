---
title: Laravel foundations
description: Understand the application services beneath a panel and the framework pages to read before defining resources.
type: explanation
related:
  - tutorial
  - concepts
  - getting-started/installation
  - concepts/request-lifecycle
---

An admin panel gives your team a place to manage application records. Laravel Rust supplies the application services beneath those pages: database models, authentication, policies, routing and background work. Halogen connects those services to forms, lists and operations.

## The application and its panel

Shop's public customers buy products; its team maintains the catalog and ships orders at `/admin`. The panel serves the second audience. A resource brings repeated record tasks together without becoming the model itself.

The model owns stored values and relationships. Its factory supplies test records. A policy expresses which users may read or change those records. A panel registers the resource and supplies navigation, login and shared settings.

You can keep other application routes beside the panel. Those routes use their own handlers and access checks. Registering a panel doesn't automatically secure arbitrary model queries elsewhere in the application.

## Framework services the panel uses

| Service | Responsibility in Shop |
|---|---|
| Models | Product columns, order relations and writes through model setters |
| Migrations | Tables, constraints and indexes |
| Authentication | The user who signed in and their session |
| Policies | Whether that user may maintain the catalog or ship an order |
| Providers | Registration of the panel's services and routes |
| Inertia | Page names, props, redirects and SPA visits |
| Queues | Work that runs outside the initiating request |
| Factories and tests | Isolated records and HTTP assertions |

Read the framework's [models](https://laravel.com/rust/docs/0.x/models), [migrations](https://laravel.com/rust/docs/0.x/migrations) and [authorization](https://laravel.com/rust/docs/0.x/authorization) guides before designing a record workflow. Use its [packages guide](https://laravel.com/rust/docs/0.x/packages) for service-provider registration.

Your application chooses the database driver. Halogen enables the driver's common capability and generates model operations in your application crate. A connection URL and a compiled driver feature must agree.

## Declarations and asynchronous work

Builders consume and return their value, so a field can be one expression: `TextInput::new(Product::sku).required().max_length(32)`. The column's type limits the controls and options it accepts.

Components use tuples to retain their types. A single-field tuple still needs its trailing comma. The `#[halogen::resource]` macro reads named functions such as `form` and `table` and generates the resource capabilities and request handling.

Builder declarations are synchronous. Database work in action handlers and widgets is asynchronous and returns application errors. A builder chain isn't a request and shouldn't be awaited.

## A reading path through the framework

Start with [installation](https://laravel.com/rust/docs/0.x/installation) to create and run the application. Read models and migrations for the database, then policies for access. The [testing guide](https://laravel.com/rust/docs/0.x/testing) explains application setup and database isolation.

Read queues when the workflow needs background work. Read Inertia when you need custom page responses or loading behaviour. The panel's [request lifecycle](../concepts/request-lifecycle.md) explains which framework services run for its pages.

The tutorial introduces these pieces while building Shop. It doesn't assume PHP Laravel or Filament experience. Follow it in order so each model, relation and policy has a defined place in the store workflow.

## Why it works this way

A panel using the application's services can share its writes, events and jobs. A second ORM or permissions system would require maintaining the same business rules in several places.

Filament also builds on its Laravel application's services. Halogen follows that relationship for Laravel Rust, while using typed columns and a serialized schema for the browser boundary.

The trade-off is learning framework conventions alongside panel declarations. Keep framework questions in the framework documentation and panel behaviour in Halogen's guides; their responsibilities meet at models, policies and request handling.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- Explanation: [How Halogen fits together](../concepts/index.md)
- How-to: [Define and register a resource](../../resources/index.md#create-a-resource)
- Testing: [Test resources](../../test-and-deploy/test-resources.md)
