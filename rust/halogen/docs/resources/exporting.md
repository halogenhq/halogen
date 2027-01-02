# Exporting

Let your team download the records of a list as a CSV file, an Excel workbook or a format of your own.

## Introduction

An export downloads the records of a list as a file. It follows the search, filters and sort on the screen, so your team gets the records they see.

Use `export` on a resource to show an **Export** button above its list:

```rs title="src/admin/resources/products.rs" preview="The Export dialog over the products, with a checkbox for each column."
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn export(action: ExportAction<Product>) -> ExportAction<Product> {
        action
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name)
                .description(Product::sku)
                .searchable(),
            TextColumn::relationship(Product::category, Category::name)
                .label("Category"),
            TextColumn::new(Product::price).money("USD").sortable(),
            TextColumn::new(Product::stock).numeric(0).sortable(),
        ))
    }
}
```

By default, the file has the table's columns, except images. The dialog lets your team leave some out. A column with `toggleable_hidden_by_default` starts unchecked. If a user hides another column in the table, it stays checked in the dialog.

If you [choose the list's header buttons](listing-records.md) yourself, add the export button to them using `add_export`.

### Generating an export

The `make:halogen-exporter` command adds an export to the resource of a model:

```sh
laravel make:halogen-exporter Product
```

The export has the table's columns. To add others, [write them yourself](#adding-and-changing-columns). Add `--xlsx` to write an Excel workbook instead of a CSV.

## Adding and changing columns

If the file needs more than the table shows, you may add columns using `columns`:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.columns((
        ExportColumn::new(Product::sku).label("SKU"),
        ExportColumn::relationship(Product::category, Category::name)
            .label("Category"),
        ExportColumn::new(Product::price).prefix("$"),
        ExportColumn::new(Product::status).format_with(
            |status: ProductStatus| status.label().text().to_uppercase(),
        ),
        ExportColumn::sum(Product::order_items, OrderItem::quantity)
            .label("Units sold"),
        ExportColumn::new(Product::description).limit(200),
    ))
}
```

The table's columns come first, and yours follow in this order. If yours has the same name as a table column, it replaces that one.

A column takes its value from the record or, with `ExportColumn::relationship`, from a related record. These methods change how the value looks:

- `label` sets the header.
- `prefix` and `suffix` add text around the value.
- `limit` shortens a long text and ends it with `...`.

If a table column is hidden from some users with `visible_for`, those users can't export it either. A [translatable field](../panels/languages.md) becomes one column per language.

### Calculating a value

You may calculate a value that no column holds using `state_with`, which receives the record. If a value is a list, such as a product's tags, `separator` sets the text between its items:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.columns((
        ExportColumn::new(Product::name),
        ExportColumn::new(Product::stock)
            .label("To order")
            .state_with(|product: &Product| (10 - product.stock).max(0)),
        ExportColumn::relationship(Product::tags, Tag::name)
            .label("Tags")
            .separator("; "),
    ))
}
```

By default, the items are separated by a comma and a space. An item that contains the separator, or that starts with a quote, is written in quotes, as in `"Tea, coffee", Milk`. The pairs of a [key-value field](../forms/key-value.md) are written as JSON, which an [import](importing.md) reads.

To only change the text of a value, use `format_with`. It receives the value instead of the record, and runs once for each item of a list.

### Counting and adding up related records

A column may also sum up a relationship. `ExportColumn::count` writes the number of related records. `ExportColumn::sum` and `ExportColumn::avg` write the total or the average of one of their columns. `ExportColumn::max` and `ExportColumn::min` write its largest and its smallest value:

```rs title="src/admin/resources/customers.rs"
fn export(action: ExportAction<Customer>) -> ExportAction<Customer> {
    action.columns((
        ExportColumn::new(Customer::name),
        ExportColumn::count(Customer::orders).label("Orders"),
        ExportColumn::sum(Customer::orders, Order::total).label("Spent"),
        ExportColumn::avg(Customer::orders, Order::total).label("Average order"),
    ))
}
```

### Starting with no columns checked

If there are many columns and your team usually needs only a few, you may start with none checked using `without_default_selection`:

