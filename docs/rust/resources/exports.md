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

Export the records that the list matches, or those a user selected, as a CSV file, an Excel workbook or a format of your own, within the same access boundary as the list.

Configure the [List page](list-page.md) first. [Authorization](../concepts/authorization.md) explains why the export's checks don't end when its dialog opens.

## Offer an export

Declare an export over the table's columns:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::export::ExportAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn export(action: ExportAction<Product>) -> ExportAction<Product> {
        action
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((
            TextColumn::new(Product::name).description(Product::sku).searchable(),
            TextColumn::relationship(Product::category, Category::name).label("Category"),
            TextColumn::new(Product::price).money("USD").sortable(),
            TextColumn::new(Product::stock).numeric(0).sortable(),
        ))
    }
}
# fn main() {}
```

The **Export** button opens a dialog with the visible columns checked and the count of matching records. The search, the filters, the tab and the sort decide which records the file holds and in what order. The table's formatting carries into the file, while screen decorations such as truncation and icons don't become cell content.

`make:halogen-exporter Product` adds the function. `--generate` offers the model's other columns that aren't secret, and `--xlsx` offers a workbook.

## Select data and formatting

Override the columns that the table gives:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasLabel;
use halogen::export::{ExportAction, ExportColumn};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, OrderItem, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn export(action: ExportAction<Product>) -> ExportAction<Product> {
        action.columns((
            ExportColumn::new(Product::sku).label("SKU"),
            ExportColumn::relationship(Product::category, Category::name)
                .label("Category"),
            ExportColumn::new(Product::price).prefix("$"),
            ExportColumn::new(Product::status)
                .format_with(|status: ProductStatus| status.label().to_uppercase()),
            ExportColumn::sum(Product::order_items, OrderItem::quantity)
                .label("Units sold"),
            ExportColumn::new(Product::description).limit(200),
        ))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

| Column method | Purpose |
|---|---|
| `new` | Reads a typed model column. |
| `relationship` | Reads related values, joining a to-many relation's. |
| `count`, `sum`, `avg` | Compute related aggregates. |
| `state_with` | Computes a value from `&Product`. |
| `format_with` | Formats a typed value, each item of a list. |
| `label` | Sets the header, as words or a catalog key. |
| `prefix`, `suffix`, `separator`, `limit` | Format values that aren't empty, and lists. |

A value that looks like a formula gets a leading quote, so that a spreadsheet shows it as text rather than running it. Use `without_formula_injection_protection()` only on a column whose content you trust. A column that the user can't see stays out of the file.

`without_default_selection()` starts with no column checked. The file keeps the declared order of its columns, whatever order the user checked them in.

## Offer workbook output

`ExportAction::formats` lists the formats that the dialog offers, in order of preference. It takes one format, an array of one kind or a tuple of different kinds:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Product, ProductPolicy};
use halogen::export::{Csv, ExportAction, Xlsx};

# #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
# impl ProductResource {
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.formats((Xlsx, Csv))
}
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((TextInput::new(Product::name).required().max_length(255),))
#     }
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name).searchable(),))
#     }
# }
# fn main() {}
```

`Csv` alone is the default. The dialog picks the first format until the user chooses another, and offers a format listed twice once. An empty list panics at boot.

`Xlsx` comes with the `xlsx` feature, which is on by default. A workbook always queues, since its archive must be whole before anyone downloads it. It writes through bounded temporary storage and goes on to more sheets as it needs them.

## Write a format of your own

Implement `ExportFormat` for a kind of file that Halogen doesn't write, such as JSON Lines for the warehouse's stock system:

```rust,standalone_crate {title="src/admin/exports/json_lines.rs"}
# use app::*;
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
        let names: Vec<String> =
            columns.iter().map(|column| column.name().to_owned()).collect();
        Box::pin(rows.map_ok(move |cells| {
            let line: Map<String, Value> = names.iter().cloned().zip(cells).collect();
            Bytes::from(format!("{}\n", Value::Object(line)))
        }))
    }
}
# fn main() {}
```

`write` receives the columns that the user checked, in the file's order, and the rows as Halogen reads them, one cell for each column. A number that its column writes unformatted stays a number, and every other cell is its text as the table shows it. Return the file's bytes as you write them: a streamed export sends them as they come and a queued one writes them to the files disk, so neither holds the whole file in memory. `ExportedColumn::label` gives each column's header in the request's locale, and `is_protected` says whether its cells that look like formulas need the protection that `Csv` gives them.

The `id` is kebab case and names the format in the dialog's request; `formats` panics at boot on any other spelling. The renderer names `csv` and `xlsx` itself, and the dialog shows your `label` for any other format, as words or a catalog key. A format whose file can't be sent as it is written returns `false` from `is_streamed`, and its exports always queue, as workbooks do.

