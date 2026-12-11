---
title: Core concepts
description: The parts of a panel, their responsibilities, and the concepts behind its requests, schema, authorization and writes.
type: explanation
related:
  - concepts/request-lifecycle
  - concepts/schema-and-renderers
  - concepts/authorization
  - resources/create-a-resource
---

A Halogen panel gives your application's users pages for reading and changing records. You declare those pages in Rust; a renderer turns their schema into a single-page app. These concepts explain where the declarations end, where the browser begins, and which checks protect the data between them.

## The pieces of a panel

| Piece | Its responsibility | In Shop |
|---|---|---|
| Panel | Login, routes, navigation and shared settings | The team’s `/admin` panel |
| Resource | Pages for a model, with a policy, form and table | `CustomerResource` |
| Field and table column | An input and a displayed cell bound to typed columns | `Customer::name` |
| Filter and tab | A named way to narrow a list | Pending orders |
| Action | An authorized operation with typed input | `MarkAsShipped` |
| Infolist and entry | A read-only arrangement of record values | An order’s View page |
| Page and widget | A screen and the summaries it contains | `ShopDashboard` and `ShopOverview` |
| Schema and renderer | The page description and the code that draws it | JSON and `halogen-react` |

```text
Rust resource ─► schema in Inertia props ─► renderer ─► page
      ▲                                                │
      └──── request: policy, scope, validation, write ──┘
```

Rust builds the schema, Inertia carries it, and the renderer draws it. A user's next interaction sends a request back to the server, where the resource checks access and performs the read or write.

## A resource and its panel

A resource binds its form and table to one model and names the policy that authorizes its operations:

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

Registering the resource makes its pages part of the panel:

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

The customers list lives at `/admin/customers`. Its search, sorting and record operations use the resource's declarations. The policy determines which operations each user can reach.

The compiler checks column types and policy requirements. The boot check catches invalid combinations of declarations. Each request checks the user's access and looks up records within the resource's scope. Buttons reflect those decisions; the server makes them again when a request arrives.

## Guides

- [How a panel handles a request](request-lifecycle.md): routes, middleware, checks and responses.
- [Authorization](authorization.md): policies, scopes and denials.
- [The life of a write](writes.md): validation, hooks, transactions and events.
- [Renderers and the frontend](schema-and-renderers.md): the prebuilt panel and your own frontend code.
- [One panel, three doors](three-doors.md): browser pages, MCP and the HTTP API.
- [Performance](performance.md): request work, database costs and bundle budgets.

## Reference

- [The schema](schema-and-renderers.md): the data exchanged with a renderer.
- [What the compiler and the boot check catch](type-safety.md): configuration mistakes and their diagnostics.
- [Create a resource](../resources/create-a-resource.md): the guide to declaring your own pages.
