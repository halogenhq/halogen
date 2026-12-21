---
title: Export records
description: Export matching or selected records with columns and options of your own, CSV, workbook or another format, scoped authorization and queued downloads.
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

`Export` takes a function over the resource's probe that returns an `*export.Exporter`. An `export.New()` without columns offers the table's own: here category names, USD prices and stock counts.

::include[../../../go/examples/shop/docs/resources/exports/offer/products.go#resources/exports/1]{meta='title="admin/products.go"'}

**Export** opens a dialog with the matching count, and with the visible columns checked. Search, filters, tab and sort determine the rows. Table formatting carries through, while icons and display truncation stay on screen, and a Markdown or HTML column writes its source.

Generate the function with `laravel make:halogen-exporter Product`. Add `--generate` for the model's other columns, its password and hidden fields left out, or `--xlsx` for a workbook. The command writes `admin/product_export.go` and tells you to give its `ProductExport` to the resource.

## Select data and formatting

Give the file a layout of its own with the columns of `export.New`. This list displays product names alone. Its export adds SKU, category, price, uppercase status, tags and a description limited to 200 characters.

::include[../../../go/examples/shop/docs/resources/exports/columns/products.go#resources/exports/2]{meta='title="admin/products.go"'}

| Function or setter | Cell or header |
|---|---|
| `NewColumn` | The model's value |
| `NewRelationshipColumn` | Related value, or joined values for a collection |
| `NewCountColumn`, `NewSumColumn`, `NewAvgColumn` | Related aggregate, which the model holds in a field tagged `model:"count"`, `model:"sum=.."` or `model:"avg=.."` |
| `StateFunc` | Value computed from the record |
| `FormatFunc` | Text made from the value, decoded from its JSON |
| `StateOptionsFunc`, `FormatOptionsFunc` | The same, with the [options](#collect-export-options) that the user chose |
| `Label` | Header text or a catalog's label |
| `Prefix`, `Suffix`, `Separator`, `Limit` | Affixes for nonempty cells, list separator and length limit |

The file follows declaration order, whatever order users check the columns in. A column that the table's `VisibleFor` hides from the user stays out. Every other column that you list here reaches whoever may export, even if the form or the View page hides its field from them. Use `WithoutDefaultSelection()` to start with nothing checked.

Formula-like text gets a leading quote. Keep `WithoutFormulaInjectionProtection()` for trusted values.

## Collect export options

`Options` adds fields to the dialog, under the columns and the kinds of file. Its function receives a probe of a struct, and each field points at one of its members, as in an [action's modal](../actions/modals.md). This price list takes a wholesale customer's discount off each price.

::include[../../../go/examples/shop/docs/resources/exports/options/products.go#resources/exports/9]{meta='title="admin/products.go"'}

The fields' rules, conditions and abilities apply as in a modal. An invalid value is a `422` under its field's name, such as `options.discount`, before anything is read or queued. A streamed file and the jobs of a queued one read the same valid options.

`StateFunc` and `FormatFunc` take the export's context first, which words a cell in the locale of the user who exports. `StateOptionsFunc` takes the record after it and the options last. The panel refuses to boot when a column reads another struct than the one that `Options` fills, or when a field takes files.

## Offer workbook output

CSV is the default. Put `xlsx.Workbook{}` first in `Formats` to preselect a workbook and keep CSV available.

::include[../../../go/examples/shop/docs/resources/exports/workbook/products.go#resources/exports/3]{meta='title="admin/products.go"'}

`Formats` takes any number of formats. The boot refuses an export without one, and an ID that it lists twice.

Package `halogenhq.dev/halogen/export/xlsx` supplies the workbook, so an application that writes none leaves its library out. A workbook always queues, because it must be complete before the download. The writer adds sheets as they fill up.

## Write a format of your own

For a warehouse that consumes JSON Lines, implement `export.Format`. The writer pairs the headers with each row's cells and emits one JSON object per line.

::include[../../../go/examples/shop/docs/resources/exports/format/json_lines.go#resources/exports/4]{meta='title="admin/json_lines.go"'}

`Write` receives the headers in file order, as the dialog words them, and an iterator of rows. A cell holds its text, and `IsNumber` tells one that is a number. `protected` says which columns are kept from running as a formula, for a format that a spreadsheet opens.

Write to `w` as the rows arrive: a direct download sends each part, and a queued job keeps it on disk. Return `false` from `IsStreamed` for a format that requires the complete file. Return a kebab-case `ID`, and a `Label` for a format other than CSV and XLSX.

::include[../../../go/examples/shop/docs/resources/exports/format/products.go#resources/exports/5]{meta='title="admin/products.go"'}

A plugin can supply a format type in the same call. A queued download answers `404` once its format has left the list.

## Bound large exports

CSV streams UTF-8 with a byte order mark, in chunks of 500 records. `MaxRows` defaults to 50,000 and `Timeout` to five minutes.

Use `Queued()` to queue every export. A format that doesn't stream requires the queue too. Enable [database notifications](../../panels/notifications.md#database) for the download link, or boot refuses those configurations. Above the streaming cap, Halogen queues the export when it can, and asks the user to narrow the list otherwise.

A user's queued export of the same records, columns, format and options starts once in ten seconds, so a second click on **Export** queues nothing more. The queue saves the ordered keys in files of `halogen.ExportRangeRows`, 10,000. Each job restores the panel and the tenant, checks access again and skips deleted or excluded records. Later additions stay out, and a changed sort value can't duplicate a row. The final job assembles the file and notifies the requester.

## Export selected records

Keep `Export` on the resource and add `action.NewExportBulkAction()` beside `action.NewDeleteBulkAction()` in the toolbar.

::include[../../../go/examples/shop/docs/resources/exports/selection/products.go#resources/exports/6]{meta='title="admin/products.go"'}

`action.NewExportAction()` places the list's own export, in the toolbar or in a header of your own, in place of the default header's. Boot refuses an export action on a resource without `Export`.

A selection stays inside the list query. Selecting every match and unchecking a few rows leaves those rows out of the file.

## Authorize every stage

Set `Export` in the resource's `Policy` beside `ViewAny`, and keep the other abilities. With this one, everyone can list customers, and only admins can export them.

::include[../../../go/examples/shop/docs/resources/exports/policies/customers.go#resources/exports/7]{meta='title="policies/customers.go"'}

Without `Export`, list access suffices. A denial hides the control. Starting the export, running each job and downloading the file all repeat the authorization.

The file belongs to the requester. Configure a private disk with the panel's `FilesDisk`, or set `FileDisk` on the exporter. Boot refuses a public one unless `AllowPublicFilesDisk` says otherwise. Files expire after a week by default, and a download returns `410` after that, even before pruning. The disk serves a download, so a `Range` request gets the part it asks for and a browser resumes a large workbook.

## Export a relationship

A customer's [orders manager](relation-managers.md) takes an `Export` beside its form and its table. This one writes the placement dates and the totals.

::include[../../../go/examples/shop/docs/resources/exports/relation/orders.go#resources/exports/8]{meta='title="admin/orders_manager.go"'}

The header offers **Export** after the other actions when the orders policy allows it. The file holds that customer's orders alone, those that match the manager's search and filters.

Submit to `POST /admin/customers/{key}/relations/orders/exports`, and append `/{file}` for a queued download. Jobs resolve the owner again, so losing access to the customer stops further reads.

## Verify the output

`halogentest.Export` sends what the dialog sends, and `ExportRows` returns the rows of the CSV file that it streams. `halogentest.ExportChoice` holds the query, the columns, the format, the selected keys and the options. A manager's tests pass the path of its relation, such as `/admin/customers/7/relations/orders`.

Check streamed cells, queued completion, denied downloads and timeout failures. A timeout fails the download.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Import records](imports.md)
- Reference: [Optional features](../reference/optional-features.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
