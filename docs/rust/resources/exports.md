---
title: Export records
description: Export matching or selected records with typed columns and options, CSV, workbook or your own file formats, scoped authorization and queued downloads.
type: how-to
related:
  - resources/imports
  - actions/built-in-actions
  - testing/exports-and-imports
  - deployment/workers
prerequisites:
  - resources
filament: Export action
---

Download the products that match a [list](list-page.md), or let users pick rows first. An export keeps the list's order and its [access rules](../../users-and-access/authorization.md#policies-and-scopes), whether it writes CSV, a workbook or a format of your own.

## Offer an export

Return the supplied `ExportAction<Product>` unchanged to offer the product table's columns. This list includes category names, USD prices and stock counts.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/1]{meta='title="src/admin/resources/products.rs"'}

**Export** opens a dialog with the matching count, and with the visible columns checked. Search, filters, tab and sort determine the rows. Table formatting carries through, while icons and display truncation stay on screen, and a Markdown or HTML column writes its source.

Generate the method with `make:halogen-exporter Product`. Add `--generate` for the model's other columns, secrets left out, or `--xlsx` for a workbook.

## Select data and formatting

Give the file a layout of its own with `ExportAction::columns`. This list displays product names alone. Its export adds SKU, category, price, uppercase status, units sold and a description limited to 200 characters.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/2]{meta='title="src/admin/resources/products.rs"'}

| Method | Cell or header |
|---|---|
| `new` | Typed model value |
| `relationship` | Related value, or joined values for a collection |
| `count`, `sum`, `avg` | Related aggregate |
| `state_with` | Value computed from the record |
| `format_with` | Formatted typed value, applied per item for lists |
| `state_with_options`, `format_with_options` | The same, with the [options](#collect-export-options) that the user chose |
| `label` | Header text or catalog key |
| `prefix`, `suffix`, `separator`, `limit` | Affixes for nonempty cells, list separator and length limit |

The file follows declaration order, whatever order users check the columns in. A column that the table's `visible_for` hides from the user stays out. Every other column that you list here reaches whoever may export, even if the form or the View page hides its field from them. Use `without_default_selection()` to start with nothing checked.

Formula-like text gets a leading quote. Keep `without_formula_injection_protection()` for trusted values.

## Collect export options

`ExportAction::options` adds fields to the dialog, under the columns and the kinds of file. Derive `halogen::Input` on a struct, and bind each field to one of its keys, as an [action's modal](../actions/modals.md) does. This price list takes a wholesale customer's discount off each price.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/9]{meta='title="src/admin/resources/products.rs"'}

The fields' rules, conditions and abilities apply as in a modal. An invalid value is a `422` under its field's name, such as `options.discount`, before anything is read or queued. A streamed file and the jobs of a queued one read the same valid options.

The closure takes the record or the typed value first and `&PriceListOptions` last. The panel fails to boot when a column reads another input than the one that `options` collects, or when a field uploads files.

## Offer workbook output

CSV is the default. Put `Xlsx` first in `formats` to preselect a workbook and keep CSV available.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/3]{meta='title="src/admin/resources/products.rs"'}

Pass one format, an array of one type or a tuple of different types. Duplicates appear once, and an empty choice panics at boot.

The default `xlsx` feature supplies workbook support. A workbook always queues, because its archive must be complete before the download. The writer uses bounded temporary storage and adds sheets as needed.

## Write a format of your own

For a warehouse that consumes JSON Lines, implement `ExportFormat`. The writer pairs the selected column names with each row's cells and emits one JSON object per line.

::include[../../../rust/examples/shop/src/admin/exports/json_lines.rs#resources/exports/4]{meta='title="src/admin/exports/json_lines.rs"'}

`write` receives the columns in file order and a stream of rows. Unformatted numbers remain numeric, and other cells arrive as text. Use `ExportedColumn::label` for localized headings, and `is_protected` when you write spreadsheet cells.

Return a stream of bytes. A direct download sends each part as it arrives, and a queued job writes it to disk. Return `false` from `is_streamed` for a format that requires the complete file.

Use a kebab-case ID, or boot fails. Supply a label for a format other than CSV and XLSX. Export `JsonLines` from `crate::admin::exports` and offer it after CSV in the product resource.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/5]{meta='title="src/admin/resources/products.rs"'}

Plugins can supply a format type in the same tuple. A queued download uses the format's content type, or the one that the extension implies once the format has left the list.

## Bound large exports

CSV streams UTF-8 with a byte order mark, in chunks of 500 records. `max_rows` defaults to 50,000 and `timeout` to five minutes.

Use `queued()` to queue every export. A format that doesn't stream requires the queue too. Enable [database notifications](../../panels/notifications.md#database) for the download link, or boot rejects those configurations. Above the streaming cap, Halogen queues the export when it can, and asks the user to narrow the list otherwise.

A user's queued export of the same records, columns, format and options starts once in ten seconds, so a second click on **Export** queues nothing more. The queue saves the ordered keys in files of 10,000. Each job restores the panel and the tenant, checks access again and skips deleted or excluded records. Later additions stay out, and a changed sort value can't duplicate a row. The final callback assembles the file and notifies the requester.

## Export selected records

Keep `export` on the resource and register `ExportBulkAction` beside `DeleteBulkAction` in the toolbar.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/6]{meta='title="src/admin/resources/products.rs"'}

The toolbar replaces the default header placement. A custom header can include `add_export()`. Boot rejects an unconfigured action, an unsupported placement or an export that users can't reach.

A selection stays inside the list query. Selecting every match and unchecking a few rows leaves those rows out of the file.

## Authorize every stage

Add `export` to the existing policy alongside `view_any`, and keep the other resource abilities. Here everyone can list customers, and only admins can export them.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/7]{meta='title="src/models/customer.rs"'}

Without `export`, list access suffices. A denial hides the control. Starting the export, running each job and downloading the file all repeat the authorization.

The file belongs to the requester. Configure a private panel files disk, or set `file_disk` on the action. Boot checks for a missing disk, and for public access without an explicit opt-in. Files expire after a week by default, and a download returns `410` after that, even before pruning. The disk serves a download, so a `Range` request gets the part it asks for and a browser resumes a large workbook.

## Export a relationship

A customer's [orders manager](relation-managers.md) takes an `export` beside its form and its table. This one writes the placement dates and the totals.

::include[../../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/8]{meta='title="src/admin/relation_managers/orders.rs"'}

The header offers **Export** after the other actions when the orders policy allows it. The file holds that customer's orders alone, those that match the manager's search and filters.

Submit to `POST /admin/customers/{key}/relations/orders/exports`, and append `/{file}` for a queued download. Jobs resolve the owner again, so losing access to the customer stops further reads.

## Verify the output

Start with `export::<R>()` for the defaults. Use `export_with::<R>(choice)` to select records, columns, a format and options through `ExportChoice`. Manager tests use `export()` or `export_with(choice)` on the manager.

Check streamed cells, queued completion, denied downloads and timeout failures. A timeout fails the download. For plugin tests, `FakeExportFormat` records each file's columns and rows.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Import records](imports.md)
- Reference: [Optional features](../reference/optional-features.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
