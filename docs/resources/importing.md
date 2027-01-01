---
title: Importing
description: Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.
---

## Introduction

An import reads a spreadsheet and writes each of its rows as a record. Your team uploads the file, checks which column goes to which field and starts the import. It runs in the background. A toast [shows the progress](../actions/queued-actions.md#following-and-cancelling-a-run), and a notification tells them how it ended.

Each row follows the same validation as a record that your team types into the form. The policy and the [lifecycle hooks](lifecycle-hooks.md) apply too.

## Preparing the application

An import runs :rust[as a workflow ]:go[as a workflow ]on your queue. It needs :rust[a few tables, so run the installer and then migrate]:go[a few tables, so run the installer and then migrate]:php[a table of its own, so publish the migration and run it]:

:::rust
```sh
laravel halogen:install --imports
laravel migrate
```

If the installer warns that the queue's tables are missing, add a migration with `laravel::queue::tables!()` before you migrate.
:::

:::go
```sh
laravel halogen:install --imports
```

The installer lists its migration and `workflow.CreateTables` in `database/migrations/migrations.go`. If your list has no `queue.CreateTables`, add it. Then run `laravel migrate`.
:::

:::php
```sh
php artisan vendor:publish --tag=halogen-migrations
php artisan migrate
```

The table keeps what happened to each row until the import ends. Halogen writes a record and its row together, so the model must use your default database connection.

The import also needs the `job_batches` table, which Laravel's own migration of the `jobs` table creates. If your application doesn't have it, run `php artisan make:queue-batches-table` and migrate.
:::

You also need a running [queue worker](../production/queues-and-files.md) and [database notifications](../panels/notifications.md) on the panel.

## Adding an import

The `make:halogen-importer` command writes an import from the fields of the resource's form:

:::rust
```sh
laravel make:halogen-importer Customer
```
:::

:::go
```sh
laravel make:halogen-importer Customer
```
:::

:::php
```sh
php artisan make:halogen-importer Customer
```
:::

An import lists the columns it can read. Add it to the resource using :rust[`import`]:go[`Import`]:php[`import`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-1]{meta='title="src/admin/resources/customers.rs" preview="The Import dialog over the customers, with a field to choose a file."'}

::include[../../go/examples/shop/docs/resources/exports/imports/customers/customers.go#resources/exports/imports-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Imports/CustomerResource.php#resources/exports/imports-1]{meta='title="app/Admin/CustomerResource.php"'}

An **Import** button appears above the list. :rust[If you [choose the header buttons](listing-records.md) yourself, add it to them using `add_import`.]:go[If you [choose the header buttons](listing-records.md) yourself, add it to them using `NewImportAction`.]:php[If you [choose the header buttons](listing-records.md) yourself, it comes after them. List `ImportAction::make()` to give it another place.]

Every column needs a field in the resource's form, because the form validates the value.

A CSV file may separate its values with commas, semicolons, tabs or bars. If a quoted value never closes, or text follows its closing quote, Halogen refuses the file before it writes a record. A quote inside a value without quotes is plain text, as in `5" pipe`.

Halogen reads a CSV file as UTF-8, or as UTF-16 if it starts with a byte order mark. If the file is neither, Halogen reads it as Windows-1252, which Excel saves in Western Europe. If your files come from a program that uses another encoding, name it using :rust[`csv_encoding`]:go[`CSVEncoding`]:php[`csvEncoding`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/encoding]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/encoding]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Imports/Encoding/CustomerResource.php#resources/importing/encoding]{meta='title="app/Admin/CustomerResource.php"'}

Use a name from the [WHATWG Encoding Standard](https://encoding.spec.whatwg.org/#names-and-labels), such as `windows-1250` for Polish, `windows-1258` for Vietnamese or `shift_jis` for Japanese. UTF-8 files still work, so one import can take both. If a file has a byte that the encoding doesn't know, Halogen refuses it.:php[ This needs PHP's `iconv` extension.]

### Reading Excel workbooks

Your team may also upload an Excel workbook. Halogen reads its first sheet.

:::rust
This needs the crate's `xlsx` feature, which is on by default.
:::

:::go
To accept workbooks, call `WorkbookImports(xlsx.Reader{})` on the panel, with `xlsx` from `halogenhq.dev/halogen/imports/xlsx`. If you only read CSV, leave it out and your binary doesn't include the Excel library.
:::

:::php
This needs OpenSpout 5.21.0 or later, which you add to your application:

```sh
composer require openspout/openspout:^5.21
```

Without it, the import takes CSV files, and tells the user why it refuses a workbook. Halogen also refuses workbooks with an older version, because it has a [known security problem](https://github.com/openspout/openspout/security/advisories/GHSA-pq3h-25qj-3r5g). This includes an application with a Filament 5 panel, which uses OpenSpout 4.
:::

## Matching the file's headers

Halogen compares each header with the field's label and name, and fills in the matches it finds. Your team can correct them before the import starts. If the file has a header twice, an import that reads it asks your team to rename one. These methods help with that step:

- :rust[`required_mapping`]:go[`RequiredMapping`]:php[`requiredMapping`] refuses to start until your team matches this field to one of the file's columns.
- :rust[`guess`]:go[`Guess`]:php[`guess`] lists other headers that mean the same, such as "E-mail".
- :rust[`label`]:go[`Label`]:php[`label`] changes the name that your team sees.
- :rust[`example`]:go[`Example`]:php[`example`] puts a value in the example file that the dialog offers.

A [translatable field](../panels/languages.md) becomes one column per language, such as `name_en`. Only the first language keeps the required match and the example. None of them uses the other headers you listed.

If the file starts with a title or a note, skip those rows using :rust[`header_offset`]:go[`HeaderOffset`]:php[`headerOffset`]. Blank rows don't count.

## Updating existing records

By default, each row creates a record. To update the records you have, name a column that identifies them using :rust[`resolve_record`]:go[`ResolveRecord`]:php[`resolveRecord`]. In the first example, a row with a known email updates that customer, and any other row creates one. If several records have the same value, the row fails.

:::warning
Add a unique index to that column. Without it, two rows that run at the same time could create the same customer twice:php[ if your cache store has no locks].
:::

Some files should only update. For example, a supplier's price list should never add a product. To refuse the rows that match nothing, add :rust[`update_only`]:go[`UpdateOnly`]:php[`updateOnly`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/products.go#resources/exports/imports-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Imports/ProductResource.php#resources/exports/imports-2]{meta='title="app/Admin/ProductResource.php"'}

By default, a blank cell clears the field:php[, or leaves it at the default of the form when the row creates a record]. Here, :rust[`ignore_blank_state`]:go[`IgnoreBlankState`]:php[`ignoreBlankState`] keeps the stock that the store already has.

## Converting a cell

Halogen reads a cell the way your team writes it in the form:

- A toggle or a checkbox takes `yes`, `on`, `true` or `1`, and `no`, `off`, `false` or `0`, in any case.
- A field with options takes the value that you save or the label that your team sees, in any case. If two options have that label, the row fails. A select that loads its options as your team types, or that lists [countries, currencies, languages or time zones](../forms/select.md#countries-currencies-languages-and-time-zones), takes the value alone.
- A field that [saves its amount in cents](../forms/text-input.md#saving-amounts-in-cents) takes the amount itself. For $19.99, the file has `19.99`. An amount with too many decimals, such as `19.999`, fails its row.
- A date and time, such as `2026-12-07 16:05`, is in the time zone of the person who imports the file, or in [the field's own](../forms/date-time-picker.md#timezone). A time with an offset, such as `2026-12-07T16:05:00+07:00`, keeps it.
- A [key-value field](../forms/key-value.md) takes its pairs as JSON, such as `{"Color": "Red", "Size": "M"}`. Pairs in an order are a list, such as `[["Color", "Red"], ["Size", "M"]]`.

If a file writes a value in another way, you may convert the text of a cell using :rust[`cast_with`]:go[`CastFunc`]:php[`castUsing`]. In the previous example, it turns `1.299,50` into `1299.50` before the form validates it. :rust[Return `None` to treat the cell as blank.]:go[Return an empty string to treat the cell as blank.]:php[Return an empty string to treat the cell as blank.]

If a field takes a list, one cell holds all its items. Halogen splits the cell at each comma:php[ if the model casts the column to an array]. You may set another separator using :rust[`separator`]:go[`Separator`]:php[`separator`]. If an item contains the separator, put it in quotes, as in `"Tea, coffee", Milk`. An [export](exporting.md#calculating-a-value) writes such an item the same way.

### Finding a related record

A spreadsheet has the name of a category, but the product stores its key. :rust[`ImportColumn::relationship`]:go[A pointer through the relationship, as in `imports.NewColumn(&p.Category.Name)`,]:php[`ImportColumn::relationship`] looks up the category by its name:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/relationship]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/relationship]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Imports/Categories/ProductResource.php#resources/importing/relationship]{meta='title="app/Admin/ProductResource.php"'}

The form needs a [relationship select](../forms/relationship-select.md) for the category. If no category has that name, or several do, the row fails. In this example, :rust[`fallback`]:go[`Fallback`]:php[`fallback`] uses the "Uncategorized" category when none has it.

A product may also have several tags. :rust[`ImportColumn::belongs_to_many`]:go[`imports.NewBelongsToManyColumn`]:php[`ImportColumn::belongsToMany`] reads their names from one cell, as in `Kitchen, Gifts`, and finds each of them the same way. The form needs a [select of several related records](../forms/relationship-select.md#many-to-many-relationships) for the tags. The product ends up with exactly the tags in the cell, and a blank cell removes them all unless you add :rust[`ignore_blank_state`]:go[`IgnoreBlankState`]:php[`ignoreBlankState`].

### Filling a field that stores its own value

A plugin's field may keep its value outside the model, using a :rust[`RelatedValue`]:go[`form.RelatedValue`]:php[`RelatedValue`]. An import can fill it if the value knows how to read a cell.

:::rust
Set `IMPORTS` to `true` on the `RelatedValue` and implement `import`, which turns the text into a value. Then pass the field's name to `ImportColumn::related_value`.
:::

:::go
Implement `form.RelatedImporter` on the value. Its `Import` method turns the text into a value. Then pass the model's field, which is tagged `db:"-"`, to `imports.NewColumn` like any other.
:::

:::php
Implement the `ImportsValue` interface on the value. Its `import` method turns the text into a value. Then name the field with `input`, as in `ImportColumn::make($product->input('tag_slugs'))`.
:::

## Filling in values the file doesn't have

If the file leaves out a field that your table needs, you may give each created record a value using :rust[`fill_on_create`]:go[`FillOnCreate`]:php[`fillOnCreate`]. It doesn't change a record that already exists:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/fill]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/fill]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Imports/Fill/CustomerResource.php#resources/importing/fill]{meta='title="app/Admin/CustomerResource.php"'}

### Asking for the value

If the value differs from file to file, ask your team for it in the dialog. Declare the answers as a :rust[struct]:go[struct]:php[class that implements `Input`] and pass their fields to :rust[`options`]:go[`Options`]:php[`options`]. Then use an answer in :rust[`fill_on_create_with`]:go[`FillOnCreateFunc`]:php[`fillOnCreateUsing`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-4]{meta='title="src/admin/resources/customers.rs" preview="The Import dialog with a Discount slider under the file field."'}

::include[../../go/examples/shop/docs/resources/exports/imports/options/customers.go#resources/exports/imports-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Imports/Options/CustomerImportOptions.php#resources/exports/imports-4]{meta='title="app/Admin/CustomerImportOptions.php"'}

::include[../../php/examples/shop/docs/app/Imports/Options/CustomerResource.php#resources/exports/imports-4]{meta='title="app/Admin/CustomerResource.php"'}

An answer may also decide how to read a cell. :rust[Pass it to `cast_with_options`]:go[Pass it to `CastOptionsFunc`]:php[The function of `castUsing` receives the answers as its second argument]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/cast-options]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/cast-options]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Imports/Prices/PriceImportOptions.php#resources/importing/cast-options]{meta='title="app/Admin/PriceImportOptions.php"'}

::include[../../php/examples/shop/docs/app/Imports/Prices/ProductResource.php#resources/importing/cast-options]{meta='title="app/Admin/ProductResource.php"'}

:::go
If the form has fields that the model doesn't, use `ImportWithExtra` with the same input type as `FormWithExtra`. Set those fields using `FillOnCreate` or `FillOnCreateFunc`. They can't come from a column of the file.
:::

The fields can't include a file upload or the user's current password.

## Importing related records

A [relation manager](managing-relationships.md) has its own :rust[`import`]:go[`Import`]:php[`import`]. The rows belong to the owner your team has open, so the file needs no customer column:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-3]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/relation/orders.go#resources/exports/imports-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Imports/CustomerOrders.php#resources/exports/imports-3]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

:php[An import that creates records needs the manager to offer **Create**. If you set its `headerActions`, keep `CreateAction` in the list, or add `updateOnly` to the import. ]Each job looks the owner up again before it writes. If the person who started the import can't reach that customer by then, the job writes nothing.

## Deciding who can import

By default, a user who can create records can import them. An import that only updates asks for permission to list the records instead. To decide separately, add :rust[`import`]:go[an `Import` ability]:php[`import`] to the policy.

Halogen still checks each row. The user needs permission to create the record, or to update the one it matches.

## Understanding failed rows

A row that fails doesn't stop the others. The notification offers a CSV of the failed rows, with the reason beside each one. Your team can correct that file and import it. A single quote before a value such as `=1+1` keeps the spreadsheet from running it as a formula, and the import takes the quote off again.

If your database refuses a row or a hook fails on it, the file only says that something went wrong with it. The error goes to your log.

That file repeats the cells of the row, and a reason may quote one. If a column holds private data, leave it out of both using :rust[`sensitive`]:go[`Sensitive`]:php[`sensitive`], as the first example does for the phone number. If the import requires that column, your team adds it to the file again.

:::rust
If the worker stops halfway, the notification offers **Try again**. A second attempt skips the rows that are already written, so none is written twice. If your team cancels an import, those rows stay.
:::

:::go
If the worker stops halfway, the notification offers **Try again**. A second attempt skips the rows that are already written, so none is written twice. If your team cancels an import, those rows stay.
:::

:::php
If a job stops halfway, the queue runs it again, three times at most. Each attempt skips the rows that are already written, so none is written twice. If the last attempt fails too, the import stops and a notification says so. The written rows stay, and **Try again** in the notification goes on from there.
:::

:::rust
Let running imports finish before you rename or move the resource in your code. Halogen finds the rest of a run by the resource's path.
:::

## Limiting the file

By default, a file may be 20 MiB and have 10,000 rows, and each job writes 100 rows. You may change these limits:

- :rust[`max_bytes`]:go[`MaxBytes`]:php[`maxBytes`] sets the size of the file in bytes.
- :rust[`max_rows`]:go[`MaxRows`]:php[`maxRows`] sets the number of rows, at least one.
- :rust[`chunk_size`]:go[`ChunkSize`]:php[`chunkSize`] sets the rows that each job writes, at least one. Use fewer if each row takes long to write.
- :rust[`file_disk`]:go[`FileDisk`]:php[`fileDisk`] chooses the disk that holds the uploaded file. It must be private, since the files may hold personal data.

Here is an import with all four:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/limits]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/limits]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Imports/Limits/CustomerResource.php#resources/importing/limits]{meta='title="app/Admin/CustomerResource.php"'}

:php[PHP has limits of its own for an upload, `upload_max_filesize` and `post_max_size`. Raise both in `php.ini` if a file is larger than they allow. ]

Three other limits are fixed. A row may have 200 columns, and a cell may hold 32 KiB. A workbook may grow to ten times the file limit once it's unpacked.

## Available methods

These methods map a file to your records and control how it's written.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Button | `import`, `ImportAction` | `Import`, `ImportWithExtra`, `imports.New` | `import`, `Importer::make` | Offer an import above the list. |
| Header button | `add_import`, `add_import_with` | `NewImportAction` | `ImportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `columns`, `ImportColumn::new` | `imports.New`, `NewColumn` | `Importer::make`, `ImportColumn::make` | Choose the fields a file can fill. |
| Workbooks | The `xlsx` feature | `WorkbookImports` | `openspout/openspout` | Accept Excel files. |
| Name | `label` | `Label` | `label` | Change the name your team sees. |
| Other headers | `guess` | `Guess` | `guess` | List headers that mean the same. |
| Required column | `required_mapping` | `RequiredMapping` | `requiredMapping` | Refuse to start until this field has a column. |
| Example | `example` | `Example` | `example` | Add a value to the example file. |
| Encoding | `csv_encoding` | `CSVEncoding` | `csvEncoding` | Name the encoding of CSV files that aren't UTF-8. |
| Skipped rows | `header_offset` | `HeaderOffset` | `headerOffset` | Skip rows before the header. |
| Match | `resolve_record` | `ResolveRecord` | `resolveRecord` | Find the record that a row updates. |
| Updates only | `update_only` | `UpdateOnly` | `updateOnly` | Refuse rows that match nothing. |
| Conversion | `cast_with`, `cast_with_options` | `CastFunc`, `CastOptionsFunc` | `castUsing` | Convert the text of a cell. |
| Lists | `separator` | `Separator` | `separator` | Split a cell into items. |
| Blank cells | `ignore_blank_state` | `IgnoreBlankState` | `ignoreBlankState` | Keep the stored value. |
| Related record | `ImportColumn::relationship`, `fallback` | `NewColumn`, `Fallback` | `ImportColumn::relationship`, `fallback` | Find a related record by its title. |
| Several related records | `ImportColumn::belongs_to_many` | `NewBelongsToManyColumn` | `ImportColumn::belongsToMany` | Find related records by their titles. |
| Plugin's field | `ImportColumn::related_value` | `NewColumn`, `form.RelatedImporter` | `ImportsValue`, `input` | Fill a field that has its own `RelatedValue`. |
| Fixed value | `fill_on_create`, `fill_on_create_with` | `FillOnCreate`, `FillOnCreateFunc` | `fillOnCreate`, `fillOnCreateUsing` | Set a field on created records. |
| Questions | `options` | `Options` | `options` | Add fields to the dialog. |
| Private column | `sensitive` | `Sensitive` | `sensitive` | Leave a column out of the file of failed rows. |
| Limits | `max_bytes`, `max_rows`, `chunk_size` | `MaxBytes`, `MaxRows`, `ChunkSize` | `maxBytes`, `maxRows`, `chunkSize` | Limit the file and the size of each job. |
| Disk | `file_disk` | `FileDisk` | `fileDisk` | Choose where files are stored. |
