---
title: Core concepts
description: The vocabulary of a Halogen panel, from panels and resources to the schema and the renderer, and how the pieces fit together.
type: concept
related:
  - core-concepts/request-lifecycle
  - core-concepts/schema
  - core-concepts/authorization
  - resources/create-a-resource
---

Halogen builds an admin panel from Rust: you declare what the panel holds, and Halogen serves it as a single-page app in the browser. This section explains the ideas the rest of the docs take for granted, so that a compile error, a boot error or a `404` makes sense when you meet one.

## The vocabulary

| Term | What it is | In Shop |
|---|---|---|
| Panel | A set of pages under one path, with its own login, navigation and middleware | `app::admin::panel()`, at `/admin` |
| Resource | A model's list, create, edit and View pages, declared once with `#[halogen::resource]` | `OrderResource`, `ProductResource` |
| Policy | Laravel for Rust's authorization type, whose methods the resource calls on every read and write | `OrderPolicy`, with `ship` beside the standard methods |
| Field | An input of a form, bound to a typed column | `TextInput::new(Order::number)` |
| Column | A cell of a table, bound to a typed column | `TextColumn::new(Order::total).money("USD")` |
| Filter, tab | A narrowing of a list, chosen by the user | the orders' Pending and Processing tabs |
| Action | A typed operation on a record, a selection or nothing, with its own authorization | `MarkAsShipped` |
| Entry, infolist | A read-only display of a record's value, on a View page | |
| Widget, dashboard | A stat, chart or table on a page of its own | `ShopOverview` on `ShopDashboard` |
| Page | A page of the panel beyond the resources: composed in Rust or drawn by your own component | |
| The schema | The versioned JSON that the panel sends the browser | |
| Renderer | The frontend that draws the schema; React, through `halogen-react` | `.renderer::<React>()` |
| Boot check | What the panel verifies when the application starts | |

## A panel in two files

A resource names its model and its policy, and builds a form and a table over the model's typed columns:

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
            TextColumn::new(Customer::name).searchable().sortable(),
            TextColumn::new(Customer::country).sortable(),
        ))
    }
}
# fn main() {}
```

The panel names who may enter, the renderer that draws it and its resources:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::admin::resources::CustomerResource;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<CustomerResource>()
}
# fn main() {}
```

That is a working list at `/admin/customers`, with search, sorting, a create page, an edit page and a delete, each asked of `CustomerPolicy` before it runs.

## The mental model

**Rust describes; the renderer draws.** The builders produce [the schema](schema.md), a description of each page that travels to the browser as Inertia props. The renderer draws it. Your Rust code never writes HTML, and the renderer never decides what a user may see.

**Every request goes through the panel's own stack.** A request passes the panel's middleware, its access rule, the resource's policy and its query scope before a handler reads a record. [How a panel handles a request](request-lifecycle.md) follows one from the URL to the drawn page.

**Mistakes fail early.** Columns are typed, so a field over the wrong column doesn't compile. What the compiler can't see, the [boot check](type-safety.md) refuses before the panel serves a page. What only a request can tell, such as a record outside the user's scope, fails closed.

**One path for each write.** A save from a form, a modal, an action, an import or an AI client goes through the same validation, hooks, transaction and events. [The life of a write](writes.md) lists the steps.

## In this section

- [How a panel handles a request](request-lifecycle.md): the middleware stack, the checks and the props, in order.
- [The schema](schema.md): what the browser receives, what it never receives, and the version promise.
- [What the compiler and the boot check catch](type-safety.md): the three layers of checks, with real messages.
- [Authorization](authorization.md): policies on every read and write, scopes, and what a refused user sees.
- [The life of a write](writes.md): validation, hooks, transactions, version tokens and write events.
- [Renderers and the frontend](frontend.md): Rust, `@halogenhq/core` and the renderer, and when you write TSX.
- [One panel, three doors](three-doors.md): the pages, the MCP server and the HTTP API over the same handlers.
- [Performance](performance.md): what a request computes, how large tables stay fast, and the published budgets.
