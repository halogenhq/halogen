---
title: Define and register a resource
description: Generate a model’s resource from its columns and table, review its components and policy, and run the generated tests.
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

Before you start, complete [installation](../getting-started/installation.md), define a Laravel for Rust `#[model]` and run its migration. [Resources](index.md) explains the workflow the declaration supplies.

## Generate the files

```shell
laravel make:halogen-resource Customer --generate
```

The command reports what it wrote and what it left for you:

```text
Created src/admin/resources/customers.rs.
No form field for `addresses`: the generator writes no field for a list of `Address`, so add one by hand, such as a `Repeater` of its fields.
Added CustomerResource to the panel in src/admin/mod.rs.
Created src/admin/relation_managers/orders.rs.
Created tests/customers_resource.rs, whose first run writes the schema's snapshot for you to review and commit.
```

The command finds the model through the modules and public re-exports of `src/lib.rs`, exports the resource and registers it when it can locate the panel chain. It writes a policy when the model has none. With `--generate`, it chooses the components from the model's Rust types and its table, and writes the resource's tests and a relation manager for each relation it supports. Files follow your rustfmt configuration.

`--generate` runs in your application, so it reads the model's table through the model's connection: the one `#[model(connection = "..")]` names, or the default. The table is the one `#[model(table = "..")]` names, or the one `#[model]` gives the struct. The model file is never changed.

:::warning
Generated policies allow panel users to list, create, update and delete records. Restrict those abilities before deploying.
:::

## Review the declaration [#read-what-it-wrote]

This is what `--generate` writes for Shop's `Customer` on PostgreSQL. Read the fields and their rules as a starting point, since the table's metadata isn't the business's rules:

```rust,ignore {title="src/admin/resources/customers.rs"}
use halogen::form::{CheckboxList, DateTimePicker, Form, TagsInput, TextInput};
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
            TextInput::new(Customer::region).max_length(100),
            DateTimePicker::new(Customer::birthday),
            CheckboxList::new(Customer::newsletters).enum_options(),
            TextInput::new(Customer::discount),
            TagsInput::new(Customer::tags),
            CheckboxList::new(Customer::contact_channels).enum_options(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::id).label("ID").sortable(),
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::email).sortable().searchable(),
            TextColumn::new(Customer::phone).sortable().searchable(),
            TextColumn::new(Customer::country).sortable().searchable(),
            TextColumn::new(Customer::region).sortable().searchable(),
            TextColumn::new(Customer::created_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::updated_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::birthday).date().sortable(),
            TextColumn::new(Customer::discount).numeric(0).sortable(),
            TextColumn::new(Customer::tags).badge(),
        ))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<OrdersRelationManager>()
    }
}
```

A column that is neither an `Option` nor `#[default]` becomes a required field. The key, the timestamps and `deleted_at` aren't writable. The record title prefers `name`, `title`, `label`, `email`, then `slug`, before the first text column.

The table adds what the Rust types don't say:

- **Length.** A `varchar(n)` or `char(n)` column gives its text input `max_length(n)`. PostgreSQL names them `character varying(n)` and `character(n)`; SQLite's `varchar` keeps no length, so its fields have none.
- **Unique values.** A unique index on the column alone gives its text or number input `unique()`. The primary key and an index over several columns, such as `(customer_id, email)`, give none.
- **Long text.** A `text` column, or MySQL's and MariaDB's `mediumtext` and `longtext`, gets a `Textarea`, and the list leaves it out.

| Model data | Generated form | Generated list |
|---|---|---|
| `String` | Text input, an email input for `email`, or a textarea for long text | Sortable, searchable text; long text omitted. |
| `bool` | Toggle | Boolean icon and ternary filter. |
| `Timestamp` or `Date` | Date-time picker | Formatted, sortable text. |
| `Time` | Time picker | Sortable text. |
| Integer or float | Text input | Numeric, sortable text. |
| `Json<Vec<String>>` | Tags input | Badges. |
| Enum | Select of its options | Labelled badges and a select filter. |
| `Json<Vec<E>>` of a `HasOptions` enum | Checkbox list of its options, or a multiple select past six options | Omitted. |
| `Json<BTreeMap<String, String>>` | Key-value field | Omitted. |
| `Value` named `body`, `content`, `description`, `intro`, `summary` or `bio` | Rich editor | Omitted. |
| Belongs-to key | Relationship select | Relationship filter. |
| `PasswordHash` | Password input, required on Create | Omitted. |

The command names each column it writes no field for, with what to do: a list of a struct, such as `Customer::addresses`, takes a `Repeater` you write; a list of an enum without `HasOptions` gets its field once the enum derives it; and other JSON, such as a map's coordinates, takes the field that edits it. Without `--generate`, the form and table builders start empty.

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

`--all` reads each model's table as a single resource does, and reports the models it skipped and the slugs that collide with the panel's own routes. It can't accompany a model argument, `--path` or `--record-title-attribute`.

| Flag | Purpose |
|---|---|
| `--generate`, `-G` | Choose the components from the model and its table, and write tests. |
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

### Fields without lengths or unique checks

When the database has no table for the model, or the command can't read it, the command says so and writes the fields from the Rust types alone, without lengths, unique checks or textareas. Run the migration, check the connection's `DATABASE_URL`, then generate again with `--force`.

### Unsupported column

```text
No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it.
```

Choose components that accept the model's column type, such as a `TextInput` with `money()` for a `Decimal`.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Customize the generators](../extending/generators.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
