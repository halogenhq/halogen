---
title: Import records
description: Import mapped spreadsheet columns through resource validation, scoped upserts and resumable queued workflows.
type: how-to
related:
  - resources/exports
  - forms/validation
  - testing/exports-and-imports
  - deployment/workers
prerequisites:
  - resources
filament: Import action
roadmap: [P17]
---

Create or update records from spreadsheet rows through the resource's validation, policy and write pipeline.

Define the writable [form fields](../forms/index.md) first. [The life of a write](../concepts/writes.md) explains the mutations, hooks and events used for each row.

## Declare mapped columns

This customer import resolves by email, updating existing records and creating unmatched ones:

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

The dialog matches headers against names, labels and guesses without case sensitivity. Users can change mapping and download example CSV content. The browser previews CSV headers; the server reads workbook headers.

The plural resource routes are `POST /admin/customers/imports`, `GET /admin/customers/imports/example` and `/admin/customers/imports/{import}/failures`. The completion notification links failed rows when present.

`make:halogen-importer Customer` derives columns from writable fields, leaving entries, hidden fields and passwords out.

## Decode cells

| Column option | Effect |
|---|---|
| `relationship(key, title)` | Resolves an accessible related record. |
| `fallback` | Supplies a related title when lookup fails. |
| `cast_with` | Transforms cell text; `None` makes it blank. |
| `separator` | Changes list splitting from commas. |
| `ignore_blank_state()` | Keeps an existing value for blank cells. |
| `guess` | Adds accepted headers. |
| `required_mapping()` | Requires a mapped header. |
| `sensitive()` | Excludes the cell from failure files. |
| `example`, `label` | Supplies example text and dialog wording. |

Boolean text accepts `true` or `1`; numbers use numeric text. Blank cells contain no value. Require mappings for fields needed on Create. Failed related lookups without a usable fallback fail the row.

## Update matching records only

Resolve by an imported column and refuse unmatched rows with `update_only()`:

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

Resolution uses the cast and dehydrated value within the resource scope. Without update-only mode, unmatched rows create records. `fill_on_create` supplies trusted creation defaults. `header_offset(2)` skips two nonblank rows before headers.

## Bound file parsing

File bytes determine CSV or XLSX. CSV detects comma, semicolon, tab or bar delimiters, recognizes UTF-8/UTF-16 byte order marks and falls back to Windows-1252 for invalid UTF-8. XLSX reads the first sheet and cached formula results, with dates as ISO text; it requires the `xlsx` feature.

| Limit | Default |
|---|---|
| File bytes | 20 MiB, set by `max_bytes`. |
| Rows | 10,000, set by `max_rows`. |
| Columns | 200. |
| Cell bytes | 32 KiB. |
| Unpacked workbook bytes | Ten times the file limit. |

Invalid files, exceeded limits, headers without data and missing required mappings return `422` before dispatching writes.

## Process rows durably

Each row validates fields and resource rules and checks create/update access. Updates resolve within user and tenant scopes and respect form locks. Creates receive tenant ownership. Resource mutations, replacements, hooks and events run; action-specific replacements don't. Extra inputs use serde defaults.

The generated durable workflow processes 100-row chunks by default, in batches of ten chunks. Each successful row's receipt commits with its write; retried jobs skip completed rows. Failed rows retain reasons while other valid rows continue.

Only one import per user/resource runs at a time. Workflow cancellation stops further work and retains committed rows; retry resumes failed work. Configure workers, database notifications, workflow tables and `imported_rows`; the doctor reports missing tables.

## Authorize and validate configuration

An optional `import(user)` ability controls entry. Otherwise creation imports use `create` and update-only imports use `view_any`. Jobs and downloads repeat checks, and each row still checks its own operation.

Boot requires notifications and nonempty columns. It rejects duplicate/nonwritable columns, invalid creation defaults, fallback on ordinary columns, a resolver not imported and update-only mode without resolution.

## Import related rows

A manager import keeps its owner context:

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

Related policy and scope still apply.

## Collect import options

Typed validated input adds options to the dialog:

```rust,ignore {title="src/admin/resources/customers.rs"}
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
```

## Verify outcomes

`import::<R>(file, mapping)` exercises the same endpoint. [Import assertions](../testing/exports-and-imports.md) cover valid rows, validation failures, denied updates and failure output. History records the requester, progress, counts, outcome and input file.


## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
