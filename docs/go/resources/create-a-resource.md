---
title: Define and register a resource
description: Generate a resource from a Go model and its table, review its fields, columns and policy, register it, and run its tests.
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

Give your team a searchable customer list and forms for entering and editing customers. [Install Halogen](../getting-started/installation.md), declare the model as an exported struct in your application's `models` package and run its migration before you generate the [resource](index.md).

## Generate the files

Run the generator from your application's root, with `DATABASE_URL` pointing at the database that holds the customers table.

```shell
laravel make:halogen-resource Customer --generate
```

Check the report for columns that need a field and files that need review.

```text
Relation manager created at `admin/customer_orders.go`.
Order has no name or title column to show its records by: name one with RecordTitleAttribute before adding an attach or an associate.
The addresses column of Customer is left out: the generator writes no field for a list of Address, so add one by hand, such as a Repeater of its fields.
Resource created at `admin/customers.go`.
Its policy lets every panel user view, create, edit and delete every customer: narrow it to the application's rules before you deploy.
Created `admin/customers_test.go`, whose first run writes the schema's snapshot for you to review and commit.
List it with `.Resources(Customers())` on the panel.
```

The command parses the files of the `models` package for the struct, its fields with their tags, and its enums. It takes the table from the model's `TableName` method, or else from the struct's name in snake case and plural, and reads that table's columns and indexes from the database. It writes into the panel's package, `admin` unless `--dir` names another, and leaves the model, the panel and `go.mod` alone. It formats the files as `gofmt` does.

Without `--generate`, you get an empty form and a list with the ID column, and the command reads no table. With it, the command fills the form, the list and its filters in, and writes a [relation manager](relation-managers.md) from the related model's table for each field that lists records: `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` and `morphed_by_many`.

:::warning
A generated policy lets every panel user list, create, edit and delete records. [Restrict those abilities](../../users-and-access/authorization.md) before you deploy.
:::

## Review the declaration [#read-what-it-wrote]

Review the PostgreSQL output against your store's rules. `Customers` titles each customer by their name, checks that an email address is unique and offers the newsletters and contact channels as checkboxes. It lists the customer's orders through `CustomerOrders`, which the generator wrote beside it. It builds on the `panels` value and the `Resource` and `Policy` types that `halogen:install` declares in `admin/panel.go`.

