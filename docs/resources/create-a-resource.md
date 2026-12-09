---
title: Create a resource
description: Generate a resource for a model with make:halogen-resource, filled in from the model's columns and the database, then register it with the panel.
type: how-to
related:
  - resources/authorization
  - reference/commands
  - testing/smoke-tests
  - extending/generators
prerequisites:
  - resources
filament: make:filament-resource
roadmap: [P41]
---

Give a model its list, create, edit and View pages in the panel, with a form and a table chosen from its columns.

Before you start: the panel exists (`halogen:install`, see [Installation](../getting-started/installation.md)), and the model is a `#[model]` struct of your crate.

## Generate the resource

```shell
laravel make:halogen-resource Customer --generate
```

```text
Created src/admin/resources/customers.rs.
Added CustomerResource to the panel in src/admin/mod.rs.
Created src/admin/relation_managers/orders.rs.
Created tests/customers_resource.rs, whose first run writes the schema's snapshot for you to review and commit.
```

The command finds `Customer` by following your crate's `mod` declarations from `src/lib.rs`, and the `pub use` lines that re-export it. Then it:

- adds `halogen::columns!(Customer);` under the struct, unless the line is there, so the builders can take the model's typed columns;
- writes `CustomerPolicy` in `src/policies/customer.rs` and exports it from `src/policies/mod.rs`, unless the crate has a `CustomerPolicy` already;
- writes `CustomerResource` in `src/admin/resources/customers.rs`, exports it from `src/admin/resources/mod.rs`, and adds `.resource::<resources::CustomerResource>()` to the panel in `src/admin/mod.rs`;
- with `--generate`, writes a relation manager for each `#[has_many]` and `#[belongs_to_many]` relation to another model of your crate, here the customer's orders, and the resource's tests.

Rustfmt formats every file it writes or edits, with your `rustfmt.toml`, so `cargo fmt --check` passes on the result.

:::warning
A policy that the command writes lets every panel user view, create, edit and delete every record, and the command warns you about it. Narrow it before you deploy: [Authorize a resource](authorization.md).
:::

## Read what it wrote

With `--generate`, every column that Halogen can show gets a form field and a table column, and some get a filter. The command reads the migrated database as well, so a `varchar(n)` gives `max_length(n)` and a unique index gives `unique()`. Shop's `customers` table makes this resource:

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

A field is `required()` unless its column is an `Option` or `#[default]`. `record_title_attribute` names each record in headings, breadcrumbs and toasts. The command picks the first text column named `name`, `title`, `label`, `email` or `slug`, in that order, or else the model's first text column. The columns that the framework manages, `id` and the timestamps, get a table column and no field.

Each column's Rust type picks its field, column and filter:

| Model column | Form field | Table column | Filter |
|---|---|---|---|
| `String` | `TextInput`, with `email()` for a column named `email`; a `Textarea` for long text, which the table leaves out | `TextColumn`, sortable and searchable | |
| `bool` that isn't an `Option` | `Toggle` | `IconColumn::new(..).boolean()` | `TernaryFilter` |
| `Timestamp` or `civil::Date` | `DateTimePicker` | `TextColumn` with `date_time()` or `date()`, sortable | |
| `civil::Time` | `TimePicker` | `TextColumn`, sortable | |
| `i16`, `i32`, `i64` | `TextInput` for a number | `TextColumn` with `numeric(0)`, sortable | |
| `f32`, `f64` | `TextInput` for a number | `TextColumn` with `numeric(2)`, sortable | |
| `Json<Vec<String>>`, `Vec<String>` | `TagsInput` | `TextColumn` with `badge()` | |
| `Json<Vec<E>>` of an enum that derives `HasOptions` | `CheckboxList` of its options, or a multiple `Select` past a handful | | |
| `Json<Value>` of the rich editor | `RichEditor` | | |
| `Json<BTreeMap<String, String>>` | `KeyValue` | | |
| An enum of your crate, such as `OrderStatus` | `Select` of its variants, with `enum_options()` when it derives `HasOptions` | `TextColumn` with `badge()` and the variants' labels, sortable | `SelectFilter` |
| The key of a `#[belongs_to]` relation, such as `customer_id` | `Select::relationship`, labelled by the related model's text column | | `SelectFilter::relationship` |
| `PasswordHash` | `TextInput` with `password().revealable()`, required on create | | |

The command names each column it leaves without a field, such as a `Decimal`, for you to add one. Without `--generate`, the form and the table start empty, for you to fill in.

## Register it with the panel

The command adds the resource to the panel's chain. When it can't find the chain, it prints the line to add:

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

Start the app and open `/admin/customers`. The list, the **New customer** button, the edit page and the View page all work.

The panel builds every resource's form, table and actions once, as it boots, and refuses to start on a mistake, such as two resources with one slug, with a report that names each one ([Boot checks and errors](../reference/boot-errors.md)).

## Generate a simple resource

```shell
laravel make:halogen-resource Category --simple
```

A [simple resource](simple-resources.md) creates and edits its records in a modal over the list, with no create or edit page. It suits a model of a few fields.

## Generate every resource at once

```shell
laravel make:halogen-resource --all --generate
```

`--all` writes a resource for each model of your crate that has none, with `--generate`, `--view`, `--simple` and `--force` applying to each. It names every model it skips and why, such as a model whose slug would be one of [the panel's own paths](labels-and-urls.md#avoid-the-panels-own-paths). It takes no model, no `--path` and no `--record-title-attribute`.

## Choose the options

| Flag | Does |
|---|---|
| `--generate`, `-G` | Fills the form, table, filters and relation managers in from the model and the database, and writes the tests |
| `--record-title-attribute email` | The column that names each record, in place of the one the command picks |
| `--view` | Authorizes the View page with the policy's own `view` method rather than `update` ([Add a View page](view-page.md)) |
| `--simple` | Writes a simple resource |
| `--all` | Writes a resource for every model that has none |
| `--model Customer` | Names the model, as the argument does; the two must agree |
| `--path src/domain/customer.rs` | Reads the model from a file that your crate's modules don't lead to |
| `--force`, `-F` | Overwrites the resource, its tests and its relation managers, which it otherwise leaves alone |

Given no model, no `--model` and no `--all`, the command asks for one.

## Run the generated tests

`tests/customers_resource.rs` holds two tests: a smoke test that opens every page and runs every write as a user from `User::factory()`, on records from `Customer::factory()`, and a snapshot of what the user sees of the form and the table. The snapshot test writes `tests/snapshots/customers.user.json` on its first run, for you to review and commit.

```shell
cargo test --test customers_resource
```

The command warns when the model has no factory. [Smoke-test every resource](../testing/smoke-tests.md) covers both tests and the users a policy denies.

## Troubleshooting

### The command finds no model

```text
There's no `#[model] struct Customer` in the modules of src/lib.rs. Pass its file with --path.
```

The model sits in a module that `src/lib.rs` doesn't reach through `mod` declarations, such as one included with `#[path]`. Pass its file with `--path src/domain/customer.rs`.

### The command refuses to write the resource

```text
src/admin/resources/customers.rs already exists. Pass --force to overwrite it.
```

The resource's file exists, or with `--generate`, its test file does. Pass `--force` to overwrite them, or delete them first.

### A column has no field

```text
No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it.
```

The generator maps no field to the column's type, as with `Product::price`, a `Decimal`. Add the field and the table column yourself: `TextInput::new(Product::price)` and `TextColumn::new(Product::price).money("USD")` bind to a `Decimal`, as Shop's do.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Customize the generators](../extending/generators.md)
- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Tutorial: [Manage products](../tutorial/products.md)
