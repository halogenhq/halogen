---
title: Introduction
description: Halogen builds admin panels for Laravel for Rust from typed Rust declarations, served as a single-page app.
type: concept
related:
  - getting-started/installation
  - tutorial/index
  - getting-started/quickstart
  - getting-started/coming-from-filament
  - core-concepts/index
---

Halogen builds admin panels for [Laravel for Rust](https://laravel.com/rust), using the vocabulary of [Filament](https://filamentphp.com). You describe forms, lists, actions and dashboards in Rust. Halogen checks your policies and serves the pages as a single-page app.

![Shop's orders list with status tabs, search, shipping actions and pagination](../../art/orders-light.webp)

## What a panel looks like

A resource connects a model to its form, table and pages. This shortened customers resource uses Shop's models:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name)
                .description(Customer::email)
                .sortable()
                .searchable(),
            TextColumn::count(Customer::orders)
                .label("Orders")
                .sortable(),
        ))
    }
}
# fn main() {}
```

Builders take typed model columns: a missing column or an incompatible field fails compilation. The resource's policy decides which operations a user may perform, and the server checks it on requests.

Rust produces the versioned schema that travels to the browser as Inertia props. The renderer draws it. The `halogen-react` crate embeds its prebuilt scripts and styles, so serving a panel takes no frontend build. Custom themes and components have their own build steps.

## Who these docs are for

You can start with Rust and learn the framework parts as you use them. Filament developers will recognise resources, fields and actions; their declarations use Rust's types and naming conventions. Coding agents read the same documentation as Markdown.

## How the docs are organised

The examples use Shop's products, categories, customers and orders. Its application compiles the Rust samples as doctests.

The [Tutorial](../tutorial/index.md) builds Shop chapter by chapter. [Core concepts](../core-concepts/index.md) explains the schema, authorization and requests. Each feature section supplies guides and API references: [Resources](../resources/index.md), [Forms](../forms/index.md), [Tables](../tables/index.md), [Infolists](../infolists/index.md), [Actions](../actions/index.md), [Dashboards and widgets](../dashboards-and-widgets/index.md), [Notifications](../notifications/toasts.md), [Panels](../panels/index.md), [Users and access](../users-and-access/index.md), [Realtime and collaboration](../realtime-and-collaboration/index.md), [AI and APIs](../ai-and-apis/index.md) and [Extending Halogen](../extending/index.md).

[Testing](../testing/index.md) covers assertions and smoke tests; [Deploy a panel](../production/deployment.md) covers running the application.

## Guides

Choose the tutorial above for a complete application, or one of these starting points:

- [Installation](installation.md): add Halogen and log in.
- [Quickstart](quickstart.md): build and test one products resource in about 15 minutes.
- [Halogen for Filament developers](coming-from-filament.md): carry familiar concepts into Rust.
- [Halogen for Rust developers](new-to-laravel.md): learn the framework parts a panel uses.
- [Building with coding agents](coding-agents.md): provide the skill and version-matched documentation.
- [Shop and The Forge](example-apps.md): find working applications to read and run.

## Reference

[Reference](../reference/index.md) collects commands, configuration, errors and routes. [Filament to Halogen](../reference/filament-map.md) maps Filament names to Halogen APIs.