::include[../../../go/examples/shop/docs/resources/create-a-resource/admin/customers.go#resources/create-a-resource/3]{meta='title="admin/customers.go"'}

The generator takes the record title from a `name` column, then a `title` column, and `--record-title-attribute` names another. The form leaves out the key and the `created_at`, `updated_at`, `deleted_at`, `email_verified_at` and `remember_token` columns, and the list hides the timestamps until a user shows them. A field is `Required()` when an insert needs its value: the model's field is neither a pointer nor tagged `db:",default"`, or the column is `NOT NULL` with no default. A toggle that the model requires starts off, and a list or a map may stay empty.

Table metadata supplies three details.

- A declared `varchar(n)` or `char(n)` length gives a text input `MaxLength(n)`. PostgreSQL reports these as `character varying(n)` and `character(n)`. SQLite's `varchar` supplies no length.
- A unique index on one column, other than the primary key, gives the field `Unique()`.
- A `text`, `mediumtext` or `longtext` column gets a textarea and stays off the list.

| Model field | Form | List |
|---|---|---|
| `string` | Text input, `Email()` for an `email` column, textarea for long text | Searchable and sortable, except for long text |
| `string` of a `time` column | Time picker | Sortable |
| `bool` | Toggle | Boolean icon and ternary filter |
| `*bool` | Select with `Boolean()` | Boolean icon |
| `time.Time` | Date-time picker | Sortable date and time |
| `date.Date` | Date picker | Sortable date |
| Integer, float or `numeric.Decimal` | Text input | Sortable number, with two decimals for a float or a decimal |
| Enum | Select | Labelled badges and select filter |
| `db.JSON` of a list of an enum | Checkbox list up to six values, multiple select above six | Omitted |
| `db.JSON[[]string]` | Tags input | Badges |
| `db.JSON[map[string]string]` or `db.JSON[[][2]string]` | Key-value field | Omitted |
| `db.JSON[map[string]any]` named `body`, `content`, `description`, `intro`, `summary` or `bio` | Rich editor | Omitted |
| Foreign key of a `model:"belongs_to"` field | Searchable select over the related model's `name` or `title` | Relationship filter |

A pointer field takes its base type's row unless it has one of its own. A foreign key whose related model has neither a `name` nor a `title` gets a text input and a sortable column. An enum is a string type of the `models` package with exported constants, such as `type Newsletter string`. Its `Label` method words the options, and an enum without one reads as the names of its constants.

For `Customer.Addresses`, write a [repeater](../../forms/repeater.md) with the fields of `Address`. The command also leaves out a `password` column, whose field would store what the user types rather than its hash, and a field that the model keeps out of JSON with `json:"-"`, since the panel's values travel as JSON. For another JSON shape, choose a field that edits the stored value.

## Register and open the resource

Add the line that the report printed to your panel, beside its renderer and its other settings.

::include[../../../go/examples/shop/docs/resources/create-a-resource/admin/panel.go#resources/create-a-resource/4]{meta='title="admin/panel.go"'}

Start the application and open `/admin/customers`. If it doesn't start, read the problems that the panel's `Register` joins, such as a slug that isn't in kebab case or one that another resource takes, and match them in the [registration errors](../reference/boot-errors.md). A relation manager needs a resource of its related model in the panel, so register the orders too.

## Choose generation scope

For categories with short forms, generate a [simple resource](simple-resources.md).

```shell
laravel make:halogen-resource Category --simple
```

To cover every model that lacks a resource, run the command across the `models` package.

```shell
laravel make:halogen-resource --all --generate
```

`--all` skips a struct without an `ID` field, and a model whose resource function, `Categories` for `Category`, the panel's package declares already. With `--all`, leave out the model and `--record-title-attribute`. The command refuses to run with neither a model nor `--all`:

```text
name the model, such as make:halogen-resource Post, or pass --all
```

| Flag | Effect |
|---|---|
| `--generate`, `-G` | Fill the form, the list and its filters from the model and its table, and write the relation managers |
| `--record-title-attribute email` | Title each record by its email address |
| `--view` | Authorize the View page with a `View` ability of its own, rather than with `Update` |
| `--simple` | Create and edit in the list's modals |
| `--all` | Write a resource for each model that has none |
| `--dir shop` | Write into the `shop` package's directory instead of `admin` |

## Review generated checks

`admin/customers_test.go` holds `TestCustomersPassTheSmokeTest`, which lists, creates, edits and deletes customers as a user whom the policy allows everything, and `TestCustomersKeepTheirSchema`, which compares the schema with a snapshot. They create records with `factories.User` and `factories.Customer`, and the report warns about a factory that `database/factories` lacks. Follow [Smoke-test every resource](../testing/smoke-tests.md) to write one.

```shell
go test ./admin -run TestCustomers
```

The first run writes `admin/testdata/snapshots/customers.user.json` and fails, so that you read it. Review the snapshot, run the command again, and commit it with the resource once the fields and rules match your application.

## Troubleshooting

### Unreachable model

```text
the models package declares no Customer struct
```

Declare the model as an exported struct in the `models` directory at your application's root. The generator reads no other package.

### Existing output

```text
a resource is at `admin/customers.go` already
```

The generator never writes over a file. Review your edits in the named file, then move it aside before you run the command again. It keeps an existing test file, and the report says so.

### Fields without lengths or unique checks

With `--generate`, the command stops before it writes a file when the table, or a relation's, has no columns:

```text
the database has no customers table: run the migrations first
```

Check `DATABASE_URL` and run the migrations, then generate again. On SQLite, add `MaxLength` to the text inputs yourself, since its columns report no length.

### Unsupported column

```text
The stock_levels column of Product is left out: the generator writes no field for JSON of the type [2]int, so add one by hand.
```

Add a field that accepts the column's type. For Shop's stock levels, use a [slider](../../forms/slider.md) with two thumbs.

## See also

- Reference: [Console commands](../reference/commands.md#makehalogen-resource)
- How-to: [Customize the generators](../../extending/generators.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