```rs title="src/admin/resources/products.rs" preview="The Export dialog over the products, with every column unchecked."
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.without_default_selection()
}
```

### Allowing formulas

A spreadsheet runs a cell that starts with `=`, `+`, `-` or `@` as a formula. A customer could type one into their name, and it would run on your team's computer. To prevent that, Halogen puts a single quote before such text in a CSV, and [an import](importing.md) takes it off again. It does the same for text that starts with a tab or a line break. A signed number such as `-5` stays as it is.

If a column only holds text that you control, you may turn this off using `without_formula_injection_protection`:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.columns([ExportColumn::new(Product::sku)
        .label("SKU")
        .without_formula_injection_protection()])
}
```

:::warning
Keep the protection on every column that a customer or a member of your team can fill in.
:::

## Asking for options

You may ask a question in the dialog and use the answer in the file. For example, a wholesale price list takes a discount off each price.

Declare the answers as a struct and pass their fields to `options`. Then read them in `format_with_options` or `state_with_options`:

```rs title="src/admin/resources/products.rs" preview="The Export dialog with a Discount field under the columns."
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct PriceListOptions {
    /// The percent that the list takes off each price, for a wholesale customer.
    pub discount: i32,
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn export(action: ExportAction<Product>) -> ExportAction<Product> {
        action
            .columns([ExportColumn::new(Product::price).format_with_options(
                |price: Decimal, options: &PriceListOptions| {
                    let factor =
                        Decimal::from(100 - options.discount) / Decimal::from(100);
                    (price * factor).round(2).to_string()
                },
            )])
            .options::<PriceListOptions>([TextInput::new(PriceListOptions::discount)
                .suffix("%")
                .required()
                .min_value(0)
                .max_value(50)
                .default(0)])
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required().max_length(255)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).searchable(),
            TextColumn::new(Product::price).money("USD"),
        ))
    }
}
```

The fields are validated before the export starts. They can't include a file upload or the user's current password.

## Choosing the format

By default, the file is a CSV that Excel can open. You may offer several formats using `formats`. The dialog then asks for one and starts with the first:

```rs title="src/admin/resources/products.rs" preview="The Export dialog with a choice between Excel and CSV."
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.formats((Xlsx, Csv))
}
```

A workbook keeps numbers as numbers, so your team can add them up without converting them. It always runs [in the background](#exporting-in-the-background).

Workbooks need the crate's `xlsx` feature, which is on by default.

### Writing your own format

If another system expects a format of its own, you may implement `ExportFormat`. This one writes a JSON object on each line:

```rs title="src/admin/exports/json_lines.rs"
use halogen::export::{ExportFormat, ExportedColumn};
use halogen::i18n::Label;
use laravel::storage::Bytes;
use laravel::stream::{BoxStream, TryStreamExt};
use serde_json::{Map, Value};

/// One JSON object a line, which the warehouse's stock system reads.
pub struct JsonLines;

impl ExportFormat for JsonLines {
    fn id(&self) -> &'static str {
        "json-lines"
    }

    fn label(&self) -> Option<Label> {
        Some("JSON Lines".into())
    }

    fn extension(&self) -> &'static str {
        "jsonl"
    }

    fn content_type(&self) -> &'static str {
        "application/jsonl"
    }

    fn write(
        &self,
        columns: Vec<ExportedColumn>,
        rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
    ) -> BoxStream<'static, laravel::Result<Bytes>> {
        let names: Vec<String> = columns
            .iter()
            .map(|column| column.name().to_owned())
            .collect();
        Box::pin(rows.map_ok(move |cells| {
            let line: Map<String, Value> = names.iter().cloned().zip(cells).collect();
            Bytes::from(format!("{}\n", Value::Object(line)))
        }))
    }
}
```

A format answers a few questions about its file:

- `id` identifies the format in the request. Write it in kebab case.
- `label` is the name that your team sees in the dialog.
- `extension` ends the file's name, without the dot.
- `content_type` tells the browser what kind of file it is.
- `is_streamed` says whether the file can download while it's written. Return `false` if it's only complete after the last record. The export then runs in the background.
- `write` receives the chosen columns and the rows, and writes the file.

Each `ExportedColumn` has a `name` that stays the same and a `label` in the user's language. Use the name for keys that another system reads.

If a spreadsheet will open the file, check `is_protected` on each column and add the single quote yourself.

Then offer the format like any other:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.formats((Csv, JsonLines))
}
```

