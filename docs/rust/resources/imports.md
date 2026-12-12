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

Define the writable [form fields](../forms/index.md) first. [The life of a write](../concepts/writes.md) explains the mutations, hooks and events that each row goes through.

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

The dialog's drop zone takes one CSV file or Excel workbook, dropped or chosen. Before a file is chosen, the dialog lists the columns that the file should hold: each label, whether it is required and its example. Once a file is chosen, the dialog matches its headers against the columns' names, labels and guesses, ignoring case, and the user can change each match or download an example CSV file. The browser reads a CSV file's headers itself; the server reads a workbook's. The row limit in the dialog follows the number format of the panel's locale.

The resource's routes are `POST /admin/customers/imports`, `GET /admin/customers/imports/example` and `GET /admin/customers/imports/{import}/failures`. The notification that ends the import links the failed rows when there are some.

`make:halogen-importer Customer` derives the columns from the writable fields, leaving out entries, hidden fields and passwords.

## Decode cells

| Column option | Effect |
|---|---|
| `relationship(key, title)` | Resolves a related record that the user can reach. |
| `fallback` | Supplies a related title when the lookup fails. |
| `cast_with` | Transforms the cell's text; `None` makes it blank. |
| `separator` | Splits a list on another text than a comma. |
| `ignore_blank_state()` | Keeps the existing value for a blank cell. |
| `guess` | Adds headers that the column matches. |
| `required_mapping()` | Requires a matched header. |
| `sensitive()` | Leaves the cell out of the failures file. |
| `example`, `label` | Supply the example text and the dialog's wording. |

Boolean text accepts `true` or `1`, and numbers take numeric text. A blank cell holds no value. Require the mappings of the fields that a create needs. A related lookup that fails without a usable fallback fails the row.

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

The resolution looks the cast and dehydrated value up within the resource's scope. Without `update_only()`, an unmatched row creates a record. `fill_on_create` supplies trusted values for a create. `header_offset(2)` skips two nonblank rows above the headers.

## Bound file parsing

The file's bytes tell CSV from XLSX. A CSV file's delimiter is a comma, a semicolon, a tab or a bar, its UTF-8 or UTF-16 byte order mark is recognized, and text that isn't valid UTF-8 reads as Windows-1252. A workbook gives its first sheet, with each formula's cached result and dates as ISO text, and needs the `xlsx` feature.

| Limit | Default |
|---|---|
| File bytes | 20 MiB, set by `max_bytes`. |
| Rows | 10,000, set by `max_rows`. |
| Columns | 200. |
| Cell bytes | 32 KiB. |
| Unpacked workbook bytes | Ten times the file's limit. |

An unreadable file, a reached limit, headers without rows and a missing required mapping answer `422` before any row is written.

## Process rows durably

Each row validates its fields and the resource's rules, and checks the create or the update. An update resolves its record within the user's and the tenant's scope and respects a form lock. A create takes the tenant's ownership. The resource's mutations, replaced writes, hooks and events run, and an action's replaced writes don't. Extra inputs take their serde defaults.

A durable workflow that the resource macro generates writes the rows in chunks of 100 by default, ten chunks to a batch. A row's receipt in the `imported_rows` table commits with its write, so a job that runs again skips the rows it wrote. A failed row keeps its reason while the other rows go on.

One import per user and resource runs at a time. The import shows among the user's queued runs, with a bar that its chunks fill as they finish, and the user can cancel it there. A cancelled run stops before its next chunk and keeps the rows it wrote; `workflow:retry` resumes a failed run.

An import needs:

- [queue workers](../deployment/workers.md), and the job batch tables that `laravel::queue::tables!()` declares;
- the panel's database notifications, which `halogen:install --notifications` sets up;
- the workflow tables and the `imported_rows` table, whose migrations `halogen:install --imports` writes.

`halogen:doctor` reports a missing `imported_rows` table on each importing model's connection, and a missing workflow table when the default workflow store keeps its runs in the database.

## Authorize and validate configuration

An optional `import(user)` ability decides who may import. Without it, an import that creates needs `create`, and an update-only import needs `view_any`. The jobs and the downloads check again, and each row checks its own create or update.

The boot needs the panel's database notifications and at least one column. It refuses a column named twice or that the form doesn't write, an invalid value for a create, a fallback on an ordinary column, a resolution by a column that the import doesn't read, and update-only mode without a resolution.

## Import related rows

A relation manager's `fn import` imports into its owner's related records:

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

The manager's header shows Import to the users whom the related resource's policy lets import. Each row is written as the manager's form writes it, with the owner's key filled in, and `resolve_record` finds a record among the owner's related records alone. The routes sit under the manager's path, as `POST /admin/customers/{key}/relations/orders/imports`, with `imports/example` and `imports/{import}/failures` beside it. Each job binds the manager to its owner record again, as the owner's edit page does, so a user who has lost access to the owner writes no more rows.

## Collect import options

Typed, validated input adds options to the dialog:

```rust,ignore {title="src/admin/resources/customers.rs"}
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .options::<CustomerImportOptions>()
}
```

## Verify outcomes

`import::<R>(file, mapping)` sends the dialog's request to the resource's route, and a relation manager's `import(file, mapping)` to the manager's. [The import assertions](../testing/exports-and-imports.md) cover valid rows, validation failures, denied updates and the failures file.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run workers, scheduling and pruning](../deployment/workers.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
