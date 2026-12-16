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

An admin panel gives your team a place to manage application records. Laravel for Go supplies the application services beneath those pages: database models, authentication, policies, validation and routing. Halogen connects those services to forms, lists and operations.

## The application and its panel

Shop's public customers buy products; its team maintains the catalog at `/admin`. The panel serves the second audience. A resource brings repeated record tasks together without becoming the model itself.

The model owns stored values and relationships. Its factory supplies test records. A policy expresses which users may read or change those records. A panel registers the resource and supplies navigation, login and shared settings.

You can keep other application routes beside the panel. Those routes use their own handlers and access checks. Registering a panel doesn't automatically secure arbitrary model queries elsewhere in the application.

## Framework services the panel uses

| Service | Responsibility in Shop |
|---|---|
| Models | Product columns, the product's category, and writes through `model.Create` and `model.Update` |
| Migrations | Tables, constraints and indexes |
| Authentication | The user who signed in and their session |
| Policies | Whether that user may read the catalog or change it |
| Validation | The form's rules, run over a record of the model |
| Packages | Registration of the panel's routes, views and assets |
| Inertia | Page names, props, redirects and SPA visits |
| Factories and tests | Isolated records and HTTP assertions |

Read the framework's [models](https://laravel.com/go/docs/models), [migrations](https://laravel.com/go/docs/migrations) and [authorization](https://laravel.com/go/docs/authorization) guides before designing a record workflow. A panel is a `laravel.Package`, which the application lists in `laravel.Options.Packages`; the [packages guide](https://laravel.com/go/docs/packages) explains what a package registers.

Your application chooses the database drivers and lists them in `laravel.Options.Drivers`. Halogen imports no driver, and reads the connection's dialect where engines differ. `DATABASE_URL`'s scheme and a listed driver must agree.

## Declarations and asynchronous work

A builder's setters return the same pointer, so a field can be one expression: `form.NewTextInput(&p.SKU).Required().MaxLength(32)`. `p` is the probe, a zero value of the model that the resource hands its form and table functions. A field names its column by a pointer to the probe's field, so the compiler checks the field, and the panel resolves it to its column when it registers.

A list of components is a constructor's arguments, as in `form.New(fields...)` and `table.New(columns...)`. `panels.NewResource[models.Product]()` names the model, since Go infers type parameters from arguments alone, and [`panels`](installation.md#define-panel-entry) holds the type of the panel's users, which the panel's package writes once. A field that isn't a column, or two fields on one column, stops the application as it starts, with every problem listed.

Builder declarations run once, when the panel registers, and do no I/O. Code that reads the database or the request, such as a `BeforeCreate` hook, takes the request's `context.Context` and returns an `error`, which halts the request. Laravel for Go serves each request on a goroutine of its own, so a hook's query waits without holding up other requests.

## A reading path through the framework

Start with [installation](https://laravel.com/go/docs/installation) to create and run the application. Read models and migrations for the database, then authorization for policies. The [testing guide](https://laravel.com/go/docs/testing) explains the test client and database isolation.

Read [Inertia](https://laravel.com/go/docs/inertia) when you need custom page responses or loading behaviour. The panel's [request lifecycle](../concepts/request-lifecycle.md) explains which framework services run for its pages.

These docs don't assume PHP Laravel or Filament experience. [Install Halogen](installation.md) once the application runs, so each model and policy has a defined place in the panel.

## Why it works this way

A panel using the application's services can share its writes, events and validation. A second ORM or permissions system would require maintaining the same business rules in several places.

Filament also builds on its Laravel application's services. Halogen follows that relationship for Laravel for Go, while naming columns through typed field pointers and sending a serialized schema across the browser boundary.

The trade-off is learning framework conventions alongside panel declarations. Keep framework questions in the framework documentation and panel behaviour in Halogen's guides; their responsibilities meet at models, policies and request handling.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Requirements and compatibility](compatibility.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
