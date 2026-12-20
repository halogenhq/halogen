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

Give your team a searchable customer list and forms for entering and editing customers. [Install Halogen](../getting-started/installation.md), declare a Laravel for Rust `#[model]` and run its migration before generating the [resource](index.md).

## Generate the files

Run the generator in your application so it can inspect the customers table.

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

The command follows modules and public re-exports from `src/lib.rs`. It creates a policy if one is missing, exports the resource and registers it when it finds the panel builder. It formats the files with your rustfmt settings and leaves the model alone.

Without `--generate`, you get empty form and table builders. With it, the command also writes components, tests and managers for supported relationships. It reads the table and connection named by `#[model]`, falling back to the model's inferred table and the default connection.

:::warning
A generated policy lets every panel user list, create, edit and delete records. [Restrict those abilities](authorization.md) before deployment.
:::

## Review the declaration [#read-what-it-wrote]

Review the PostgreSQL example against your store's rules. `CustomerResource` uses the name as the record title. It checks email uniqueness and offers the customer's newsletter and contact choices. The last method adds `OrdersRelationManager` from `crate::admin::relation_managers`.

::include[../../../rust/examples/shop/samples/roadmap/resources/create-a-resource.rs#resources/create-a-resource/3]{meta='title="src/admin/resources/customers.rs"'}

The generator looks for a title column in order, `name`, `title`, `label`, `email`, `slug`, then the first text column. It excludes the key, timestamps and `deleted_at` from the form. It marks fields required unless the model uses `Option` or `#[default]`.

Table metadata supplies three details.

- A declared `varchar(n)` or `char(n)` length gives a text input `max_length(n)`. PostgreSQL reports these as `character varying(n)` and `character(n)`. SQLite's `varchar` supplies no length.
- A single-column unique index gives a text or number input `unique()`. Primary keys and composite indexes don't qualify.
- A `text`, `mediumtext` or `longtext` column gets a textarea and stays off the list.

| Model column | Form | List |
|---|---|---|
| `String` | Text input, email input for `email`, textarea for long text | Sortable and searchable except for long text |
| `bool` | Toggle | Boolean icon and ternary filter |
| `Timestamp` or `Date` | Date-time picker | Sortable date or date and time |
| `Time` | Time picker | Sortable text |
| Integer or float | Text input | Sortable number |
| `Json<Vec<String>>` | Tags input | Badges |
| Enum | Select | Labelled badges and select filter |
| `Json<Vec<E>>` with `HasOptions` | Checkbox list up to six choices, multiple select above six | Omitted |
| `Json<BTreeMap<String, String>>` or `Json<Vec<(String, String)>>` | Key-value field | Omitted |
| `Value` named `body`, `content`, `description`, `intro`, `summary` or `bio` | Rich editor | Omitted |
| Belongs-to key | Relationship select | Relationship filter |
| `PasswordHash` | Password input required on Create | Omitted |

For `Customer::addresses`, write a [repeater](../forms/repeater.md) with the fields of `Address`. Derive `HasOptions` for an enum whose list needs choices. For other JSON shapes, choose a field that handles the stored value.

## Register and open the resource

If the report omits registration, add `.resource::<CustomerResource>()` to your panel, beside its renderer and other settings.

::include[../../../rust/examples/shop/docs/resources/src/create_a_resource.rs#resources/create-a-resource/4]{meta='title="src/admin/mod.rs"'}

Open `/admin/customers`. If boot fails, check the report for an invalid slug or a route another resource owns. See [Resource definition](definition.md) for the defaults.

## Choose generation scope

For categories with short forms, generate a [simple resource](simple-resources.md).

```shell
laravel make:halogen-resource Category --simple
```

To cover every model that lacks a resource, run the command across the application.

```shell
laravel make:halogen-resource --all --generate
```

Review skipped models and slug collisions in the report. With `--all`, omit the model, `--path` and `--record-title-attribute`. If you supply neither a model nor `--all`, the command prompts you.

| Flag | Effect |
|---|---|
| `--generate`, `-G` | Infer components and write tests |
| `--record-title-attribute email` | Use the email address as the title |
| `--view` | Give the generated policy a separate View ability |
| `--simple` | Open Create and Edit in modals |
| `--model Customer` | Specify the model by flag. A positional name must match. |
| `--path src/domain/customer.rs` | Locate a model outside the module search |
| `--force`, `-F` | Overwrite existing output |

## Review generated checks

The smoke test needs factories for users with and without access. Follow [Smoke-test every resource](../testing/smoke-tests.md) if the generator warns about a missing factory.

```shell
cargo test --test customers_resource
```

Review the schema snapshot the first run writes. Commit it with the resource once the fields and rules match your application.

## Troubleshooting

### Unreachable model

```text
There's no `#[model] struct Customer` in the modules of src/lib.rs. Pass its file with --path.
```

Check the module declarations from `src/lib.rs` or pass the model file with `--path`.

### Existing output

```text
src/admin/resources/customers.rs already exists. Pass --force to overwrite it.
```

Review any edits in the named file before using `--force`.

### Fields without lengths or unique checks

If the command can't read the table, it warns you and uses Rust types alone. Check the connection's `DATABASE_URL` and run the migration. Generate again with `--force` if you can replace the output.

### Unsupported column

```text
No form field for `price`: Halogen can't edit its type yet, so add one by hand if you need it.
```

Add a field that accepts the column type. For a decimal price, use a [text input](../forms/text-input.md) with `money()`.

## See also

- Reference: [Console commands](../reference/commands.md)
- How-to: [Customize the generators](../extending/generators.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