Offer it beside the built-in formats:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Product, ProductPolicy};
# mod exports {
#     use halogen::export::{ExportFormat, ExportedColumn};
#     use laravel::storage::Bytes;
#     use laravel::stream::BoxStream;
#     use serde_json::Value;
#     pub struct JsonLines;
#     impl ExportFormat for JsonLines {
#         fn id(&self) -> &'static str {
#             "json-lines"
#         }
#         fn extension(&self) -> &'static str {
#             "jsonl"
#         }
#         fn content_type(&self) -> &'static str {
#             "application/jsonl"
#         }
#         fn write(
#             &self,
#             _columns: Vec<ExportedColumn>,
#             _rows: BoxStream<'static, laravel::Result<Vec<Value>>>,
#         ) -> BoxStream<'static, laravel::Result<Bytes>> {
#             Box::pin(laravel::stream::empty())
#         }
#     }
# }
use halogen::export::{Csv, ExportAction};

use crate::exports::JsonLines;

# #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
# impl ProductResource {
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.formats((Csv, JsonLines))
}
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((TextInput::new(Product::name).required().max_length(255),))
#     }
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name).searchable(),))
#     }
# }
# fn main() {}
```

A plugin crate ships a format the same way, and an application offers it with the plugin's type in its tuple. A queued file is served under the media type of the format that wrote it, and a file whose format is missing from the export's list takes the media type of its extension.

## Bound large exports

A CSV file streams as UTF-8 with a byte order mark, reading 500 records at a time. The default cap is 50,000 rows and the timeout five minutes; set `max_rows` and `timeout` for your workload.

An export that is `queued()`, a format that can't stream and a list above the cap run as queued jobs, and a database notification links the user who asked to the file. Without the panel's database notifications, an export that needs the queue fails the boot, and a stream above the cap is refused until the user narrows the list.

The plan freezes the matching keys, in the list's order, in files of 10,000. Each job reads its range under the panel and the tenant of the request, authorizes again and skips the records that were deleted or left the list since. Records added after the export started stay out, and a record whose sort value changes isn't written twice. A last callback assembles the file and notifies the user.

## Export selected records

Register the bulk action:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::export::ExportAction;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Product, ProductPolicy};
use halogen::action::{BulkActions, DeleteBulkAction};
use halogen::export::ExportBulkAction;

# #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
# impl ProductResource {
#     fn export(action: ExportAction<Product>) -> ExportAction<Product> {
#         action
#     }
fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions.add::<ExportBulkAction>().add::<DeleteBulkAction>()
}
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((TextInput::new(Product::name).required().max_length(255),))
#     }
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name).searchable(),))
#     }
# }
# fn main() {}
```

A selection keeps to the list's query. Selecting every match leaves out the records that the user unchecked. The toolbar's export replaces the header's button, and a header of your own keeps `add_export()` where it wants one. An export that the resource doesn't configure, a place that can't show it, and a configured export that no place shows fail the boot.

## Authorize every stage

The optional `export` ability narrows `view_any`:

```rust,standalone_crate {title="src/models/customer.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::User;

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn export(user: &User) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin exports the customers."),
        }
    }
}
# fn main() {}
```

Without it, listing the records is enough. Starting an export, each job and each download check again, and a user whom the policy refuses sees no export.

A queued file belongs to the user who asked for it. Files go to the panel's files disk or the action's `file_disk`; a missing or public disk fails the boot unless you allow it. Files are kept for a week by default. A download past that answers `410` before pruning removes the file.

## Export a relationship

A relation manager's `fn export` exports its owner's related records:

```rust,ignore {title="src/admin/relation_managers/orders.rs"}
#[halogen::relation_manager(
    relationship = Customer::orders,
    record_title_attribute = Order::number
)]
impl OrdersRelationManager {
    fn export(action: ExportAction<Order>) -> ExportAction<Order> {
        action.columns((
            ExportColumn::new(Order::placed_at),
            ExportColumn::new(Order::total),
        ))
    }

    // ...
}
```

The manager's header shows Export, after its other header actions, to the users whom the related resource's policy lets export, `view_any` and then its optional `export`. The file holds the customer's orders that the manager's table matches, its search and filters included, never every order. It starts at `POST /admin/customers/{key}/relations/orders/exports`, which binds the manager to its owner as the owner's edit page does, and a queued file downloads from `exports/{file}` under the same path. Each job binds the manager again, so a user who has lost access to the customer gets no more rows.

## Collect export options

Typed input supplies validated options in the dialog:

```rust,ignore {title="src/admin/resources/products.rs"}
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
```

## Verify the output

`export::<R>()` starts an export with the dialog's defaults, and `export_with::<R>(choice)` with the columns, the format and the records that an `ExportChoice` picks; `ExportChoice::format` takes `Xlsx`, `JsonLines` or any other format. A relation manager's `export()` and `export_with(choice)` start one from the manager's header, with its table's search and filters. [The export tests](../testing/exports-and-imports.md) cover streamed content, queued completion, refusals and downloads. A plugin's own tests use `FakeExportFormat`, which records the columns and rows of each file it wrote. A timeout fails the download rather than passing a partial file off as whole.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Import records](imports.md)
- Reference: [Optional features](../reference/optional-features.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
