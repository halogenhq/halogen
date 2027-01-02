# Importing

Let your team add and update records from a CSV file or an Excel workbook, with the same rules as the form.

## Introduction

An import reads a spreadsheet and writes each of its rows as a record. Your team uploads the file, checks which column goes to which field and starts the import. It runs in the background. A toast [shows the progress](../actions/queued-actions.md#following-and-cancelling-a-run), and a notification tells them how it ended.

Each row follows the same validation as a record that your team types into the form. The policy and the [lifecycle hooks](lifecycle-hooks.md) apply too.

## Preparing the application

An import runs as a workflow on your queue. It needs a few tables, so run the installer and then migrate:

```sh
laravel halogen:install --imports
laravel migrate
```

If the installer warns that the queue's tables are missing, add a migration with `laravel::queue::tables!()` before you migrate.

You also need a running [queue worker](../production/queues-and-files.md) and [database notifications](../panels/notifications.md) on the panel.

## Adding an import

The `make:halogen-importer` command writes an import from the fields of the resource's form:

```sh
laravel make:halogen-importer Customer
```

An import lists the columns it can read. Add it to the resource using `import`:

```rs title="src/admin/resources/customers.rs" preview="The Import dialog over the customers, with a field to choose a file."
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
        action
            .columns([
                ImportColumn::new(Customer::name)
                    .required_mapping()
                    .example("Olivia Martin"),
                ImportColumn::new(Customer::email)
                    .required_mapping()
                    .guess(["E-mail", "Email address"])
                    .example("olivia@example.com"),
                ImportColumn::new(Customer::phone)
                    .sensitive()
                    .ignore_blank_state(),
                ImportColumn::new(Customer::country)
                    .required_mapping()
                    .example("Canada"),
            ])
            .resolve_record(Customer::email)
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).searchable(),
            TextColumn::new(Customer::email),
        ))
    }
}
```

An **Import** button appears above the list. If you [choose the header buttons](listing-records.md) yourself, add it to them using `add_import`.

Every column needs a field in the resource's form, because the form validates the value.

A CSV file may separate its values with commas, semicolons, tabs or bars. If a quoted value never closes, or text follows its closing quote, Halogen refuses the file before it writes a record. A quote inside a value without quotes is plain text, as in `5" pipe`.

Halogen reads a CSV file as UTF-8, or as UTF-16 if it starts with a byte order mark. If the file is neither, Halogen reads it as Windows-1252, which Excel saves in Western Europe. If your files come from a program that uses another encoding, name it using `csv_encoding`:

```rs title="src/admin/resources/customers.rs"
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([
            ImportColumn::new(Customer::name).required_mapping(),
            ImportColumn::new(Customer::email).required_mapping(),
        ])
        .csv_encoding("windows-1250")
}
```

Use a name from the [WHATWG Encoding Standard](https://encoding.spec.whatwg.org/#names-and-labels), such as `windows-1250` for Polish, `windows-1258` for Vietnamese or `shift_jis` for Japanese. UTF-8 files still work, so one import can take both. If a file has a byte that the encoding doesn't know, Halogen refuses it.

### Reading Excel workbooks

Your team may also upload an Excel workbook. Halogen reads its first sheet.

This needs the crate's `xlsx` feature, which is on by default.

## Matching the file's headers

Halogen compares each header with the field's label and name, and fills in the matches it finds. Your team can correct them before the import starts. If the file has a header twice, an import that reads it asks your team to rename one. These methods help with that step:

- `required_mapping` refuses to start until your team matches this field to one of the file's columns.
- `guess` lists other headers that mean the same, such as "E-mail".
- `label` changes the name that your team sees.
- `example` puts a value in the example file that the dialog offers.

A [translatable field](../panels/languages.md) becomes one column per language, such as `name_en`. Only the first language keeps the required match and the example. None of them uses the other headers you listed.

If the file starts with a title or a note, skip those rows using `header_offset`. Blank rows don't count.

## Updating existing records

By default, each row creates a record. To update the records you have, name a column that identifies them using `resolve_record`. In the first example, a row with a known email updates that customer, and any other row creates one. If several records have the same value, the row fails.

:::warning
Add a unique index to that column. Without it, two rows that run at the same time could create the same customer twice.
:::

Some files should only update. For example, a supplier's price list should never add a product. To refuse the rows that match nothing, add `update_only`:

```rs title="src/admin/resources/products.rs"
/// The supplier's price list, which writes `1.299,50` for 1,299.50.
fn import(action: ImportAction<Product>) -> ImportAction<Product> {
    action
        .columns([
            ImportColumn::new(Product::sku)
                .label("SKU")
                .required_mapping()
                .guess(["Item number"]),
            ImportColumn::new(Product::price)
                .cast_with(|cell| Some(cell.replace('.', "").replace(',', "."))),
            ImportColumn::new(Product::stock)
                .guess(["Available", "Qty"])
                .ignore_blank_state(),
        ])
        .resolve_record(Product::sku)
        .update_only()
        .header_offset(2)
}
```

By default, a blank cell clears the field. Here, `ignore_blank_state` keeps the stock that the store already has.

## Converting a cell

Halogen reads a cell the way your team writes it in the form:

- A toggle or a checkbox takes `yes`, `on`, `true` or `1`, and `no`, `off`, `false` or `0`, in any case.
- A field with options takes the value that you save or the label that your team sees, in any case. If two options have that label, the row fails. A select that loads its options as your team types, or that lists [countries, currencies, languages or time zones](../forms/select.md#countries-currencies-languages-and-time-zones), takes the value alone.
- A field that [saves its amount in cents](../forms/text-input.md#saving-amounts-in-cents) takes the amount itself. For $19.99, the file has `19.99`. An amount with too many decimals, such as `19.999`, fails its row.
- A date and time, such as `2026-12-07 16:05`, is in the time zone of the person who imports the file, or in [the field's own](../forms/date-time-picker.md#timezone). A time with an offset, such as `2026-12-07T16:05:00+07:00`, keeps it.
- A [key-value field](../forms/key-value.md) takes its pairs as JSON, such as `{"Color": "Red", "Size": "M"}`. Pairs in an order are a list, such as `[["Color", "Red"], ["Size", "M"]]`.

If a file writes a value in another way, you may convert the text of a cell using `cast_with`. In the previous example, it turns `1.299,50` into `1299.50` before the form validates it. Return `None` to treat the cell as blank.

If a field takes a list, one cell holds all its items. Halogen splits the cell at each comma. You may set another separator using `separator`. If an item contains the separator, put it in quotes, as in `"Tea, coffee", Milk`. An [export](exporting.md#calculating-a-value) writes such an item the same way.

### Finding a related record

A spreadsheet has the name of a category, but the product stores its key. `ImportColumn::relationship` looks up the category by its name:

```rs title="src/admin/resources/products.rs"
fn import(action: ImportAction<Product>) -> ImportAction<Product> {
    action.columns([
        ImportColumn::new(Product::name).required_mapping(),
        ImportColumn::relationship(Product::category_id, Category::name)
            .label("Category")
            .fallback("Uncategorized"),
        ImportColumn::belongs_to_many(Product::tags, Tag::name),
    ])
}
```

The form needs a [relationship select](../forms/relationship-select.md) for the category. If no category has that name, or several do, the row fails. In this example, `fallback` uses the "Uncategorized" category when none has it.

A product may also have several tags. `ImportColumn::belongs_to_many` reads their names from one cell, as in `Kitchen, Gifts`, and finds each of them the same way. The form needs a [select of several related records](../forms/relationship-select.md#many-to-many-relationships) for the tags. The product ends up with exactly the tags in the cell, and a blank cell removes them all unless you add `ignore_blank_state`.

### Filling a field that stores its own value

A plugin's field may keep its value outside the model, using a `RelatedValue`. An import can fill it if the value knows how to read a cell.

Set `IMPORTS` to `true` on the `RelatedValue` and implement `import`, which turns the text into a value. Then pass the field's name to `ImportColumn::related_value`.

## Filling in values the file doesn't have

If the file leaves out a field that your table needs, you may give each created record a value using `fill_on_create`. It doesn't change a record that already exists:

```rs title="src/admin/resources/customers.rs"
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([
            ImportColumn::new(Customer::name).required_mapping(),
            ImportColumn::new(Customer::email).required_mapping(),
        ])
        .resolve_record(Customer::email)
        .fill_on_create(Customer::country, "Canada")
}
```

### Asking for the value

If the value differs from file to file, ask your team for it in the dialog. Declare the answers as a struct and pass their fields to `options`. Then use an answer in `fill_on_create_with`:

```rs title="src/admin/resources/customers.rs" preview="The Import dialog with a Discount slider under the file field."
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CustomerImportOptions {
    /// The percent off every order of the customers that the file adds.
    pub discount: i32,
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
        action
            .columns([
                ImportColumn::new(Customer::name).required_mapping(),
                ImportColumn::new(Customer::email).required_mapping(),
                ImportColumn::new(Customer::country).required_mapping(),
            ])
            .resolve_record(Customer::email)
            .fill_on_create_with(
                Customer::discount,
                |options: &CustomerImportOptions| options.discount,
            )
            .options::<CustomerImportOptions>([Slider::new(
                CustomerImportOptions::discount,
            )
            .max_value(30)
            .step(5)
            .helper_text(
                "Percent off every order of the customers that the file adds.",
            )])
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
            Slider::new(Customer::discount).max_value(30).step(5),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).searchable()])
    }
}
```

An answer may also decide how to read a cell. Pass it to `cast_with_options`:

```rs title="src/admin/resources/products.rs"
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct PriceImportOptions {
    /// Whether the file writes 1.299,50 for 1,299.50.
    pub decimal_comma: bool,
}

fn import(action: ImportAction<Product>) -> ImportAction<Product> {
    action
        .columns([
            ImportColumn::new(Product::sku).required_mapping(),
            ImportColumn::new(Product::price).cast_with_options(
                |cell, options: &PriceImportOptions| {
                    Some(if options.decimal_comma {
                        cell.replace('.', "").replace(',', ".")
                    } else {
                        cell.replace(',', "")
                    })
                },
            ),
        ])
        .resolve_record(Product::sku)
        .options::<PriceImportOptions>([Toggle::new(
            PriceImportOptions::decimal_comma,
        )])
}
```

The fields can't include a file upload or the user's current password.

## Importing related records

A [relation manager](managing-relationships.md) has its own `import`. The rows belong to the owner your team has open, so the file needs no customer column:

```rs title="src/admin/relation_managers/orders.rs"
fn import(action: ImportAction<Order>) -> ImportAction<Order> {
    action.columns([
        ImportColumn::new(Order::number).required_mapping(),
        ImportColumn::new(Order::total).required_mapping(),
        ImportColumn::new(Order::shipping_country).required_mapping(),
        ImportColumn::new(Order::placed_at).required_mapping(),
    ])
}
```

Each job looks the owner up again before it writes. If the person who started the import can't reach that customer by then, the job writes nothing.

## Deciding who can import

By default, a user who can create records can import them. An import that only updates asks for permission to list the records instead. To decide separately, add `import` to the policy.

Halogen still checks each row. The user needs permission to create the record, or to update the one it matches.

## Understanding failed rows

A row that fails doesn't stop the others. The notification offers a CSV of the failed rows, with the reason beside each one. Your team can correct that file and import it. A single quote before a value such as `=1+1` keeps the spreadsheet from running it as a formula, and the import takes the quote off again.

If your database refuses a row or a hook fails on it, the file only says that something went wrong with it. The error goes to your log.

That file repeats the cells of the row, and a reason may quote one. If a column holds private data, leave it out of both using `sensitive`, as the first example does for the phone number. If the import requires that column, your team adds it to the file again.

If the worker stops halfway, the notification offers **Try again**. A second attempt skips the rows that are already written, so none is written twice. If your team cancels an import, those rows stay.

Let running imports finish before you rename or move the resource in your code. Halogen finds the rest of a run by the resource's path.

## Limiting the file

By default, a file may be 20 MiB and have 10,000 rows, and each job writes 100 rows. You may change these limits:

- `max_bytes` sets the size of the file in bytes.
- `max_rows` sets the number of rows, at least one.
- `chunk_size` sets the rows that each job writes, at least one. Use fewer if each row takes long to write.
- `file_disk` chooses the disk that holds the uploaded file. It must be private, since the files may hold personal data.

Here is an import with all four:

```rs title="src/admin/resources/customers.rs"
fn import(action: ImportAction<Customer>) -> ImportAction<Customer> {
    action
        .columns([ImportColumn::new(Customer::email).required_mapping()])
        .max_bytes(5 * 1024 * 1024)
        .max_rows(2_000)
        .chunk_size(50)
        .file_disk("imports")
}
```



Two other limits are fixed. A row may have 200 columns. A workbook may grow to ten times the file limit once it's unpacked.

## Available methods

These methods map a file to your records and control how it's written.

| Option | Method | Does |
|---|---|---|
| Button | `import`, `ImportAction` | Offer an import above the list. |
| Header button | `add_import`, `add_import_with` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `columns`, `ImportColumn::new` | Choose the fields a file can fill. |
| Workbooks | The `xlsx` feature | Accept Excel files. |
| Name | `label` | Change the name your team sees. |
| Other headers | `guess` | List headers that mean the same. |
| Required column | `required_mapping` | Refuse to start until this field has a column. |
| Example | `example` | Add a value to the example file. |
| Encoding | `csv_encoding` | Name the encoding of CSV files that aren't UTF-8. |
| Skipped rows | `header_offset` | Skip rows before the header. |
| Match | `resolve_record` | Find the record that a row updates. |
| Updates only | `update_only` | Refuse rows that match nothing. |
| Conversion | `cast_with`, `cast_with_options` | Convert the text of a cell. |
| Lists | `separator` | Split a cell into items. |
| Blank cells | `ignore_blank_state` | Keep the stored value. |
| Related record | `ImportColumn::relationship`, `fallback` | Find a related record by its title. |
| Several related records | `ImportColumn::belongs_to_many` | Find related records by their titles. |
| Plugin's field | `ImportColumn::related_value` | Fill a field that has its own `RelatedValue`. |
| Fixed value | `fill_on_create`, `fill_on_create_with` | Set a field on created records. |
| Questions | `options` | Add fields to the dialog. |
| Private column | `sensitive` | Leave a column out of the file of failed rows. |
| Limits | `max_bytes`, `max_rows`, `chunk_size` | Limit the file and the size of each job. |
| Disk | `file_disk` | Choose where files are stored. |
