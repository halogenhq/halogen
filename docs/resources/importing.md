---
title: Importing
description: Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.
type: how-to
related:
  - resources/exporting
  - resources/lifecycle-hooks
  - production/queues-and-files
  - panels/notifications
filament: Importer
---

## Introduction

An import reads a spreadsheet and writes each of its rows as a record. Your team uploads the file, checks which column goes to which field and starts the import. It runs in the background, and a notification tells them when it ends.

Each row goes through the resource's form, so it follows the same validation as a record your team types in. The policy and the [lifecycle hooks](lifecycle-hooks.md) apply too.

## Preparing the application

An import runs as a workflow on your queue. It needs a few tables, so run the installer and then migrate:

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

Add the migration it prints to your migration list, together with `queue.CreateTables` and `workflow.CreateTables`. Then run `laravel migrate`.
:::

You also need a running [queue worker](../production/queues-and-files.md) and [database notifications](../panels/notifications.md) on the panel.

## Adding an import

The `make:halogen-importer` command writes an import from the fields of the resource's form:

```sh
laravel make:halogen-importer Customer
```

An import lists the columns it can read. Add it to the resource using :rust[`import`]:go[`Import`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-1]{meta='title="src/admin/resources/customers.rs" preview="The Import dialog over the customers, with a field to choose a file."'}

::include[../../go/examples/shop/docs/resources/exports/imports/customers/customers.go#resources/exports/imports-1]{meta='title="admin/customers.go"'}

An **Import** button appears above the list. If you [choose the header buttons](listing-records.md) yourself, add it to them using :rust[`add_import`]:go[`NewImportAction`].

Every column needs a field in the resource's form, because the form validates the value.

A CSV file may separate its values with commas, semicolons, tabs or bars.

### Reading Excel workbooks

Your team may also upload an Excel workbook. Halogen reads its first sheet.

:::rust
This needs the crate's `xlsx` feature, which is on by default.
:::

:::go
The reader is a package of its own, so an application that only reads CSV leaves the Excel library out. Call `WorkbookImports(xlsx.Reader{})` on the panel, with `xlsx` from `halogenhq.dev/halogen/imports/xlsx`.
:::

## Matching the file's headers

Halogen compares each header with the field's label and name, and fills in the matches it finds. Your team can correct them before the import starts. These methods help with that step:

- :rust[`required_mapping`]:go[`RequiredMapping`] refuses to start until your team matches this field to one of the file's columns.
- :rust[`guess`]:go[`Guess`] lists other headers that mean the same, such as "E-mail".
- :rust[`label`]:go[`Label`] changes the name that your team sees.
- :rust[`example`]:go[`Example`] puts a value in the example file that the dialog offers.

A [translatable field](../panels/languages.md) becomes one column per language, such as `name_en`. Only the first language keeps the required match and the example. None of them uses the other headers you listed.

If the file starts with a title or a note, skip those rows using :rust[`header_offset`]:go[`HeaderOffset`]. Blank rows don't count.

## Updating existing records

By default, each row creates a record. To update the ones you have, name a column that identifies them using :rust[`resolve_record`]:go[`ResolveRecord`]. In the first example, a row with a known email updates that customer, and any other row creates one.

:::warning
Add a unique index to that column. Without it, two rows that run at the same time could create the same customer twice.
:::

A supplier's price list should never add a product. To refuse the rows that match nothing, add :rust[`update_only`]:go[`UpdateOnly`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/products.go#resources/exports/imports-2]{meta='title="admin/products.go"'}

By default, a blank cell clears the field. Here, :rust[`ignore_blank_state`]:go[`IgnoreBlankState`] keeps the stock that the store already has.

## Converting a cell

Files rarely write a value the way your database does. You may convert the text of a cell using :rust[`cast_with`]:go[`CastFunc`]. In the previous example, it turns `1.299,50` into `1299.50` before the form validates it. :rust[Return `None` to treat the cell as blank.]:go[Return an empty string to treat the cell as blank.]

If a field takes a list, one cell holds all its items. Halogen splits the cell at each comma. You may set another separator using :rust[`separator`]:go[`Separator`].

### Finding a related record

A spreadsheet names a category, but the product stores its key. Use :rust[`ImportColumn::relationship`]:go[`NewRelationshipColumn`] to look up the category by its name:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/relationship]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/relationship]{meta='title="admin/products.go"'}

The form needs a [relationship select](../forms/relationship-select.md) for the category. If no category has that name, the row fails. In this example, :rust[`fallback`]:go[`Fallback`] uses the "Uncategorized" category instead.

### Filling a field that stores its own value

A plugin's field may keep its value outside the model, using a :rust[`RelatedValue`]:go[`form.RelatedValue`]. An import can fill it if the value knows how to read a cell.

:::rust
Set `IMPORTS` to `true` on the `RelatedValue` and implement `import`, which turns the text into a value. Then pass the field's name to `ImportColumn::related_value`.
:::

:::go
Implement `form.RelatedImporter` on the value. Its `Import` method turns the text into a value. Then pass the model's field, which is tagged `db:"-"`, to `imports.NewColumn` like any other.
:::

## Filling in values the file doesn't have

A file may leave out a field that your table needs. You may give each created record a value using :rust[`fill_on_create`]:go[`FillOnCreate`]. It doesn't change a record that already exists:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/fill]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/fill]{meta='title="admin/customers.go"'}

### Asking for the value

