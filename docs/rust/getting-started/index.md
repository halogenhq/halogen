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

Halogen is an admin panel framework for Laravel for Rust and Laravel for Go. You declare resources, forms, tables and actions on the server. A renderer draws their versioned schema as a single-page application.

![Shop's orders list with customer names, status tabs and shipping actions.](../../../art/orders-light.webp)

The panel is the team's application area: Shop's staff find orders and ship them, while admins maintain its catalog. Your public storefront and other application routes can remain separate.

## Choose a starting point

Use the quickstart for one working resource, the tutorial for a store workflow, or the Filament introduction to map familiar concepts. Check requirements before adding dependencies.

A resource binds controls to model columns and names its policy:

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


Register that declaration on a panel to serve its pages. Its policy governs access, and its form supplies server validation. The [concepts section](../concepts/index.md) explains those boundaries.

## Guides

- [Choosing Halogen](alternatives.md) compares the architectural choices and extension costs.
- [Install Halogen](installation.md) adds the panel, renderer and first login.
- [Run and develop a panel](development.md) covers the local development loop.
- [Build your first resource](quickstart.md) adds Products and a smoke test.
- [Laravel foundations](new-to-laravel.md) introduces the services beneath a panel.
- [Halogen for Filament developers](coming-from-filament.md) maps familiar declarations to typed builders.
- [Build with coding agents](coding-agents.md) configures documentation and inspection tools.
- [Shop and The Forge](example-apps.md) points to runnable examples.

## Reference

[Requirements and compatibility](compatibility.md) lists the language, framework, database and browser requirements. Follow [testing](../testing/index.md) once the first resource is registered.

## The editions and shared pages

Read the Rust edition when writing a Laravel for Rust application. The Go edition covers the same subjects with its own declarations. The edition switcher preserves the section and heading where a counterpart exists.

The shared section documents the wire, browser extensions and project policies once for both editions. Rust application samples compile against Shop. Wire definitions come from the neutral JSON Schema contract, rather than a backend language's types.

## See also

- Tutorial: [Build the Shop](../tutorial/index.md)
- How-to: [Define and register a resource](../resources/create-a-resource.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
