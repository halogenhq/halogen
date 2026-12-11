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

Create customers or update product prices from a spreadsheet through the resource's validation and write path.

Before you start: configure the resource's [form](create-and-edit-pages.md). Import columns can write only its writable fields.

## Add an import

Declare columns in `import`. Resolve customers by email to update matching records and create the rest:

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

**Import** opens a file-and-mapping dialog. Headers match column labels, names and `guess` values without case sensitivity. Users can choose different mappings. CSV headers are previewed in the browser; workbook headers are matched on the server. **Download example CSV** provides labelled columns with example values.

The file runs on the queue. A completion notification includes a failure CSV when rows fail.

`laravel make:halogen-importer Customer` generates columns from writable form fields. It uses relationship import columns for relationship selects and marks required mappings. Entries, hidden fields and passwords are excluded.

## Shape how each column reads its cells

Import values use the form's text decoding: booleans accept `true` or `1`, numbers accept numeric text, lists split on commas, and blank cells represent no value.

| API | Effect |
|---|---|
| `ImportColumn::new(Customer::email)` | Write through the field and its validation |
| `relationship(Product::category_id, Category::name)` | Resolve an accessible related record by name |
| `fallback("Accessories")` | Use that related name if a relationship lookup fails |
| `cast(\|cell\| ..)` | Transform cell text; `None` makes it blank |
| `separator("\|")` | Change list splitting |
| `ignore_blank_state()` | Preserve an existing value for a blank cell |
| `guess(["E-mail"])` | Accept additional header names |
| `required_mapping()` | Require a header mapping |
| `sensitive()` | Omit the value from failed-row output |
| `example` | Provide an example-file value |
| `label` | Set the dialog label instead of using the form label |

Require mappings for fields needed on create unless the import only updates. An unresolved relationship without a usable fallback fails its row.

## Update existing records only

Combine `resolve_record` with `update_only()` to reject rows without a match. This supplier import resolves products by SKU and normalizes price text:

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
                    .cast_using(|cell| Some(cell.replace('.', "").replace(',', "."))),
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

`resolve_record` uses the value after column casting and field dehydration, inside the resource scope. Without `update_only`, an unmatched row creates a record. `fill_on_create(Product::status, ProductStatus::Draft)` supplies values only during creation.

`header_offset(2)` skips two nonblank rows before reading the header.

## How a file is read

The request reads and checks the file before dispatching row writes. File bytes identify workbook input.

CSV delimiter detection chooses among comma, semicolon, tab and bar. A byte order mark selects UTF-8 or UTF-16; otherwise valid UTF-8 is used, with Windows-1252 as the fallback. XLSX uses its first sheet, reads dates as `2026-12-07`, and takes cached formula results. It requires the default-enabled `xlsx` feature.

| Limit | Default | Option |
|---|---|---|
| File size | 20 MiB | `max_bytes` |
| Rows | 10,000 | `max_rows` |
| Columns | 200 | Fixed |
| Cell size | 32 KiB | Fixed |
| Unpacked workbook | Ten times the file size | Fixed |

Exceeding a limit returns `422` before writing. Unsupported files, headers without data rows and missing required mappings are also refused.

## How each row is written

Rows pass through field validation and resource rules. Each create or update requires its policy ability. Updates resolve within the [scope](scoping.md) and tenant and respect form locks; creates receive the request's tenant ownership. Unique checks follow the resource's tenant boundary.

The write runs resource [hooks](lifecycle-hooks.md), data mutations and events. A [replacement write](replacing-writes.md) applies at resource level; action-specific replacements don't apply. Imports don't supply [extra inputs](../forms/extra-inputs.md), so hooks receive their serde defaults.

A failed row records its reason without stopping other valid rows.

## How the import runs

The macro generates a durable [workflow](https://laravel.com/rust/docs/0.x/workflows), such as `CustomerResourceImport`. Jobs process `chunk_size` rows, 100 by default, in batches of ten chunks. Each retains the initiating panel and tenant and repeats access checks.

The workflow resumes pending work after interruption. Each successful row is recorded in `imported_rows` in the same transaction as its write. Repeated jobs skip completed rows.

A user can run one import per resource at a time. `laravel workflow:cancel {id}` stops further work while keeping committed rows. Failed runs retain their inputs and row receipts until pruning; `laravel workflow:retry {id}` resumes from the failed step.

Configure a [queue worker](../production/workers.md), [database notifications](../notifications/database.md), workflow tables and `imported_rows`. Installation provides the migrations for panels with imports, and `halogen:doctor` reports missing tables.

## Choose who may import

The optional `import(user)` method decides access. Otherwise creation imports use `create` and update-only imports use `view_any`. Denied users don't see **Import**.

The check repeats at start, in jobs, and for example and failure downloads. Row-specific create or update authorization still applies.

## What the boot checks

Imports require database notifications and at least one column. Boot rejects duplicate columns, nonwritable columns or create defaults, relationship fallbacks on ordinary columns, resolution by an unimported column, and `update_only()` without a resolver.

## Import into a related list

A manager import writes records related to its owner:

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

See [Manage related records](relation-managers.md) for that boundary.

## Ask for options in the dialog

Add typed, validated fields using an input struct:

```rust,ignore {title="src/admin/resources/customers.rs"}
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
```

## Follow an import

The dialog displays expected columns before file selection, and a progress toast follows the run. Import history records the requesting user, timestamps, written and failed row counts, outcome and file.

## Test the import

Use `import::<CustomerResource>(file, mapping)` with `ImportMapping`. [Test exports and imports](../testing/exports-and-imports.md) shows assertions for per-row outcomes.

## See also

- How-to: [Export records](exports.md)
- How-to: [Validate input](../forms/validation.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
