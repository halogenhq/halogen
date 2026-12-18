---
title: Import records
description: Import mapped spreadsheet columns and options of your own through resource validation, scoped upserts and resumable queued workflows.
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

Import a CSV file, or an Excel workbook in a panel that reads them, through the resource's [form](../forms/index.md). Each row goes through the same [write checks](../concepts/writes.md) as a submission in the panel.

## Declare mapped columns

`Import` takes a function over the resource's probe that returns an `*imports.Importer`. This one matches customers by email with `ResolveRecord(&c.Email)` and requires mappings for name, email and country. It keeps existing phone numbers when a cell is blank, and leaves phone values out of failure reports.

::include[../../../go/examples/shop/admin/imports.go#resources/imports/1]{meta='title="admin/imports.go"'}

The resource takes it as `Import(customersImport)`. Before the upload, the dialog shows the column labels, the required mappings and examples. Users can download an example CSV or choose one file. The browser reads a CSV file's headers, and the server reads a workbook's.

Matching ignores case and checks names, labels and guesses such as **E-mail**. Users can correct each match. The row limit is shown in the panel's locale.

| Request | Purpose |
|---|---|
| `POST /admin/customers/imports` | Starts the import |
| `GET /admin/customers/imports/example` | Downloads the example |
| `GET /admin/customers/imports/{import}/failures` | Downloads the failed rows from the completion notification |
| `POST /admin/customers/imports/retry/{import}` | Resumes a run that failed, for the user who started it |

`laravel make:halogen-importer Customer` writes a starting function, with a column for each of the model's columns that a field of the form writes.

## Decode cells

| Function or setter | Effect |
|---|---|
| `NewRelationshipColumn(&p.Category, "name")` | Finds an accessible related record by its title |
| `Fallback` | Tries a substitute related title |
| `CastFunc` | Converts the text, or returns `""` for a blank |
| `CastOptionsFunc` | Converts the text with the [options](#collect-import-options) that the user chose |
| `Separator` | Changes the comma that splits list values |
| `IgnoreBlankState()` | Keeps the stored value for a blank |
| `Guess` | Recognizes other headers |
| `RequiredMapping()` | Requires a header to match |
| `Sensitive()` | Leaves the cell out of the failure output |
| `Example`, `Label` | Supply sample text and a display name |

A mapped header can still have blank cells, so require values through field rules. Numbers are numeric text, and a true value is `true`. A relationship that doesn't resolve and has no usable fallback fails the row.

## Update matching records only

A supplier's price list changes existing products and adds none. This import matches SKUs, converts `1.299,50` to `1299.50` and accepts **Available** or **Qty** for stock.

::include[../../../go/examples/shop/docs/resources/imports/update/products.go#resources/imports/2]{meta='title="admin/products.go"'}

`HeaderOffset(2)` skips two nonblank rows before the headers. Halogen looks up the converted key, as the form's field writes it, inside the resource's scope. With `UpdateOnly()`, a row that matches nothing fails, and without it the row creates a record. Supply trusted values for created records with `FillOnCreate`.

## Collect import options

`Options` adds fields to the dialog, under the file's columns. Its function receives a probe of a struct, and each field points at one of its members, as in an [action's modal](../actions/modals.md). After a trade fair, the team gives every customer that the file adds one discount.

::include[../../../go/examples/shop/docs/resources/imports/options/customers.go#resources/imports/4]{meta='title="admin/customers.go"'}

`FillOnCreateFunc` writes what its function reads of the options when a row creates a record. It can also fill the form's [extra input](../forms/extra-inputs.md), which the write's hooks read, such as whether to send a welcome email: declare the import with `ImportWithExtra`, which hands its function the probe of that input. `CastOptionsFunc` reads the options as it converts a cell, such as the order that a partner writes its dates in.

The fields' rules, conditions and abilities apply as in a modal. The request sends the values as `options`, a JSON object as text beside the file, and an invalid one is a `422` under its field's name, such as `options.discount`, before any row is written. Each job reads the valid options, and a run that is tried again keeps them.

## Bound file parsing

Halogen detects the format from the bytes. CSV takes commas, semicolons, tabs and vertical bars as separators. It recognizes UTF-8 and UTF-16 byte order marks, and reads invalid UTF-8 as Windows-1252.

A workbook needs the panel's reader: `WorkbookImports(xlsx.Reader{})`, with package `halogenhq.dev/halogen/imports/xlsx`, lets every import of the panel read a workbook's first sheet, with cached formula results and ISO dates. A panel without it refuses a workbook as unreadable, and an application that imports no workbook builds without the reader's library.

| Limit | Default |
|---|---|
| `MaxBytes` | 20 MiB |
| `MaxRows` | 10,000 |
| Columns | 200 |
| Cell | 32 KiB |
| Unpacked workbook | Ten times the file limit |

The start's request may hold the import's `MaxBytes` and a mebibyte for its mapping and options, and a larger one is a `413`. An unreadable file, an exceeded limit, a missing required mapping or headers with no data return `422` before any write.

## Process rows durably

Run [queue workers](../deployment/workers.md) and create the job batch tables with `queue.CreateTables`. The panel's [database notifications](../notifications/database.md) come from the installer's `--notifications` flag, and the import's receipts from its `--imports` flag:

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react --imports
```

It writes the `imported_rows` migration, and prints the line that adds the workflow tables' `workflow.CreateTables` to `All` unless `migrations.go` names it already. [Give imports their tables](../deployment/workers.md#give-imports-their-tables) shows both.

A job writes a chunk of 100 rows unless `ChunkSize` sets another size, and the workflow waits for ten chunks at a time, as one batch. Each row that succeeds commits its `imported_rows` receipt with its write, so a retry skips the rows already committed. A failed row keeps its reason while the other rows continue.

Each user runs one import into a list at a time, and can follow or cancel it. Cancelling stops before the next chunk and keeps the writes already made. When a run fails, its user is told **Import stopped** and can [try it again](../deployment/workers.md#resume-a-stopped-import) from the notification or their queued runs. The [activity log](activity-log.md) keeps how each run ended, with the rows written and refused. `halogen:doctor` checks the receipt table and the workflow tables.

The workflow is named after the panel's user type, such as `halogen.import:models.User`, with the resource's slug in its `resource` attribute. Moving or renaming a resource leaves its runs in flight without it, so let them finish before you deploy such a change, or list them with `workflow:list` and cancel each with `workflow:cancel`.

## Authorize and validate configuration

The policy's optional `Import` controls access. Without it, Halogen checks `Create`, or `ViewAny` for an update-only import. The start asks before it reads the file, and counts each user's five starts a minute. Jobs and downloads check again.

Each row checks `Create` or `Update` and validates the form's rules. Updates respect the scope, the tenant and the form's locks, and creates receive the tenant's ownership. Mutations, the resource's replacements, hooks and events apply, while an action's own replacements don't. An extra input keeps its zero values, unless the import fills them.

The boot requires database notifications and distinct writable columns. It refuses a value for created records that the form has no field for, a fallback on a plain column, a resolution key without a mapping, update-only mode without a key, and a function that reads another struct than the one that `Options` fills.

## Import related rows

A customer's [orders manager](relation-managers.md) takes an `Import` beside its form and its table. Map every value that the form requires, or fill it with a trusted one.

::include[../../../go/examples/shop/docs/resources/imports/relation/orders.go#resources/imports/3]{meta='title="admin/orders_manager.go"'}

The related policy controls the header action. The manager supplies the customer's key and limits lookups to that customer's orders. Each job resolves the customer again before it writes.

The import posts to `POST /admin/customers/{key}/relations/orders/imports`, and the example, failure and retry routes share that prefix.

## Verify outcomes

Send `halogentest.Import` with the path of the resource's list or of a manager's relation, or `ImportWith` to choose the options too. Check the rows that succeed, field errors, refused updates and the failure file, and confirm that sensitive cells stay out of the download.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run workers, scheduling and pruning](../deployment/workers.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
