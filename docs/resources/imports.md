---
title: Import records
description: Import mapped spreadsheet columns through resource validation, scoped upserts and resumable queued workflows.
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

Create customers or update product prices from a spreadsheet, through the resource's validation and its write path.

Before you start: configure the resource's [form](create-and-edit-pages.md). Import columns can write only its writable fields.

## Add an import

Declare the columns in `import`. This import resolves customers by email, so it updates the customers it finds and creates the rest:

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

**Import** opens a dialog for the file and its mapping. Headers match the columns' labels, names and `guess` values, whatever their case, and the user can choose another mapping. The browser reads a CSV file's headers for the preview; the server matches a workbook's. **Download example CSV** gives a file of the columns' labels with their example values.

The dialog sends the file to `POST /admin/customers/imports`, and its example comes from `GET /admin/customers/imports/example`: the resource's `imports`, as its `exports` are. The file runs on the queue, and the notification that it finished links a CSV of the failed rows, at `/admin/customers/imports/{import}/failures`, when rows fail.

`laravel make:halogen-importer Customer` generates the columns from the form's writable fields. It uses relationship import columns for relationship selects and marks the required mappings. Entries, hidden fields and passwords are left out.

## Shape how each column reads its cells

Import values use the form's text decoding: booleans accept `true` or `1`, numbers accept numeric text, lists split on commas, and a blank cell holds no value.

| API | Effect |
|---|---|
| `ImportColumn::new(Customer::email)` | Write through the field and its validation |
| `relationship(Product::category_id, Category::name)` | Resolve an accessible related record by name |
| `fallback("Accessories")` | Use that related name when a relationship lookup fails |
| `cast_with(\|cell\| ..)` | Transform the cell's text; `None` makes it blank |
| `separator("\|")` | Change how lists split |
| `ignore_blank_state()` | Keep the existing value for a blank cell |
| `guess(["E-mail"])` | Accept more header names |
| `required_mapping()` | Require a header mapping |
| `sensitive()` | Leave the value out of the failed rows' file |
| `example` | Give the example file's value |
| `label` | Set the dialog's label in place of the form's |

Require mappings for the fields that a create needs, unless the import only updates. An unresolved relationship without a usable fallback fails its row.

## Update existing records only

Combine `resolve_record` with `update_only()` to refuse rows without a match. This supplier import resolves products by SKU and normalizes the price text:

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
                    .cast_with(|cell| Some(cell.replace('.', "").replace(',', "."))),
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

`resolve_record` uses the value after the column's cast and the field's dehydration, inside the resource's scope. Without `update_only`, an unmatched row creates a record. `fill_on_create(Product::status, ProductStatus::Draft)` supplies a value only when a row creates one.

`header_offset(2)` skips two nonblank rows before it reads the header.

## How a file is read

The request reads and checks the file before it dispatches any row's write. The file's bytes tell a workbook from a CSV file.

The CSV separator is detected among comma, semicolon, tab and bar. A byte order mark selects UTF-8 or UTF-16; otherwise valid UTF-8 is read as such, with Windows-1252 as the fallback. An XLSX workbook gives its first sheet, reads dates as `2026-12-07` and takes the formulas' cached results. It needs the `xlsx` feature, which is on by default.

| Limit | Default | Option |
|---|---|---|
| File size | 20 MiB | `max_bytes` |
| Rows | 10,000 | `max_rows` |
| Columns | 200 | Fixed |
| Cell size | 32 KiB | Fixed |
| Unpacked workbook | Ten times the file size | Fixed |

A file past a limit is a `422` before anything is written. So are an unsupported file, a header without data rows and a missing required mapping.

## How each row is written

Rows pass through the fields' validation and the resource's rules. Each create or update needs its policy ability. Updates resolve within the [scope](scoping.md) and the tenant and respect the form's locks; creates take the request's tenant ownership. Unique checks follow the resource's tenant boundary.

The write runs the resource's [hooks](lifecycle-hooks.md), data mutations and events. A [replaced write](replacing-writes.md) applies at the resource's level; an action's own replacement doesn't. Imports supply no [extra inputs](../forms/extra-inputs.md), so hooks receive their serde defaults.

A failed row records its reason and leaves the other valid rows to run.

## How the import runs

The macro generates a durable [workflow](https://laravel.com/rust/docs/0.x/workflows), such as `CustomerResourceImport`. Jobs process `chunk_size` rows, 100 by default, in batches of ten chunks. Each keeps the panel and the tenant that started it and checks access again.

The workflow resumes pending work after an interruption. Each successful row is recorded in `imported_rows` in the transaction of its write, so a repeated job skips the rows that it finished.

A user runs one import per resource at a time. `laravel workflow:cancel {id}` stops further work and keeps the committed rows. A failed run keeps its inputs and row receipts until pruning, and `laravel workflow:retry {id}` resumes it from the step that failed.

Configure a [queue worker](../production/workers.md), [database notifications](../notifications/database.md), the workflow tables and `imported_rows`. The install writes the migrations for a panel with imports, and `halogen:doctor` reports missing tables.

## Choose who may import

The policy's optional `import(user)` method decides who may import. Without it, an import that creates records takes `create`, and an update-only import `view_any`. A user who may not import sees no **Import**.

The check runs again when the import starts, in its jobs, and for the example and the failed rows' downloads. Each row's create or update authorization still applies.

## What the boot checks

Imports need database notifications and at least one column. The boot refuses duplicate columns, columns or create defaults that the form doesn't write, a relationship fallback on an ordinary column, resolution by a column that isn't imported, and `update_only()` without a resolver.

## Import into a related list

A relation manager's import writes records related to its owner:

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

[Manage related records](relation-managers.md) covers that boundary.

## Ask for options in the dialog

Add typed, validated fields to the dialog with an input struct:

```rust,ignore {title="src/admin/resources/customers.rs"}
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
```

## Follow an import

The dialog shows the expected columns before the user picks a file, and a progress toast follows the run. The import's history records the user who asked for it, its times, its written and failed row counts, its outcome and its file.

## Test the import

`import::<CustomerResource>(file, mapping)` with an `ImportMapping` sends the dialog's request to `/admin/customers/imports`. [Test exports and imports](../testing/exports-and-imports.md) shows the assertions on each row's outcome.

## See also

- How-to: [Export records](exports.md)
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