If the value differs from file to file, ask your team for it in the dialog. Declare the answers as a struct and pass their fields to :rust[`options`]:go[`Options`]. Then use an answer in :rust[`fill_on_create_with`]:go[`FillOnCreateFunc`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-4]{meta='title="src/admin/resources/customers.rs" preview="The Import dialog with a Discount slider under the file field."'}

::include[../../go/examples/shop/docs/resources/exports/imports/options/customers.go#resources/exports/imports-4]{meta='title="admin/customers.go"'}

An answer may also decide how to read a cell. Pass it to :rust[`cast_with_options`]:go[`CastOptionsFunc`]:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/cast-options]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/cast-options]{meta='title="admin/products.go"'}

:::go
If the form has fields that the model doesn't, use `ImportWithExtra` with the same input type as `FormWithExtra`. Set those fields using `FillOnCreate` or `FillOnCreateFunc`. They can't come from a column of the file.
:::

## Importing related records

A [relation manager](managing-relationships.md) has its own :rust[`import`]:go[`Import`]. The rows belong to the owner your team has open, so the file needs no customer column:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/exports/imports-3]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/relation/orders.go#resources/exports/imports-3]{meta='title="admin/orders.go"'}

Each job looks the owner up again before it writes. If the person who started the import can't reach that customer any more, the job writes nothing.

## Deciding who can import

By default, a user who can create records can import them. An import that only updates asks for permission to list the records instead. You may decide separately by adding :rust[`import`]:go[an `Import` ability] to the policy.

Halogen still checks each row. The user needs permission to create the record, or to update the one it matches.

## Understanding failed rows

A row that fails doesn't stop the others. The notification offers a CSV of the failed rows, with the reason beside each one. Your team can correct that file and import it.

That file repeats the cells of the row. If a column holds private data, blank its cells using :rust[`sensitive`]:go[`Sensitive`], as the first example does for the phone number. The header stays in the file.

If the worker stops halfway, the notification offers **Try again**. Halogen saves each row together with a note that the row is done. A second attempt skips those rows, so none is written twice. If your team cancels an import, the rows already written stay.

:::rust
Let running imports finish before you rename or move an importing resource. Halogen finds the rest of a run by the resource's path in your code.
:::

## Limiting the file

By default, a file may be 20 MiB and have 10,000 rows, and each job writes 100 rows. You may change these limits:

- :rust[`max_bytes`]:go[`MaxBytes`] sets the size of the file in bytes.
- :rust[`max_rows`]:go[`MaxRows`] sets the number of rows. It must be at least one.
- :rust[`chunk_size`]:go[`ChunkSize`] sets the rows that each job writes. It must be at least one too.
- :rust[`file_disk`]:go[`FileDisk`] chooses the disk that holds the uploaded file.

Here is an import with all four:

::include[../../rust/examples/shop/docs/resources-data/src/exports.rs#resources/importing/limits]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/exports/imports/update/columns.go#resources/importing/limits]{meta='title="admin/customers.go"'}

Use smaller chunks if each row takes long to write. The disk must be private, since the files may hold personal data.

Three other limits are fixed. A row may have 200 columns, and a cell may hold 32 KiB. A workbook may grow to ten times the file limit once it's unpacked.

## Available methods

These methods map a file to your records and control how it's written.

| Option | Rust | Go | Does |
|---|---|---|---|
| Button | `import`, `ImportAction` | `Import`, `ImportWithExtra`, `imports.New` | Offer an import above the list. |
| Header button | `add_import`, `add_import_with` | `NewImportAction` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `columns`, `ImportColumn::new` | `imports.New`, `NewColumn` | Choose the fields a file can fill. |
| Workbooks | The `xlsx` feature | `WorkbookImports` | Accept Excel files. |
| Name | `label` | `Label` | Change the name your team sees. |
| Other headers | `guess` | `Guess` | List headers that mean the same. |
| Required column | `required_mapping` | `RequiredMapping` | Refuse to start until this field has a column. |
| Example | `example` | `Example` | Add a value to the example file. |
| Skipped rows | `header_offset` | `HeaderOffset` | Skip rows before the header. |
| Match | `resolve_record` | `ResolveRecord` | Find the record that a row updates. |
| Updates only | `update_only` | `UpdateOnly` | Refuse rows that match nothing. |
| Conversion | `cast_with`, `cast_with_options` | `CastFunc`, `CastOptionsFunc` | Convert the text of a cell. |
| Lists | `separator` | `Separator` | Split a cell into items. |
| Blank cells | `ignore_blank_state` | `IgnoreBlankState` | Keep the stored value. |
| Related record | `ImportColumn::relationship`, `fallback` | `NewRelationshipColumn`, `Fallback` | Find a related record by its title. |
| Plugin's field | `ImportColumn::related_value` | `NewColumn`, `form.RelatedImporter` | Fill a field that has its own `RelatedValue`. |
| Fixed value | `fill_on_create`, `fill_on_create_with` | `FillOnCreate`, `FillOnCreateFunc` | Set a field on created records. |
| Questions | `options` | `Options` | Add fields to the dialog. |
| Private column | `sensitive` | `Sensitive` | Blank a column in the file of failed rows. |
| Limits | `max_bytes`, `max_rows`, `chunk_size` | `MaxBytes`, `MaxRows`, `ChunkSize` | Limit the file and the size of each job. |
| Disk | `file_disk` | `FileDisk` | Choose where files are stored. |
