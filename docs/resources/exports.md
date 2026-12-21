---
title: Exports and imports
description: Export matching or selected records and import mapped rows with validation, queue workers and resumable writes.
type: how-to
related:
  - resources/pages
  - resources/relation-managers
  - deployment/workers
  - testing/exports-and-imports
---

Exports read the scoped list, and imports write mapped values through the resource's form.

## Exports

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/offer/products.go#resources/exports/1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Declaration | `export`, `columns` | `Export`, `export.New` | Offer the export and choose its columns. |
| Data | `ExportColumn::new`, `relationship` | `NewColumn`, `NewRelationshipColumn` | Read a model or related value. |
| Aggregates | `count`, `sum`, `avg` | `NewCountColumn`, `NewSumColumn`, `NewAvgColumn` | Summarize related records. |
| Value | `state_with`, `state_with_options` | `StateFunc`, `StateOptionsFunc` | Calculate a cell from the record. |
| Formatting | `format_with`, `format_with_options` | `FormatFunc`, `FormatOptionsFunc` | Format each value, optionally using the user's choices. |
| Presentation | `label`, `prefix`, `suffix`, `separator`, `limit` | `Label`, `Prefix`, `Suffix`, `Separator`, `Limit` | Set the header, affixes, list separator and character limit. |
| Selection | `without_default_selection` | `WithoutDefaultSelection` | Start with no columns selected. |
| Dialog | `options` | `Options` | Collect and validate export settings. |
| Files | `formats` | `Formats` | Offer formats in order, with the first selected. |
| Streaming | `max_rows`, `timeout` | `MaxRows`, `Timeout` | Queue above 50,000 rows by default. Stop a stream after five minutes by default. |
| Queue | `queued`, `file_disk` | `Queued`, `FileDisk` | Always queue or select a disk for stored files. |

Generate a starting point with `laravel make:halogen-exporter Product`. Use `--generate` for additional model columns or `--xlsx` for workbook output. Columns follow declaration order. The table's :rust[`visible_for`]:go[`VisibleFor`] restrictions apply.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/products.go#resources/exports/2]{meta='title="admin/products.go"'}

:::warning
Use :rust[`without_formula_injection_protection`]:go[`WithoutFormulaInjectionProtection`] only for trusted values. Spreadsheet software can interpret text as a formula.
:::

### Collect export options

Pass a discount from the dialog to the price formatter.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/9]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/options/products.go#resources/exports/9]{meta='title="admin/products.go"'}

### Offer workbook output

CSV streams by default. Workbooks always queue. :rust[Enable the `xlsx` feature for workbook support.]:go[Use `xlsx.Workbook` from `halogenhq.dev/halogen/export/xlsx`.]

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/workbook/products.go#resources/exports/3]{meta='title="admin/products.go"'}

### Write a format of your own

Implement :rust[`ExportFormat`]:go[`export.Format`] with a kebab-case ID, label, extension, content type and writer. Honor the formula protection flag for each column. :rust[Read it with `is_protected`.]:go[Use the `protected` flags and check `Cell.IsNumber` for numeric values.] Return false from :rust[`is_streamed`]:go[`IsStreamed`] if the writer must finish before download.

