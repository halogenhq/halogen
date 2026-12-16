---
title: Export records
description: Export matching or selected records with typed columns, CSV, workbook or your own file formats, scoped authorization and queued downloads.
type: how-to
related:
  - resources/imports
  - actions/built-in-actions
  - testing/exports-and-imports
  - deployment/workers
prerequisites:
  - resources
filament: Export action
roadmap: [P17]
---

Download the products that match a [list](list-page.md) or let users pick rows first. Exports keep the list's order and [access rules](../concepts/authorization.md) across CSV, Excel and custom formats.

## Offer an export

Return the supplied `ExportAction<Product>` unchanged to offer the product table's columns. This list includes category names, USD prices and stock counts.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/1]{meta='title="src/admin/resources/products.rs"'}

**Export** opens a dialog with the matching count and visible columns checked. Search, filters, tab and sort determine the rows. Table formatting carries through. Icons and display truncation stay on screen.

Generate the method with `make:halogen-exporter Product`. Add `--generate` for other non-secret model columns or `--xlsx` for a workbook.

## Select data and formatting

Define `ExportAction::columns` to give the file its own layout. This list displays only product names. Its export includes SKU, category, price, uppercase status, units sold and a description limited to 200 characters.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/2]{meta='title="src/admin/resources/products.rs"'}

| Method | Cell or header |
|---|---|
| `new` | Typed model value |
| `relationship` | Related value or joined values for a collection |
| `count`, `sum`, `avg` | Related aggregate |
| `state_with` | Value computed from the record |
| `format_with` | Formatted typed value, applied per item for lists |
| `label` | Header text or catalog key |
| `prefix`, `suffix`, `separator`, `limit` | Affixes for nonempty cells, list separator and length limit |

The file follows declaration order even if users check columns in another order. Inaccessible columns stay out. Use `without_default_selection()` to start with nothing checked.

Formula-like text gets a leading quote. Only use `without_formula_injection_protection()` for trusted values.

## Offer workbook output

CSV is the default. Put `Xlsx` first in `formats` to preselect a workbook and keep CSV available.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/3]{meta='title="src/admin/resources/products.rs"'}

Pass one format, an array of one type or a tuple of different types. Duplicates appear once. An empty choice list panics at boot.

The default `xlsx` feature supplies workbook support. Workbooks always queue because the archive must be complete before download. The writer uses bounded temporary storage and adds sheets as needed.

## Write a format of your own

For a warehouse that consumes JSON Lines, implement `ExportFormat`. The writer pairs selected column names with each row's cells and emits one JSON object per line.

::include[../../../rust/examples/shop/src/admin/exports/json_lines.rs#resources/exports/4]{meta='title="src/admin/exports/json_lines.rs"'}

`write` receives columns in file order and a stream of rows. Unformatted numbers remain numeric. Other cells arrive as text. Use `ExportedColumn::label` for localized headings and `is_protected` when writing spreadsheet cells.

Return a stream of bytes. A direct download sends each part as it arrives. A queued job writes it to disk. Return `false` from `is_streamed` for a format that requires the complete file.

Use a kebab-case ID or boot fails. Supply a label for formats other than CSV and XLSX. Export `JsonLines` from `crate::admin::exports` and offer it after CSV in the product resource.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/5]{meta='title="src/admin/resources/products.rs"'}

Plugins can supply a format type in the same tuple. Queued downloads use the format's content type. If the format has left the list, Halogen infers it from the extension.

## Bound large exports

CSV streams UTF-8 with a byte order mark in chunks of 500 records. `max_rows` defaults to 50,000 and `timeout` to five minutes.

Use `queued()` to queue every export. Nonstreaming formats require the queue too. Enable [database notifications](../notifications/database.md) for the download link or boot rejects those configurations. Above the streaming cap, Halogen queues the export when possible. Otherwise it asks the user to narrow the list.

A user's queued export of the same records, columns and format starts once in ten seconds, so a second click on **Export** queues nothing more. The queue saves ordered keys in files of 10,000. Each job restores the panel and tenant, checks access again and skips deleted or excluded records. Later additions stay out. Changed sort values can't duplicate a row. The final callback assembles the file and notifies the requester.

## Export selected records

Keep `export` on the resource and register `ExportBulkAction` beside `DeleteBulkAction` in the toolbar.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/6]{meta='title="src/admin/resources/products.rs"'}

The toolbar replaces the default header placement. A custom header can include `add_export()`. Boot rejects an unconfigured action, an unsupported placement or an export users can't reach.

Selections stay inside the list query. Selecting every match and unchecking a few rows excludes those rows from the file.

## Authorize every stage

Add `export` to the existing policy alongside `view_any`. Keep the other resource abilities. Here everyone can list customers and only admins can export them.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/7]{meta='title="src/models/customer.rs"'}

Without `export`, list access suffices. A denial hides the control. Starting the export, running each job and downloading the file all repeat authorization.

The file belongs to the requester. Configure a private panel files disk or set `file_disk` on the action. Boot checks for a missing disk or public access without an explicit opt-in. Files expire after a week by default. Downloads return `410` after expiry, even before pruning. The disk serves a download, so a `Range` request gets the part it asks for and a browser resumes a large workbook.

## Export a relationship

In the customer's [orders manager](relation-managers.md), import `ExportAction` and `ExportColumn` from `halogen::export`. Add this method alongside the manager's form and table to export placement dates and totals.

::include[../../../rust/examples/shop/samples/roadmap/resources/exports.rs#resources/exports/8]{meta='title="src/admin/relation_managers/orders.rs"'}

The header offers **Export** after the other actions when the orders policy allows it. The file includes only that customer's orders matching the manager's search and filters.

Submit to `POST /admin/customers/{key}/relations/orders/exports`. Append `/{file}` for a queued download. Jobs resolve the owner again, so losing customer access stops further reads.

## Collect export options

Define `PriceListOptions` as a typed input. Use it in the product resource's export method to validate dialog options.

::include[../../../rust/examples/shop/samples/roadmap/resources/exports.rs#resources/exports/9]{meta='title="src/admin/resources/products.rs"'}

## Verify the output

Start with `export::<R>()` for the defaults. Use `export_with::<R>(choice)` to select records, columns and a format through `ExportChoice`. Manager tests use `export()` or `export_with(choice)` on the manager.

Check streamed cells, queued completion, denied downloads and timeout failures. A timeout fails the download. For plugin tests, `FakeExportFormat` records each file's columns and rows.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Import records](imports.md)
- Reference: [Optional features](../reference/optional-features.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
