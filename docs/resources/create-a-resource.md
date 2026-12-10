---
title: Create a resource
description: Generate a model’s resource, inspect its components and policy, and run the generated tests.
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

Generate a resource's form, table and policy from a model, then register it with your panel.

Before you start: complete [Installation](../getting-started/installation.md) and declare the model with `#[model]` in your application crate.

## Generate the resource

```shell
laravel make:halogen-resource Customer --generate
```

The generator reports the files it writes:

```text
Created src/admin/resources/customers.rs.
Added CustomerResource to the panel in src/admin/mod.rs.
Created src/admin/relation_managers/orders.rs.
Created tests/customers_resource.rs, whose first run writes the schema's snapshot for you to review and commit.
```

It follows `mod` declarations and public re-exports from `src/lib.rs` to find `Customer`, creates and exports a policy if one doesn't exist, and writes and registers the resource. The model file stays as it is: the resource binds to the columns that `#[model]` declares.

With `--generate`, it also creates resource tests and managers for has-many and many-to-many relations to application models. Written files are formatted using your rustfmt configuration.

:::warning
A generated policy allows every panel user to list, create, edit and delete records. Restrict it before deployment using [Authorize a resource](authorization.md).
:::

## Read what it wrote

`--generate` derives components from Rust types and database metadata. Length limits become `max_length` rules; unique indexes become `unique` rules. A generated customer resource has this shape:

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

Fields are required for columns that are neither optional nor defaulted. Managed keys and timestamps appear in the table without editable fields. The generator chooses the record title from text columns named `name`, `title`, `label`, `email` or `slug`, in that order, then falls back to the first text column.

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

Unsupported types, including `Decimal`, are reported for you to configure. For a price, use `TextInput::new(Product::price)` and `TextColumn::new(Product::price).money("USD")`. Without `--generate`, both builders start empty.

## Register it with the panel

The generator adds the resource to the panel chain when it can locate it. Otherwise, add the reported registration yourself:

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

Open `/admin/customers` to use the list and record pages. The panel builds resource schemas at registration and reports configuration problems together. [Boot checks and errors](../reference/boot-errors.md) explains failures such as duplicate slugs.

## Generate a simple resource

```shell
laravel make:halogen-resource Category --simple
```

A [simple resource](simple-resources.md) creates and edits through list modals. Use it for short forms.

## Generate every resource at once

```shell
laravel make:halogen-resource --all --generate
```

`--all` processes models without resources and reports skipped models with their reasons. This includes slugs that collide with [the panel's own paths](labels-and-urls.md#avoid-the-panels-own-paths). Generation, View, simple-resource and overwrite options apply to each model. Don't combine `--all` with a model name, `--path` or `--record-title-attribute`.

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

Without a model argument, `--model` or `--all`, the command prompts for a model. If both model forms are supplied, they must agree.

## Run the generated tests

The generated test file contains a resource smoke test and a user-visible schema snapshot. The smoke test uses model and user factories. The snapshot's first run writes `tests/snapshots/customers.user.json`; review it before committing.

```shell
cargo test --test customers_resource
```

A missing factory produces a generator warning. [Smoke-test every resource](../testing/smoke-tests.md) covers factory setup and users whose abilities are denied.

## Troubleshooting

### The command finds no model

```text
There's no `#[model] struct Customer` in the modules of src/lib.rs. Pass its file with --path.
```

Pass `--path src/domain/customer.rs` when module traversal can't reach the model, including modules included through `#[path]`.

### The command refuses to write the resource

```text
src/admin/resources/customers.rs already exists. Pass --force to overwrite it.
```

An output resource or generated test already exists. Use `--force` if you intend to replace it.

### A column has no field

```text
No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it.
```

Configure that column manually using components compatible with its Rust type.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Customize the generators](../extending/generators.md)
- Concept: [What the compiler and the boot check catch](../core-concepts/type-safety.md)
- Tutorial: [Manage products](../tutorial/products.md)
