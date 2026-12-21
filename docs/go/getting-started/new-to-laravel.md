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

An admin panel gives your team a place to manage application records. Laravel Go supplies the application services beneath those pages: database models, authentication, policies, validation and routing. Halogen connects those services to forms, lists and operations.

## The application and its panel

Shop's public customers buy products, and its team maintains the catalog and ships orders at `/admin`. The panel serves the second audience. A resource brings repeated record tasks together without becoming the model itself.

The model owns stored values and relationships, and its factory supplies test records. A policy says which users may read or change those records. A panel registers the resource and supplies navigation, login and shared settings.

You can keep other application routes beside the panel, with their own handlers and access checks. Registering a panel doesn't secure model queries elsewhere in the application.

## Framework services the panel uses

| Service | Responsibility in Shop |
|---|---|
| Models | Product columns, the product's category, and writes through `model.Create` and `model.Update` |
| Migrations | Tables, constraints and indexes |
| Authentication | The user who signed in and their session |
| Policies | Whether that user may maintain the catalog or ship an order |
| Validation | The form's rules, run over a record of the model |
| Packages | Registration of the panel's routes, views and assets |
| Inertia | Page names, props, redirects and SPA visits |
| Factories and tests | Isolated records and HTTP assertions |

Read the framework's [models](https://laravel.com/go/docs/0.x/models), [migrations](https://laravel.com/go/docs/0.x/migrations) and [authorization](https://laravel.com/go/docs/0.x/authorization) guides before you design a record workflow. A panel is a `laravel.Package`, which the application lists in `laravel.Options.Packages`. The [packages guide](https://laravel.com/go/docs/0.x/packages) explains what a package registers.

Your application chooses the database drivers and lists them in `laravel.Options.Drivers`. Halogen imports no driver, and reads the connection's dialect where engines differ. `DATABASE_URL`'s scheme and a listed driver must agree.

## Declarations and asynchronous work

A builder's setters return the same pointer, so a field can be one expression: `form.NewTextInput(&p.SKU).Required().MaxLength(32)`. `p` is the probe, a zero value of the model that the resource hands its form and table functions. A field names its column by a pointer to the probe's field, so the compiler checks the field, and the panel resolves it to its column when it registers.

A list of components is a constructor's arguments, as in `form.New(fields...)` and `table.New(columns...)`. `panels.NewResource[models.Product]()` names the model, since Go infers type parameters from arguments alone. [`panels`](installation.md#define-panel-entry) holds the type of the panel's users, which the panel's package writes once with `halogen.For[models.User]()`. A field that isn't a column, or two fields on one column, stops the application as it starts, with every problem listed.

Builder declarations run once, when the panel registers, and do no I/O. Code that reads the database or the request, such as a `BeforeCreate` hook, takes the request's `context.Context` first and returns an `error`, which halts the request. Laravel Go serves each request on a goroutine of its own, so a hook's query waits without holding up other requests.

## A reading path through the framework

Start with [installation](https://laravel.com/go/docs/0.x/installation) to create and run the application. Read models and migrations for the database, then authorization for policies. The [testing guide](https://laravel.com/go/docs/0.x/testing) explains the test client and database isolation.

Read [Inertia](https://laravel.com/go/docs/0.x/inertia) when you need custom page responses or loading behavior. The panel's [request lifecycle](../concepts/request-lifecycle.md) explains which framework services run for its pages.

The [tutorial](../tutorial/index.md) introduces these pieces while it builds Shop, and assumes no PHP Laravel or Filament experience. Follow it in order, so each model, relationship and policy has a defined place in the store's workflow.

## Why it works this way

A panel that uses the application's services shares its writes, events and validation. A second ORM or permission system would keep the same business rules in several places.

Filament also builds on its Laravel application's services. Halogen keeps that relationship for Laravel Go, while it names columns through typed field pointers and sends a serialized schema across the browser boundary.

The trade-off is learning the framework's conventions beside the panel's declarations. Keep framework questions in the framework's documentation and panel behavior in Halogen's guides. Their responsibilities meet at models, policies and request handling.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- Explanation: [How Halogen fits together](../concepts/index.md)
- How-to: [Define and register a resource](../../resources/index.md#create-a-resource)
- Testing: [Test resource pages and writes](../../test-and-deploy/test-resources.md)