## Exporting selected records

To let your team export only the rows they select, add `ExportBulkAction` to the toolbar:

```rs title="src/admin/resources/products.rs"
fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
}
```

It uses the same columns and formats, so the resource still needs its `export`.

## Exporting related records

A [relation manager](managing-relationships.md) has its own `export`. This one downloads the orders of the customer your team has open:

```rs title="src/admin/relation_managers/orders.rs"
fn export(action: ExportAction<Order>) -> ExportAction<Order> {
    action.columns((
        ExportColumn::new(Order::placed_at),
        ExportColumn::new(Order::total),
    ))
}
```

## Deciding who can export

By default, everyone who can list the records can export them. A file is easier to take away than a screen, so you may want a stricter rule. Add `export` to the policy:

```rs title="src/models/customer.rs"
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn export(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin exports the customers.")
        }
    }
}
```

## Exporting in the background

A short CSV downloads at once. A larger export runs on your [queue](../production/queues-and-files.md). A toast says that it's running, and turns into the link when the file is ready. The bell keeps the link too.

This needs [database notifications](../panels/notifications.md) on the panel. Without them, your team has to narrow a long list until it fits the limit. An export that always runs in the background, such as an Excel workbook, can't do without them. The panel then doesn't start.

If a worker stops halfway, such as during a deployment, the queue runs its job again, three times at most. Your team always gets the file, or a message that the export failed.

### Changing the limits

By default, an export with more than 50,000 records moves to the background. You may change this number using `max_rows`.

A direct download stops after five minutes, and the browser marks it as failed. You may change this time, using `timeout`:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.max_rows(10_000).timeout(2.minutes())
}
```

### Always using the queue

You may send every export to the queue using `queued`. To store the finished files on another disk than the panel's, use `file_disk`:

```rs title="src/admin/resources/products.rs"
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.queued().file_disk("exports")
}
```

Halogen checks the user's permissions again before it writes the file, and only they can download it.

The export first notes which records the file will have, and in which order. It reads their values afterwards, so the file may include a change made in between.

:::warning
Use a private disk. On a public disk, anyone with the file's address can download it. The panel refuses to start with one, unless you call `allow_public_files_disk`.
:::

## Available methods

These methods choose what a file holds and how your team gets it.

| Option | Method | Does |
|---|---|---|
| Button | `export`, `ExportAction` | Offer an export above the list. |
| Header button | `add_export`, `add_export_with` | Keep the button in a header of your own, with [your own words](../actions/built-in-actions.md#customizing-a-built-in-action). |
| Columns | `columns`, `ExportColumn::new` | Add columns, or replace those of the table. |
| Related value | `ExportColumn::relationship` | Write a column of a related record. |
| Totals | `ExportColumn::count`, `sum`, `avg`, `max`, `min` | Count or add up related records, or write their largest or smallest value. |
| Header | `label` | Change the column's header. |
| Value | `state_with`, `state_with_options` | Calculate the value from the record. |
| Text | `format_with`, `format_with_options` | Change the text of the value. |
| Added text | `prefix`, `suffix` | Add text before or after the value. |
| Length | `limit` | Shorten a long text. |
| Lists | `separator` | Set the text between items. |
| Formulas | `without_formula_injection_protection` | Let a cell start a formula. |
| Checked columns | `without_default_selection` | Start with no columns checked. |
| Questions | `options` | Add fields to the dialog. |
| Formats | `formats`, `Csv`, `Xlsx` | Choose the formats to offer. |
| Own format | `ExportFormat` | Write another kind of file. |
| Selection | `ExportBulkAction` | Export the selected rows. |
| Limits | `max_rows`, `timeout` | Limit a direct download. |
| Queue | `queued` | Always export in the background. |
| Disk | `file_disk` | Choose where finished files are stored. |
