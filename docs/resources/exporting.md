---
title: Exporting
description: Let your team download the records of a list as a CSV file, an Excel workbook or a format of your own.
type: how-to
related:
  - resources/importing
  - resources/listing-records
  - panels/notifications
  - production/queues-and-files
filament: Exporter
---

## Introduction

An export downloads the records of a list as a file. It follows the search, filters and sort that your team has on the screen, so they get the records they see.

Add :rust[`export`]:go[`Export`]:php[`export`] to a resource to show an **Export** button above its list:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/1]{meta='title="src/admin/resources/products.rs" preview="The Export dialog over the products, with a checkbox for each column."'}

::include[../../go/examples/shop/docs/resources/exports/offer/products.go#resources/exports/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/ProductResource.php#resources/exports/1]{meta='title="app/Admin/ProductResource.php"'}

By default, the file has the table's columns, except images. A dialog lets your team leave some out before they download it. A column with :rust[`toggleable_hidden_by_default`]:go[`ToggleableHiddenByDefault`]:php[`toggleableHiddenByDefault`] starts unchecked. If a user hides another column in the table, it stays checked in the dialog.

:rust[If you [choose the list's header buttons](listing-records.md) yourself, add the export button to them using `add_export`.]:go[If you [choose the list's header buttons](listing-records.md) yourself, add the export button to them using `NewExportAction`.]:php[If you [choose the list's header buttons](listing-records.md) yourself, the export button comes after them. List `ExportAction::make()` to give it another place.]

### Generating an export

The `make:halogen-exporter` command writes an export with columns from a model:

:::rust
```sh
laravel make:halogen-exporter Product --generate
```
:::

:::go
```sh
laravel make:halogen-exporter Product --generate
```
:::

:::php
```sh
php artisan make:halogen-exporter Product --generate
```
:::

:::rust
The `--generate` option adds the model's columns that the table doesn't show. Without it, the export has the table's columns alone. Add `--xlsx` to write an Excel workbook in place of a CSV.
:::

:::go
The `--generate` option adds the model's columns. Without it, the export has the table's columns alone. Add `--xlsx` to offer an Excel workbook beside the CSV.
:::

:::php
The `--generate` option adds the columns of the database table that the list doesn't show. Without it, the export has the list's columns alone. Add `--xlsx` to offer an Excel workbook beside the CSV.
:::

## Adding and changing columns

The table may not have everything your team needs in a file. You may add columns using :rust[`columns`]:go[`export.New`]:php[`Exporter::make`]. If a column has the name of a table column, it replaces that one:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/products.go#resources/exports/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Columns/ProductResource.php#resources/exports/2]{meta='title="app/Admin/ProductResource.php"'}

The table's columns come first, and the added ones follow in this order. Each takes a value from the record or, with :rust[`ExportColumn::relationship`]:go[`NewRelationshipColumn`]:php[`ExportColumn::relationship`], from a related record. These methods change how the value looks:

- :rust[`label`]:go[`Label`]:php[`label`] sets the header.
- :rust[`prefix`]:go[`Prefix`]:php[`prefix`] and :rust[`suffix`]:go[`Suffix`]:php[`suffix`] add text around the value.
- :rust[`limit`]:go[`Limit`]:php[`limit`] shortens a long text and ends it with `...`.

If a table column is hidden from some users with :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`], those users can't export it either.:rust[ A [translatable field](../panels/languages.md) becomes one column per language.]:go[ A [translatable field](../panels/languages.md) becomes one column per language.]

### Calculating a value

You may write a value that no column holds using :rust[`state_with`]:go[`StateFunc`]:php[`stateUsing`]. The function receives the record. If a value is a list, such as a product's tags, :rust[`separator`]:go[`Separator`]:php[`separator`] sets the text between its items:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/state]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/state]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/State/ProductResource.php#resources/exporting/state]{meta='title="app/Admin/ProductResource.php"'}

By default, the items are separated by a comma and a space.

:::php
A value may also have no column of the model behind it. Use `ExportColumn::computed` to give it a name and a function.
:::

To change only the text of a value, use :rust[`format_with`]:go[`FormatFunc`]:php[`formatUsing`]. It receives the value in place of the record, and runs once for each item of a list.:php[ An empty value stays empty.]

### Counting and adding up related records

A file may summarize a relationship. Use :rust[`ExportColumn::count`]:go[`NewCountColumn`]:php[`ExportColumn::count`] to write the number of related records. Use :rust[`ExportColumn::sum`]:go[`NewSumColumn`]:php[`ExportColumn::sum`] or :rust[`ExportColumn::avg`]:go[`NewAvgColumn`]:php[`ExportColumn::avg`] for the total or the average of one of their columns:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/aggregates]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/aggregates]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Exports/CustomerResource.php#resources/exporting/aggregates]{meta='title="app/Admin/CustomerResource.php"'}

:::go
The model needs a field for each result, tagged `model:"count"`, `model:"sum=orders.total"` or `model:"avg=orders.total"`.
:::

### Starting with no columns checked

A long list of columns is slow to clear by hand. If your team usually needs only a few, start with none checked using :rust[`without_default_selection`]:go[`WithoutDefaultSelection`]:php[`withoutDefaultSelection`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/selection]{meta='title="src/admin/resources/products.rs" preview="The Export dialog over the products, with every column unchecked."'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/selection]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Unselected/ProductResource.php#resources/exporting/selection]{meta='title="app/Admin/ProductResource.php"'}

### Allowing formulas

A spreadsheet runs a cell that starts with `=`, `+`, `-` or `@` as a formula. A customer could type one into their name and have it run on your team's computer. To prevent that, Halogen puts a single quote before such text in a CSV. It does the same for text that starts with a tab or a line break. A signed number such as `-5` stays as it is.

If a column only holds text that you control, turn this off using :rust[`without_formula_injection_protection`]:go[`WithoutFormulaInjectionProtection`]:php[`withoutFormulaInjectionProtection`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/formulas]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/formulas]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Formulas/ProductResource.php#resources/exporting/formulas]{meta='title="app/Admin/ProductResource.php"'}

:::warning
Keep the protection on every column that a customer or a member of your team can fill in.
:::

## Asking for options

You may ask your team a question in the dialog and use the answer in the file. For example, a wholesale price list takes a discount off each price.

Declare the answers as a :rust[struct]:go[struct]:php[class that implements `Input`] and pass their fields to :rust[`options`]:go[`Options`]:php[`options`]. Then read them in :rust[`format_with_options` or `state_with_options`]:go[`StateOptionsFunc` or `FormatOptionsFunc`]:php[`formatUsing` or `stateUsing`, which receive them as the second argument]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/9]{meta='title="src/admin/resources/products.rs" preview="The Export dialog with a Discount field under the columns."'}

::include[../../go/examples/shop/docs/resources/exports/options/products.go#resources/exports/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/PriceList/PriceListOptions.php#resources/exports/9]{meta='title="app/Admin/PriceListOptions.php"'}

::include[../../php/examples/shop/docs/app/Exports/PriceList/ProductResource.php#resources/exports/9]{meta='title="app/Admin/ProductResource.php"'}

The fields are validated before the export starts. They can't include a file upload.

## Choosing the format

By default, the file is a CSV that Excel can open. You may offer several formats using :rust[`formats`]:go[`Formats`]:php[`formats`]. The dialog then asks for one and starts with the first:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/3]{meta='title="src/admin/resources/products.rs" preview="The Export dialog with a choice between Excel and CSV."'}

::include[../../go/examples/shop/docs/resources/exports/workbook/products.go#resources/exports/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Workbook/ProductResource.php#resources/exports/3]{meta='title="app/Admin/ProductResource.php"'}

A workbook keeps numbers as numbers, so your team can add them up without converting them. It :rust[always runs]:go[always runs]:php[runs] [in the background](#exporting-in-the-background):php[ if the panel has database notifications].

:::rust
Workbooks need the crate's `xlsx` feature, which is on by default.
:::

:::go
`xlsx.Workbook` is in the package `halogenhq.dev/halogen/export/xlsx`. An application that doesn't import it leaves the Excel library out of its binary.
:::

:::php
Workbooks need OpenSpout 5.16.1 or later, which you add to your application:

```sh
composer require openspout/openspout:^5.16.1
```

Halogen refuses an older version, because it has a [known security problem](https://github.com/advisories/GHSA-84qc-g7hh-cwgg). The panel then doesn't start until you update the package or take `Xlsx` off the `formats`.

If your application also has a Filament 5 panel, it uses OpenSpout 4. Offer CSV alone until Filament accepts OpenSpout 5.
:::

### Writing your own format

Another system may expect a format of its own. You may implement :rust[`ExportFormat`]:go[`export.Format`]:php[`Halogen\Export\Format`] for it. This one writes a JSON object on each line:

::include[../../rust/examples/shop/src/admin/exports/json_lines.rs#resources/exports/4]{meta='title="src/admin/exports/json_lines.rs"'}

::include[../../go/examples/shop/docs/resources/exports/format/json_lines.go#resources/exports/4]{meta='title="admin/json_lines.go"'}

::include[../../php/examples/shop/docs/app/Exports/JsonLines.php#resources/exports/4]{meta='title="app/Admin/Exports/JsonLines.php"'}

A format answers a few questions about its file:

- :rust[`id`]:go[`ID`]:php[`id`] identifies the format in the request. Write it in kebab case.
- :rust[`label`]:go[`Label`]:php[`label`] is the name that your team sees in the dialog.
- :rust[`extension`]:go[`Extension`]:php[`extension`] ends the file's name, without the dot.
- :rust[`content_type`]:go[`ContentType`]:php[`contentType`] tells the browser what kind of file it is.
- :rust[`is_streamed`]:go[`IsStreamed`]:php[`isStreamed`] says whether the file can download while it's written. Return `false` if it's only complete after the last record. The export then runs in the background:php[ if the panel has database notifications].
- :rust[`write`]:go[`Write`]:php[`write`] receives the chosen columns and the rows, and writes the file.

:::rust
Each `ExportedColumn` has a `name` that stays the same and a `label` in the user's language. Use the name for keys that another system reads.

If a spreadsheet will open the file, check `is_protected` on each column and add the single quote yourself.
:::

:::go
If a spreadsheet will open the file, check the `protected` flag of each column and add the single quote yourself. `Cell.IsNumber` tells you which values are numbers.
:::

:::php
Each `ExportedColumn` has a `name` that stays the same and a `label` in the user's language. Use the name for keys that another system reads.

A row is a list of `Cell`. The `value` method returns a number for an amount and text for the rest. If a spreadsheet will open the file, write `safeText` instead, which adds the single quote where it's needed.
:::

Then offer the format like any other:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/5]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/format/products.go#resources/exports/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Formats/ProductResource.php#resources/exports/5]{meta='title="app/Admin/ProductResource.php"'}

## Exporting selected records

You may also let your team export only the rows they select. Add :rust[`ExportBulkAction`]:go[`NewExportBulkAction`]:php[`ExportBulkAction`] to the toolbar:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/selection/products.go#resources/exports/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Selected/ProductResource.php#resources/exports/6]{meta='title="app/Admin/ProductResource.php"'}

It uses the same columns and formats, so the resource still needs :rust[`export`]:go[`Export`]:php[`export`].

## Exporting related records

A [relation manager](managing-relationships.md) has its own :rust[`export`]:go[`Export`]:php[`export`]. This one downloads the orders of the customer your team has open:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/8]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/exports/relation/orders.go#resources/exports/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Exports/CustomerOrders.php#resources/exports/8]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

## Deciding who can export

By default, everyone who can list the records can export them. A file is easier to take away than a screen, so you may want a stricter rule. Add :rust[`export`]:go[an `Export` ability]:php[`export`] to the policy:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/7]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/docs/resources/exports/policies/customers.go#resources/exports/7]{meta='title="policies/customers.go"'}

::include[../../php/examples/shop/docs/app/Exports/CustomerPolicy.php#resources/exports/7]{meta='title="app/Policies/CustomerPolicy.php"'}

:::go
Then add it to the resource's `Policy` as `Export: policies.ExportCustomers`. The rule has no effect until you do.
:::

## Exporting in the background

A short CSV downloads at once. A larger export runs on your [queue](../production/queues-and-files.md), and a notification brings the link when the file is ready.

This needs [database notifications](../panels/notifications.md) on the panel. Without them, your team has to narrow a long list until it fits the limit. :rust[An export that always runs in the background, such as an Excel workbook, can't do without them. The panel then doesn't start.]:go[An export that always runs in the background, such as an Excel workbook, can't do without them. The panel then doesn't start.]:php[A workbook then downloads directly too, within the same limit.]

:::php
A background export runs as a [batch of jobs](https://laravel.com/docs/queues#job-batching). Laravel's own migration of the `jobs` table creates the `job_batches` table too. If your application lacks it, run `php artisan make:queue-batches-table` and migrate.
:::

### Changing the limits

By default, an export moves to the background above 50,000 records. A direct download stops after five minutes, and the browser marks it as failed. You may change the first using :rust[`max_rows`]:go[`MaxRows`]:php[`maxRows`] and the second using :rust[`timeout`]:go[`Timeout`]:php[`timeout`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/limits]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/limits]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Limits/ProductResource.php#resources/exporting/limits]{meta='title="app/Admin/ProductResource.php"'}

:::php
The timeout is in seconds. It also applies to each job of an export in the background, so keep the `retry_after` of your queue connection above it. Otherwise a second worker may start the same job.
:::

### Always using the queue

You may send every export to the queue using :rust[`queued`]:go[`Queued`]:php[`queued`]. Use :rust[`file_disk`]:go[`FileDisk`]:php[`fileDisk`] to store the finished files on another disk than the panel's:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exporting/queued]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/columns/customers.go#resources/exporting/queued]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Exports/Queued/ProductResource.php#resources/exporting/queued]{meta='title="app/Admin/ProductResource.php"'}

:php[The panel must have database notifications for this. ]The queue works in two steps. The first job notes which records the file will have, and in which order. The next jobs read their values, so the file may hold a change made in between. Halogen checks the person's permissions again before it writes the file. Only they can download it.

:::warning
Use a private disk. On a public disk, anyone with the file's address can download it. The panel refuses to start with one:rust[, unless you call `allow_public_files_disk`]:go[, unless you call `AllowPublicFilesDisk`].
:::

## Available methods

These methods choose what a file holds and how your team gets it.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Button | `export`, `ExportAction` | `Export`, `export.New` | `export`, `Exporter::make` | Offer an export above the list. |
| Header button | `add_export`, `add_export_with` | `NewExportAction` | `ExportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `columns`, `ExportColumn::new` | `export.New`, `NewColumn` | `Exporter::make`, `ExportColumn::make` | Add columns, or replace those of the table. |
| Related value | `ExportColumn::relationship` | `NewRelationshipColumn` | `ExportColumn::relationship` | Write a column of a related record. |
| Totals | `ExportColumn::count`, `sum`, `avg` | `NewCountColumn`, `NewSumColumn`, `NewAvgColumn` | `ExportColumn::count`, `sum`, `avg` | Count or add up related records. |
| Header | `label` | `Label` | `label` | Change the column's header. |
| Value | `state_with`, `state_with_options` | `StateFunc`, `StateOptionsFunc` | `stateUsing`, `ExportColumn::computed` | Calculate the value from the record. |
| Text | `format_with`, `format_with_options` | `FormatFunc`, `FormatOptionsFunc` | `formatUsing` | Change the text of the value. |
| Added text | `prefix`, `suffix` | `Prefix`, `Suffix` | `prefix`, `suffix` | Add text before or after the value. |
| Length | `limit` | `Limit` | `limit` | Shorten a long text. |
| Lists | `separator` | `Separator` | `separator` | Set the text between items. |
| Formulas | `without_formula_injection_protection` | `WithoutFormulaInjectionProtection` | `withoutFormulaInjectionProtection` | Let a cell start a formula. |
| Checked columns | `without_default_selection` | `WithoutDefaultSelection` | `withoutDefaultSelection` | Start with no columns checked. |
| Questions | `options` | `Options` | `options` | Add fields to the dialog. |
| Formats | `formats`, `Csv`, `Xlsx` | `Formats`, `export.CSV`, `xlsx.Workbook` | `formats`, `Csv`, `Xlsx` | Choose the formats to offer. |
| Own format | `ExportFormat` | `export.Format` | `Format` | Write another kind of file. |
| Selection | `ExportBulkAction` | `NewExportBulkAction` | `ExportBulkAction` | Export the selected rows. |
| Limits | `max_rows`, `timeout` | `MaxRows`, `Timeout` | `maxRows`, `timeout` | Limit a direct download. |
| Queue | `queued` | `Queued` | `queued` | Always export in the background. |
| Disk | `file_disk` | `FileDisk` | `fileDisk` | Choose where finished files are stored. |
