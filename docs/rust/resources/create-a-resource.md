---
title: Define and register a resource
description: Generate a resource from a model’s columns and table, review its fields, columns and policy, and run its tests.
type: how-to
related:
  - resources/definition
  - users-and-access/authorization
  - testing/smoke-tests
  - extending/generators
prerequisites:
  - resources
filament: make:filament-resource
---

Give your team a searchable customer list and forms for entering and editing customers. [Install Halogen](../getting-started/installation.md), declare the model with Laravel Rust's `#[model]` and run its migration before you generate the [resource](index.md).

## Generate the files

Run the generator from your application's root, with `DATABASE_URL` pointing at the database that holds the customers table.

```shell
laravel make:halogen-resource Customer --generate
```

Check the report for columns that need a field and files that need review.

```text
Created src/admin/resources/customers.rs.
No form field for `addresses`: the generator writes no field for a list of `Address`, so add one by hand, such as a `Repeater` of its fields.
Added CustomerResource to the panel in src/admin/mod.rs.
Created src/admin/relation_managers/orders.rs.
Created tests/customers_resource.rs, whose first run writes the schema's snapshot for you to review and commit.
```

The command finds the model through the modules and re-exports of `src/lib.rs`, and reads the model's table through its own connection. It exports the resource from `src/admin/resources/mod.rs` and registers it on the panel in `src/admin/mod.rs`, or prints the line to add when it can't place it. It uses `CustomerPolicy`, or writes a policy when the model has none, and leaves the model's file alone. It formats the files with your rustfmt settings.

Without `--generate`, you get an empty form and an empty table, and the command reads no table. With it, the command fills the form, the list and its filters in, and writes the resource's tests and a [relation manager](relation-managers.md) for each relation that lists records: `#[has_many]`, `#[has_many_through]`, `#[morph_many]`, `#[belongs_to_many]`, `#[morph_to_many]` and `#[morphed_by_many]`.

:::warning
A generated policy lets every panel user list, create, edit and delete records. [Restrict those abilities](../../users-and-access/authorization.md) before you deploy.
:::

## Review the declaration [#read-what-it-wrote]

Review the PostgreSQL output against your store's rules. `CustomerResource` titles each customer by their name, checks that an email address is unique and offers the newsletters and contact channels as checkboxes. Its last method lists the customer's orders through `OrdersRelationManager`, which the generator wrote in `src/admin/relation_managers/orders.rs`.

