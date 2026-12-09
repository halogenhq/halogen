---
title: Import records
description: Write records from a CSV file or an Excel workbook through the resource's form and policy, with header mapping, per-row failures and resumable runs.
type: how-to
related:
  - resources/exports
  - forms/validation
  - testing/exports-and-imports
  - production/workers
prerequisites:
  - resources
filament: Import action
roadmap: [P17]
---

Bring the shop's customers in from a spreadsheet, or update the products' prices and stock from a supplier's price list, with every row validated and authorized as if it were typed into the form.

Before you start: each row goes through the resource's [form](create-and-edit-pages.md), so the import writes only what the form writes.

## Add an import

`fn import` lists the columns the import writes. A shop moving from another platform imports its customer list, matched by email so a second import updates rather than duplicates:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
        action
            .columns([
                ImportColumn::new(Customer::name)
                    .required_mapping()
                    .example("Olivia Martin"),
                ImportColumn::new(Customer::email)
                    .required_mapping()
                    .guess(["E-mail", "Email address"])
                    .example("olivia@example.com"),
                ImportColumn::new(Customer::phone).sensitive().ignore_blank_state(),
                ImportColumn::new(Customer::country).required_mapping().example("Canada"),
            ])
            .resolve_record(Customer::email)
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

The list's header shows **Import**. Its dialog takes a CSV file or an Excel workbook and maps the file's headers to the import's columns: each column reads the header the user picks for it, or else the one that matches its label, its name or one of its `guess`es, ignoring case. The dialog reads a CSV file's header row in the browser and offers its headers with the matching one already picked; a workbook's headers are matched on the server. **Download example CSV** gives a file with the columns' labels and their examples.

The import starts at once and runs on the queue. A notification tells the user how it went once the last row is written, with a link to a CSV of the rows that failed and why.

`laravel make:halogen-importer Customer` writes an `fn import` with a column for each of the form's fields: `required_mapping()` where the model requires the column, `ImportColumn::relationship` for a relationship select, and no column for entries, hidden fields or passwords.

## Shape how each column reads its cells

A cell becomes the value its field would receive from the form, read the way a query string's text is: `"true"` or `"1"` for a boolean, `"5"` for a number, a list's items separated by commas, and a blank cell as no value.

| `ImportColumn` | Does |
|---|---|
| `new(Customer::email)` | Writes the column through its form field, which validates it |
| `relationship(Product::category_id, Category::name)` | Writes the key of the related record whose name is the cell, among those within the related resource's scope; a cell that matches none fails its row |
| `.fallback("Accessories")` | Takes the related record named so when a relationship column's cell matches none |
| `.cast(\|cell\| ..)` | Rewrites the cell's text first; `None` leaves it blank |
| `.separator("\|")` | Splits a list column's cell at another separator than a comma |
| `.ignore_blank_state()` | Keeps the record's value when the cell is blank, rather than clearing it |
| `.guess(["E-mail"])` | Maps more headers to the column |
| `.required_mapping()` | Refuses a file that maps no header to the column |
| `.sensitive()` | Keeps the column's cells out of the file of failed rows |
| `.example("..")` | The column's cell in the example file |
| `.label(..)` | The column's name in the dialog, the form field's label unless set |

A column the form requires on create needs `required_mapping()`, unless the import only updates.

## Update existing records only

`update_only()` with `resolve_record` updates the records it finds and creates none, so a row that finds no record fails. The supplier's price list writes the prices and the stock of the products the shop already sells, found by SKU, with prices written European style:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    /// The supplier's price list, which writes `1.299,50` for 1,299.50.
    fn import(action: ImportAction<Product>) -> ImportAction<Product> {
        action
            .columns([
                ImportColumn::new(Product::sku)
                    .label("SKU")
                    .required_mapping()
                    .guess(["Item number"]),
                ImportColumn::new(Product::price)
                    .cast(|cell| Some(cell.replace('.', "").replace(',', "."))),
                ImportColumn::new(Product::stock)
                    .guess(["Available", "Qty"])
                    .ignore_blank_state(),
            ])
            .resolve_record(Product::sku)
            .update_only()
            .header_offset(2)
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::sku).required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            TextInput::new(Product::stock).min_value(0),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

`header_offset(2)` skips the two rows above the header, the supplier's name and the list's date; blank rows don't count.

`resolve_record(column)` makes the import an upsert: a row updates the record whose column holds the value the row's field writes, after its `cast`, among those of the resource's scope, and creates one when none does. `fill_on_create(Product::status, ProductStatus::Draft)` writes a value to the records that an import creates, and to no others.

## How a file is read

The panel reads the whole file during the request, and tells a workbook from a CSV file by its bytes rather than its name:

- A CSV file's cells are separated by whichever of commas, semicolons, tabs and bars its header holds most. It is read as UTF-8 or UTF-16 when a byte order mark says so, otherwise as UTF-8 when it reads as UTF-8, and as Windows-1252 when it doesn't, as Excel saves a CSV file on Windows.
- An Excel workbook, `.xlsx`, is read from its first sheet: a date as `2026-12-07`, a whole number without a trailing `.0`, and a formula as its last result. It needs the `xlsx` Cargo feature, on by default.

A file is refused with a `422`, before any row is written, at the first limit it reaches:

| Limit | Default | Set with |
|---|---|---|
| Size | 20 MiB | `max_bytes(n)` |
| Rows | 10,000 | `max_rows(n)` |
| Columns | 200 | |
| One cell | 32 KiB | |
| A workbook unpacked | 10 times its size | |

A file that is neither CSV nor a workbook, one with no row under its header, and one that maps no header to a column with `required_mapping()` are refused the same way.

## How each row is written

Each row goes through the resource's form, as a save from the create or edit page does:

- the form's rules validate it, a `unique` rule within the tenant's records for a tenant-owned resource;
- the policy's `create` or `update` authorizes it;
- it updates only records within the resource's [scope](scoping.md) and the tenant, and fails on a record whose form is locked;
- it creates its records under the request's tenant;
- it runs the [hooks](lifecycle-hooks.md), the changes to the form's data and the write events, and writes through the resource's [replaced write](replacing-writes.md) where there is one, never through an action's;
- it carries no [extra inputs](../forms/extra-inputs.md), so the hooks that take them receive each at its `#[serde(default)]`.

A row that fails lands in the file of failures with its reason, and the other rows are written.

## How the import runs

The import runs on a durable [workflow](https://laravel.com/rust/docs/0.x/workflows.md), `CustomerResourceImport`, which the resource generates beside itself. It writes the rows in chunks of `chunk_size` rows, 100 by default, a job for each chunk, in queue batches of ten chunks. Each job runs under the panel and the tenant of the request that started the import, and checks the panel's access and the policy again before it writes.

The run survives a worker that stops halfway: its next advance goes on from the pending batch, and a chunk whose job stopped runs again, skipping the rows it wrote. Each row is recorded with its write, in the same transaction, in the `imported_rows` table, so a row is written once however often its chunk runs.

- A user runs one import into a resource at a time; a second file is refused until the first has finished.
- `laravel workflow:cancel {id}` stops an import; the rows written so far stay written.
- An import that failed, such as one whose user lost access halfway, keeps its file and its record of written rows until `halogen:prune` deletes them past the exports retention, so `laravel workflow:retry {id}` resumes it from the step that failed without writing a row twice.

The import needs a [queue worker](../production/workers.md), the panel's [database notifications](../notifications/database.md), the workflow tables and the `imported_rows` table. `halogen:install` writes the tables' migrations for a panel with an import, and `halogen:doctor` reports one that is missing.

## Choose who may import

The policy's optional `import(user)` decides, and without one, `create` does, or `view_any` for an import that is `update_only()`. For a user it refuses, the list leaves out **Import**. The panel asks again when the import starts, in every job, and for the file of failed rows and the example file. Each row still needs `create` or `update` on its own.

## What the boot checks

The panel doesn't boot when the resource has an import and the panel has no database notifications, or when the import:

- has no columns, or imports a column twice;
- writes a column, or a `fill_on_create` value, that no field of the form writes;
- gives a `fallback` to a column that isn't a relationship;
- resolves records by a column it doesn't import;
- is `update_only()` without `resolve_record`.

## Import into a related list

A [relation manager](relation-managers.md) declares `fn import` as a resource does: its rows become the owner's related records. The team loads a customer's past orders from their old account:

```rust,ignore {title="src/admin/relation_managers/orders.rs"}
#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number
)]
impl OrdersRelationManager {
    fn import(action: ImportAction<Order>) -> ImportAction<Order> {
        action.columns([
            ImportColumn::new(Order::number).required_mapping(),
            ImportColumn::new(Order::total).required_mapping(),
            ImportColumn::new(Order::placed_at).required_mapping(),
        ])
    }

    // ...
}
```

## Ask for options in the dialog

`options::<I>()` adds the fields of a struct that derives `halogen::Input` to the import's dialog, validated as an action's input is:

```rust,ignore {title="src/admin/resources/customers.rs"}
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
```

## Follow an import

The dialog shows the file's expected columns before a file is chosen, and a toast follows the import's progress. Each import is recorded with who ran it, when, how many rows it wrote and failed, how it ended and its file, and every user finds their own imports in their history.

## Test the import

`import::<CustomerResource>(file, mapping)` starts an import as the dialog does, with `ImportMapping` choosing the headers. [Test exports and imports](../testing/exports-and-imports.md) shows it, with the outcome of each row.

## See also

- How-to: [Export records](exports.md)
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