::include[../../rust/examples/shop/src/admin/exports/json_lines.rs#resources/exports/4]{meta='title="src/admin/exports/json_lines.rs"'}

::include[../../go/examples/shop/docs/resources/exports/format/json_lines.go#resources/exports/4]{meta='title="admin/json_lines.go"'}

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/format/products.go#resources/exports/5]{meta='title="admin/products.go"'}

### Export selected records

Register :rust[`ExportBulkAction`]:go[`NewExportBulkAction`] in the toolbar for a selection. Use :rust[`add_export`]:go[`NewExportAction`] for the matching list.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/selection/products.go#resources/exports/6]{meta='title="admin/products.go"'}

### Authorize every stage

The policy's :rust[`export`]:go[`Export`] falls back to :rust[`view_any`]:go[`ViewAny`]. Queued jobs take a snapshot of ordered keys and check access again. Only the requester can download the file. Configure [database notifications](../rust/notifications/database.md) for completion. Use a private :rust[`files_disk`]:go[`FilesDisk`]. :rust[`allow_public_files_disk`]:go[`AllowPublicFilesDisk`] permits public storage, which can expose files outside the panel.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/7]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/docs/resources/exports/policies/customers.go#resources/exports/7]{meta='title="policies/customers.go"'}

On a [relation manager](relation-managers.md), the owner limits which rows reach the file.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/8]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/exports/relation/orders.go#resources/exports/8]{meta='title="admin/orders_manager.go"'}

## Imports

::include[../../rust/examples/shop/src/admin/resources/customers.rs#resources/exports/imports-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/admin/imports.go#resources/exports/imports-1]{meta='title="admin/imports.go"'}

Run `laravel make:halogen-importer Customer` to start from the resource's fields. Without a matching column, each row creates a record. When matching by email, keep the database constraint unique so two rows can't create the same customer.

| Option | Rust | Go | Does |
|---|---|---|---|
| Mapping | `import`, `columns`, `ImportColumn::new` | `Import`, `imports.New`, `NewColumn` | Map headers to fields. |
| Header | `header_offset`, `guess`, `required_mapping` | `HeaderOffset`, `Guess`, `RequiredMapping` | Skip initial rows, accept alternate names or require a match. |
| Example | `label`, `example` | `Label`, `Example` | Name a field and supply sample text. |
| Lookup | `relationship`, `fallback` | `NewRelationshipColumn`, `Fallback` | Find a related record by title and optionally try a substitute title. |
| Conversion | `cast_with`, `cast_with_options`, `separator` | `CastFunc`, `CastOptionsFunc`, `Separator` | Convert text or split a list. |
| Blank cells | `ignore_blank_state` | `IgnoreBlankState` | Keep the stored value. |
| Privacy | `sensitive` | `Sensitive` | Omit the cell from failure output. |
| Matching | `resolve_record`, `update_only` | `ResolveRecord`, `UpdateOnly` | Choose a lookup column and optionally reject unmatched rows. |
| Creation | `fill_on_create`, `fill_on_create_with` | `FillOnCreate`, `FillOnCreateFunc` | Supply fixed or option-dependent values for inserts. |
| Dialog | `options` | `Options`, `ImportWithExtra` | Collect settings for the import or bind extra fields. |
| Limits | `max_bytes`, `max_rows`, `chunk_size`, `file_disk` | `MaxBytes`, `MaxRows`, `ChunkSize`, `FileDisk` | Bound the file and row count, size each chunk and choose storage. |

:::rust
Use `ImportColumn::related_value` to let a related value read its own cell.
:::

:::go
For workbooks, register `WorkbookImports(xlsx.Reader{})` from `halogenhq.dev/halogen/imports/xlsx` on the panel.
:::

### Update matching records only

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/products.go#resources/exports/imports-2]{meta='title="admin/products.go"'}

### Collect import options

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/options/customers.go#resources/exports/imports-4]{meta='title="admin/customers.go"'}

### Bound file parsing

Defaults allow 20 MiB and 10,000 rows. Each row can have 200 columns with 32 KiB per cell. Unpacked workbooks may reach ten times the file limit.

### Process rows durably

Run `laravel halogen:install --imports` and migrate. Configure [queue workers and workflow tables](../rust/deployment/workers.md#give-imports-their-tables) and [database notifications](../rust/notifications/database.md).

The policy's :rust[`import`]:go[`Import`] falls back to :rust[`create`]:go[`Create`], or :rust[`view_any`]:go[`ViewAny`] for update-only runs. Each successful row commits a receipt with its write. Chunks contain 100 rows by default. Cancellation keeps completed writes. Retry a stopped import from the notification to skip committed rows. Download the failures file to correct rejected rows.

:::rust
Let active workflows finish before renaming an importing resource. The generated workflow's type path identifies the run.
:::

:::go
Register `queue.CreateTables` and `workflow.CreateTables` in the migration list along with the installer's receipt migration.
:::

### Import related rows

A manager supplies the owner key. Each job resolves the owner again.

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-3]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/relation/orders.go#resources/exports/imports-3]{meta='title="admin/orders_manager.go"'}