::include[../../../rust/examples/shop/docs/resources/src/create_a_resource.rs#resources/create-a-resource/3]{meta='title="src/admin/resources/customers.rs"'}

The generator takes the record title from the first of the text columns `name`, `title`, `label`, `email` and `slug`, or else from the model's first text column, and `--record-title-attribute` names another. The form leaves out the key, `created_at`, `updated_at` and `deleted_at`, and a user can hide the timestamps from the list. A field is `required()` unless the model's field is an `Option` or has `#[default]`. A toggle is always on or off, and a list, a map or a rich text may stay empty.

Table metadata supplies three details.

- A declared `varchar(n)` or `char(n)` length gives a text input `max_length(n)`. PostgreSQL reports these as `character varying(n)` and `character(n)`. SQLite's `varchar` supplies no length.
- A unique index on one column, other than the primary key, gives a text or number input `unique()`.
- A `text`, `mediumtext` or `longtext` column gets a textarea and stays off the list.

| Model field | Form | List |
|---|---|---|
| `String` | Text input, `email()` for an `email` column, textarea for long text | Sortable and searchable, except for long text |
| `bool` | Toggle | Boolean icon and ternary filter |
| `Timestamp` | Date-time picker | Sortable date and time |
| `Date` | Date-time picker, which shows the date alone | Sortable date |
| `Time` | Time picker | Sortable |
| `i16`, `i32`, `i64`, `f32`, `f64` or `Decimal` | Text input | Sortable number, with two decimals for a float or a `Decimal` |
| Enum | Select | Labelled badges and select filter |
| `Json` of a list of an enum with `HasOptions` | Checkbox list up to six values, multiple select above six | Omitted |
| `Json<Vec<String>>` | Tags input | Badges |
| `Json<BTreeMap<String, String>>` or `Json<Vec<(String, String)>>` | Key-value field | Omitted |
| `Value` named `body`, `content`, `description`, `intro`, `summary` or `bio` | Rich editor | Omitted |
| Key of a `#[belongs_to]` relation | Searchable select over the related model's title | Relationship filter |
| `PasswordHash` | Password input, required on Create | Omitted |

An `Option` takes the row of its type. An enum derives `HasOptions` to word its options, and one without it reads as the names of its variants. A list of an enum needs the derive.

For `Customer::addresses`, write a [repeater](../../forms/repeater.md) with the fields of `Address`. The command also leaves out an `Option<bool>`, a JSON shape that the table lacks, a token such as `remember_token`, and a field that the model keeps out of JSON with `#[serde(skip)]`. Choose a field that edits the stored value.

## Register and open the resource

The report says that the command added the resource to your panel. If it printed the line instead, add it beside the panel's renderer and its other settings.

::include[../../../rust/examples/shop/docs/resources/src/create_a_resource.rs#resources/create-a-resource/4]{meta='title="src/admin/mod.rs"'}

Start the application and open `/admin/customers`. If it doesn't start, read the problems that the [boot check](../reference/boot-errors.md) lists, such as a slug that isn't in kebab case or one that another resource takes. A relation manager needs a resource of its related model in the panel, so register the orders too.

## Choose generation scope

For categories with short forms, generate a [simple resource](simple-resources.md).

```shell
laravel make:halogen-resource Category --simple
```

To cover every model that lacks a resource, run the command across the application.

```shell
laravel make:halogen-resource --all --generate
```

`--all` skips a model that has a resource already, and one whose slug is one of the panel's own paths, such as `notifications`, with a note in the report. With `--all`, leave out the model, `--path` and `--record-title-attribute`. With neither a model nor `--all`, the command asks for the model.

| Flag | Effect |
|---|---|
| `--generate`, `-G` | Fill the form, the list and its filters from the model and its table, and write the relation managers and the tests |
| `--record-title-attribute email` | Title each record by its email address |
| `--view` | Authorize the View page with the policy's own `view`, rather than with `update` |
| `--simple` | Create and edit in the list's modals |
| `--all` | Write a resource for each model that has none |
| `--model Customer` | Name the model by flag. A positional name must match. |
| `--path src/domain/customer.rs` | Read a model that the modules of `src/lib.rs` don't lead to |
| `--force`, `-F` | Overwrite the files that exist |

## Review generated checks

`tests/customers_resource.rs` lists, creates, edits and deletes customers as a user whom the policy allows everything, and compares the schema with a snapshot. It creates records with `User::factory()` and `Customer::factory()`, and the report warns about a model without a factory. Follow [Smoke-test every resource](../testing/smoke-tests.md) to write one.

```shell
cargo test --test customers_resource
```

The first run writes the schema's snapshot and fails, so that you read it. Review the snapshot, run the command again, and commit it with the resource once the fields and rules match your application.

## Troubleshooting

### Unreachable model

```text
There's no `#[model] struct Customer` in the modules of src/lib.rs. Pass its file with --path.
```

Check the module declarations from `src/lib.rs`, or pass the model's file with `--path`.

### Existing output

```text
src/admin/resources/customers.rs already exists. Pass --force to overwrite it.
```

Review your edits in the named file before you pass `--force`, which overwrites the resource, its tests and its relation managers.

### Fields without lengths or unique checks

When the database has no table of the model, or the command can't read it, the report says so and the fields come from the Rust types alone:

```text
The database has no table `customers` for Customer yet, so its fields go without the lengths, unique checks and long text that the table would give: migrate it, then generate again.
```

Check `DATABASE_URL` and run the migrations, then generate again with `--force` if you can replace the output.

### Unsupported column

```text
No form field for `stock_levels`: the generator writes no field for its type, so add one by hand if you need it.
```

Add a field that accepts the column's type. For Shop's stock levels, use a [slider](../../forms/slider.md) with two thumbs.

## See also

- Reference: [Console commands](../reference/commands.md#makehalogen-resource)
- How-to: [Customize the generators](../../extending/generators.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
