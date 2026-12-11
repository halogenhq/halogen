---
title: Define and register a resource
description: Generate a model’s resource, inspect its components and policy, and run the generated tests.
type: how-to
related:
  - resources/definition
  - resources/authorization
  - testing/smoke-tests
  - extending/generators
prerequisites:
  - resources
filament: make:filament-resource
roadmap: [P41]
---

Generate and register a resource so the team can list, create, read and edit your model's records.

Before you start, complete [installation](../getting-started/installation.md) and define a Laravel for Rust `#[model]`. [Resources](index.md) explains the workflow the declaration supplies.

## Generate the files

```shell
laravel make:halogen-resource Customer --generate
```

The command reports its output paths:

```text
Created src/admin/resources/customers.rs.
Added CustomerResource to the panel in src/admin/mod.rs.
Created src/admin/relation_managers/orders.rs.
Created tests/customers_resource.rs, whose first run writes the schema's snapshot for you to review and commit.
```

It traverses modules and public re-exports from `src/lib.rs`, exports the resource and registers it when it can locate the panel chain. An absent policy is generated too. `--generate` also writes resource tests and managers for supported application-model relations. Files follow your rustfmt configuration.

:::warning
Generated policies allow panel users to list, create, update and delete records. Restrict those abilities before deploying.
:::

## Review the declaration [#read-what-it-wrote]

Inspect generated fields and validation rather than treating database metadata as the business rules:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};

use crate::admin::relation_managers::OrdersRelationManager;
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
            TextInput::new(Customer::email).email().required().max_length(255).unique(),
            TextInput::new(Customer::phone).max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::id).label("ID").sortable(),
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::email).sortable().searchable(),
            TextColumn::new(Customer::phone).sortable().searchable(),
            TextColumn::new(Customer::country).sortable().searchable(),
            TextColumn::new(Customer::created_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::updated_at)
                .date_time()
                .sortable()
                .toggleable(),
        ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<OrdersRelationManager>()
    }
}
```

Nonoptional columns without defaults become required fields. Managed keys and timestamps aren't writable. Database lengths and unique indexes supply rules. The record title prefers `name`, `title`, `label`, `email`, then `slug`, before the first text column.

| Model data | Generated form | Generated list |
|---|---|---|
| Text | Text input, email input or textarea for long text | Searchable text; long text omitted. |
| Boolean | Toggle | Boolean icon and ternary filter. |
| Date/time | Date-time or time picker | Formatted sortable text. |
| Integer or float | Numeric text input | Numeric sortable text. |
| String list | Tags input | Badges. |
| Enum | Select | Labelled badges and select filter. |
| Belongs-to key | Relationship select | Relationship filter. |
| Password hash | Password input, required on Create | Omitted. |
| Supported JSON | Checkbox list, rich editor or key-value field | Depends on its contents. |

Unsupported data types are reported. Configure `Decimal` prices with compatible fields and money columns yourself. Without `--generate`, form and table builders start empty.

## Register and open the resource

If registration wasn't inserted, add it to the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# use crate::models::User;
# use crate::policies::AdminPolicy;
use halogen::Panel;

use crate::admin::resources::CustomerResource;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).resource::<CustomerResource>()
}
# fn main() {}
```

Open `/admin/customers`. Registration collects schema problems for the boot report, including invalid or colliding slugs. The [definition reference](definition.md) lists arguments and defaults.

## Choose generation scope

Generate short modal forms with `--simple`:

```shell
laravel make:halogen-resource Category --simple
```

Generate resources for all models lacking one:

```shell
laravel make:halogen-resource --all --generate
```

`--all` reports skipped models and route collisions. It can't accompany a model argument, `--path` or `--record-title-attribute`.

| Flag | Purpose |
|---|---|
| `--generate`, `-G` | Populate components and write tests. |
| `--record-title-attribute email` | Select the title column. |
| `--view` | Add a separate view policy ability. |
| `--simple` | Create and edit in list modals. |
| `--model Customer` | Name the model; must agree with a positional name. |
| `--path src/domain/customer.rs` | Resolve an otherwise unreachable model file. |
| `--force`, `-F` | Replace generated files. |

Without a model or `--all`, the command prompts for a model.

## Review generated checks

The smoke test uses factories to exercise allowed and denied users. The schema snapshot's first run writes a file to review:

```shell
cargo test --test customers_resource
```

A missing factory produces a warning. [Smoke-test every resource](../testing/smoke-tests.md) explains fixture setup.

## Troubleshooting

### Unreachable model

```text
There's no `#[model] struct Customer` in the modules of src/lib.rs. Pass its file with --path.
```

Supply `--path` when module traversal can't reach the model.

### Existing output

```text
src/admin/resources/customers.rs already exists. Pass --force to overwrite it.
```

Use `--force` only when replacing the reported files is intended.

### Unsupported column

```text
No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it.
```

Choose components that accept the model's column type.


## See also

- Reference: [Console commands](../reference/commands.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
