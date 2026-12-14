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

Import a CSV file or workbook through the resource's [form](../forms/index.md). Each row goes through the same [write checks](../concepts/writes.md) as a panel submission.

## Declare mapped columns

Match customers by email with `resolve_record(Customer::email)`. Require mappings for name, email and country. Keep existing phone numbers when a cell is blank and omit phone values from failure reports.

::include[../../../rust/examples/shop/src/admin/resources/customers.rs#resources/imports/1]{meta='title="src/admin/resources/customers.rs"'}

The dialog shows column labels, required mappings and examples before upload. Users can download an example CSV or choose one file. The browser reads CSV headers. The server reads workbook headers.

Matching ignores case and checks names, labels and guesses such as **E-mail**. Users can correct each match. The row limit uses the panel locale.

| Request | Purpose |
|---|---|
| `POST /admin/customers/imports` | Start the import |
| `GET /admin/customers/imports/example` | Download the example |
| `GET /admin/customers/imports/{import}/failures` | Download failed rows from the completion notification |

Generate a starting method with `make:halogen-importer Customer`. It reads writable fields and skips entries, hidden fields and passwords.

## Decode cells

| Option | Effect |
|---|---|
| `relationship(key, title)` | Find an accessible related record by title |
| `fallback` | Try a substitute related title |
| `cast_with` | Convert text or return `None` for a blank |
| `separator` | Change the comma that splits list values |
| `ignore_blank_state()` | Preserve the stored value for a blank |
| `guess` | Recognize alternative headers |
| `required_mapping()` | Require a header match |
| `sensitive()` | Exclude the cell from failure output |
| `example`, `label` | Supply sample text and a display name |

A mapped header can still contain blank cells. Require values through field rules. Use numeric text for numbers and `true` or `1` for a true value. An unresolved relationship without a usable fallback fails the row.

## Update matching records only

A supplier price list should only change existing products. Match SKUs, convert `1.299,50` to `1299.50` and accept **Available** or **Qty** for stock.

::include[../../../rust/examples/shop/docs/resources-data/src/imports.rs#resources/imports/2]{meta='title="src/admin/resources/products.rs"'}

`header_offset(2)` skips two nonblank rows before the headers. Halogen looks up the converted, dehydrated key inside the resource scope. With `update_only()`, an unmatched row fails. Otherwise it creates a record. Supply trusted creation values with `fill_on_create`.

## Bound file parsing

Halogen detects the format from the bytes. CSV supports commas, semicolons, tabs and vertical bars. It recognizes UTF-8 and UTF-16 byte order marks and falls back to Windows-1252 for invalid UTF-8.

The `xlsx` feature reads the first sheet, using cached formula results and ISO dates.

| Limit | Default |
|---|---|
| `max_bytes` | 20 MiB |
| `max_rows` | 10,000 |
| Columns | 200 |
| Cell | 32 KiB |
| Unpacked workbook | Ten times the file limit |

An unreadable file, exceeded limit, missing required mapping or header with no data returns `422` before any write.

## Process rows durably

Run [queue workers](../deployment/workers.md) and install the batch tables from `laravel::queue::tables!()`. Use `halogen:install --notifications` for database notifications and `halogen:install --imports` for workflow and receipt migrations.

By default, the workflow groups 100 rows per chunk and ten chunks per batch. Each success commits its `imported_rows` receipt with the write. Retries skip committed rows. A failed row keeps its reason while other rows continue.

Users can follow or cancel one active run per resource. Cancellation stops before the next chunk and retains completed writes. Use `workflow:retry` for failed runs. `halogen:doctor` checks receipt tables on importing connections and workflow tables for the database workflow store.

## Authorize and validate configuration

The optional `import(user)` ability controls access. Otherwise Halogen checks `create`, or `view_any` for update-only imports. Jobs and downloads repeat the check.

Each row checks Create or Update and validates field and resource rules. Updates respect scope, tenant and form locks. Creates receive tenant ownership. Mutations, resource replacements, hooks and events apply. Action-specific replacements don't. Extra input uses serde defaults.

Boot requires database notifications and distinct writable columns. It rejects invalid creation values, a fallback on a plain column, an unmapped resolution key or update-only mode without one.

## Import related rows

Import `ImportAction` and `ImportColumn` from `halogen::import` in the customer's orders manager. Add number, total and placement time to its mapping. Keep a mapping or trusted value for the required shipping country too.

::include[../../../rust/examples/shop/samples/roadmap/resources/imports.rs#resources/imports/3]{meta='title="src/admin/relation_managers/orders.rs"'}

The related policy controls the header action. The manager supplies the customer key and limits lookups to that customer's orders. Each job resolves the customer again before writing.

Submit to `POST /admin/customers/{key}/relations/orders/imports`. The example and failure routes share that prefix.

## Collect import options

Use a typed `CustomerImportOptions` input for validated dialog settings. This method shows the email mapping alone. Keep the other required mappings when creating customers.

::include[../../../rust/examples/shop/samples/roadmap/resources/imports.rs#resources/imports/4]{meta='title="src/admin/resources/customers.rs"'}

## Verify outcomes

Send `import::<R>(file, mapping)` for a resource or `import(file, mapping)` on a manager. Check successful rows, field errors, denied updates and the failure file. Confirm that sensitive cells stay out of the download.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run workers, scheduling and pruning](../deployment/workers.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
