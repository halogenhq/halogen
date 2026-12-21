---
title: Import records
description: Import mapped spreadsheet columns and typed options through resource validation, scoped upserts and resumable queued workflows.
type: how-to
related:
  - resources/exports
  - forms/validation
  - testing/exports-and-imports
  - deployment/workers
prerequisites:
  - resources
filament: Import action
---

Import a CSV file or a workbook through the resource's [form](../../forms/index.md). Each row goes through the same [write checks](../concepts/writes.md) as a submission in the panel.

## Declare mapped columns

Match customers by email with `resolve_record(Customer::email)`. Require mappings for name, email and country. Keep existing phone numbers when a cell is blank, and leave phone values out of failure reports.

::include[../../../rust/examples/shop/src/admin/resources/customers.rs#resources/imports/1]{meta='title="src/admin/resources/customers.rs"'}

Before the upload, the dialog shows the column labels, the required mappings and examples. Users can download an example CSV or choose one file. The browser reads a CSV file's headers, and the server reads a workbook's.

Matching ignores case and checks names, labels and guesses such as **E-mail**. Users can correct each match. The row limit is shown in the panel's locale.

| Request | Purpose |
|---|---|
| `POST /admin/customers/imports` | Starts the import |
| `GET /admin/customers/imports/example` | Downloads the example |
| `GET /admin/customers/imports/{import}/failures` | Downloads the failed rows from the completion notification |
| `POST /admin/customers/imports/retry/{import}` | Resumes a run that failed, for the user who started it |

`make:halogen-importer Customer` generates a starting method. It reads the writable fields and skips entries, hidden fields and passwords.

## Decode cells

| Option | Effect |
|---|---|
| `relationship(key, title)` | Finds an accessible related record by its title |
| `fallback` | Tries a substitute related title |
| `related_value(name)` | Writes the [related value](../../extending/custom-components.md#copy-and-import-the-value) of the field `name`, which reads its own cell |
| `cast_with` | Converts the text, or returns `None` for a blank |
| `cast_with_options` | Converts the text with the [options](#collect-import-options) that the user chose |
| `separator` | Changes the comma that splits list values |
| `ignore_blank_state()` | Keeps the stored value for a blank |
| `guess` | Recognizes other headers |
| `required_mapping()` | Requires a header to match |
| `sensitive()` | Leaves the cell out of the failure output |
| `example`, `label` | Supply sample text and a display name |

A mapped header can still have blank cells, so require values through field rules. Numbers are numeric text, and a true value is `true` or `1`. A relationship that doesn't resolve and has no usable fallback fails the row.

## Update matching records only

A supplier's price list changes existing products and adds none. This import matches SKUs, converts `1.299,50` to `1299.50` and accepts **Available** or **Qty** for stock.

::include[../../../rust/examples/shop/docs/resources-data/src/imports.rs#resources/imports/2]{meta='title="src/admin/resources/products.rs"'}

`header_offset(2)` skips two nonblank rows before the headers. Halogen looks up the converted, dehydrated key inside the resource's scope. With `update_only()`, a row that matches nothing fails, and without it the row creates a record. Supply trusted values for created records with `fill_on_create`.

## Collect import options

`ImportAction::options` adds fields to the dialog, under the file's columns. Derive `halogen::Input` on a struct, and bind each field to one of its keys, as an [action's modal](../../actions/modals.md) does. After a trade fair, the team gives every customer that the file adds one discount.

::include[../../../rust/examples/shop/docs/resources-data/src/imports.rs#resources/imports/4]{meta='title="src/admin/resources/customers.rs"'}

`fill_on_create_with` writes what its closure reads of the options when a row creates a record. Its column can also be a key of the form's [extra input](../../forms/field-basics.md#extra-inputs), which the write's hooks receive, such as whether to send a welcome email. `cast_with_options` reads the options as it converts a cell, such as the order that a partner writes its dates in.

The fields' rules, conditions and abilities apply as in a modal. The request sends the values as `options`, a JSON object as text beside the file, and an invalid one is a `422` under its field's name, such as `options.discount`, before any row is written. Each job reads the valid options, and a run that is tried again keeps them.

## Bound file parsing

Halogen detects the format from the bytes. CSV takes commas, semicolons, tabs and vertical bars as separators. It recognizes UTF-8 and UTF-16 byte order marks, and reads invalid UTF-8 as Windows-1252.

The `xlsx` feature reads the first sheet, with cached formula results and ISO dates.

| Limit | Default |
|---|---|
| `max_bytes` | 20 MiB |
| `max_rows` | 10,000 |
| Columns | 200 |
| Cell | 32 KiB |
| Unpacked workbook | Ten times the file limit |

The start's request may hold the panel's largest `max_bytes` and a mebibyte for its mapping and options, and a larger one is a `413`. An unreadable file, an exceeded limit, a missing required mapping or headers with no data return `422` before any write.

## Process rows durably

Run [queue workers](../deployment/workers.md) and install the batch tables from `laravel::queue::tables!()`. `halogen:install --notifications` installs the database notifications, and `halogen:install --imports` the workflow and receipt migrations.

The workflow groups 100 rows per chunk and ten chunks per batch by default. Each row that succeeds commits its `imported_rows` receipt with its write, so a retry skips the rows already committed. A failed row keeps its reason while the other rows continue.

Users can follow or cancel one active run per resource. Cancelling stops before the next chunk and keeps the writes already made. When a run fails, its user is told **Import stopped** and can [try it again](../deployment/workers.md#resume-a-stopped-import) from the notification or their queued runs. The [activity log](activity-log.md) keeps how each run ended, with the rows written and refused. `halogen:doctor` checks the receipt tables on importing connections, and the workflow tables for the database workflow store.

Laravel Rust registers the import's workflow under the path of the `CustomerResourceImport` type that `#[halogen::resource]` generates beside `CustomerResource`, such as `app::admin::resources::customers::CustomerResourceImport`. A run in flight finds its workflow by that name, as the framework's [workflow names](https://laravel.com/rust/docs/0.x/workflows#defining-workflows) describe, so moving or renaming an importing resource orphans its imports in flight. Before you deploy such a move, let them finish, or list them with `workflow:list --name=<path>` and cancel them with `workflow:cancel --name=<path>`.

## Authorize and validate configuration

The optional `import(user)` ability controls access. Without it, Halogen checks `create`, or `view_any` for an update-only import. The start asks before it reads the file and counts each user's five starts a minute there, so a refused user uploads nothing. Jobs and downloads check again.

Each row checks Create or Update and validates the field and resource rules. Updates respect the scope, the tenant and form locks, and creates receive the tenant's ownership. Mutations, the resource's replacements, hooks and events apply, while an action's own replacements don't. Extra input takes serde's defaults, unless the import fills it.

The boot requires database notifications and distinct writable columns. It refuses a value for created records that the form has no field for, a fallback on a plain column, a resolution key without a mapping, update-only mode without a key, and a closure that reads another input than the one that `options` collects.

## Import related rows

A customer's [orders manager](relation-managers.md) takes an `import` beside its form and its table. Map every value that the form requires, or fill it with a trusted one.

::include[../../../rust/examples/shop/docs/resources-data/src/imports.rs#resources/imports/3]{meta='title="src/admin/relation_managers/orders.rs"'}

The related policy controls the header action. The manager supplies the customer's key and limits lookups to that customer's orders. Each job resolves the customer again before it writes.

The import posts to `POST /admin/customers/{key}/relations/orders/imports`, and the example, failure and retry routes share that prefix.

## Verify outcomes

Send `import::<R>(file, mapping)` for a resource, or `import(file, mapping)` on a manager, where `ImportMapping::options` chooses the options. Check the rows that succeed, field errors, refused updates and the failure file, and confirm that sensitive cells stay out of the download.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run workers, scheduling and pruning](../deployment/workers.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
