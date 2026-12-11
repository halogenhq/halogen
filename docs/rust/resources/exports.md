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

Export the records the list matches, or the ones a user selected, as a CSV file, an Excel workbook or a format of your own, under the same access boundary as the list.

Configure the [List page](list-page.md) first. [Authorization](../concepts/authorization.md) explains why export checks don't end when the dialog opens.

## Offer an export

Declare an exporter over the table's columns:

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

The **Export** button opens a dialog with the visible columns checked and the matching row count. Search, filters, tab and sort decide which records the file holds and in what order. Display formatting carries through; screen decorations such as truncation and icons don't become cell content.

`make:halogen-exporter Product` adds the function. `--generate` offers further non-secret model columns; `--xlsx` offers workbook output.

## Select data and formatting

Override the table-derived columns:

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
| `new` | Read a typed model column. |
| `relationship` | Read related values, joining to-many results. |
| `count`, `sum`, `avg` | Compute related aggregates. |
| `state_with` | Compute a value from `&Product`. |
| `format_with` | Format a typed value, per item for lists. |
| `label` | Set text or a catalog key. |
| `prefix`, `suffix`, `separator`, `limit` | Format nonempty values and lists. |

A formula-like value gets a leading quote, so a spreadsheet shows it as text rather than evaluating it. Use `without_formula_injection_protection()` only on a column whose content you trust. Columns the user can't see stay out of the file.

`without_default_selection()` starts with no checked columns. The file keeps the declared column order, whatever order the user checked them in.

## Offer workbook output

`ExportAction::formats` lists the formats the dialog offers, in preference order. It takes one format, an array of one kind or a tuple of different kinds:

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

`Xlsx` comes with the default-enabled `xlsx` feature. A workbook always queues, because its archive must be complete before anyone downloads it. Workbooks use bounded temporary storage and continue onto further sheets as needed.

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

`write` receives the columns the user checked, in the file's order, and the rows as Halogen reads them, one cell per column. A number that its column writes unformatted stays a number; every other cell is its text as the table shows it. Return the file's bytes as you write them: a streamed export sends them as they come, and a queued one writes them to the files disk, so neither holds the whole file in memory. `ExportedColumn::label` gives each column's header in the request's locale, and `is_protected` says whether its formula-like cells need the protection that `Csv` gives them.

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

A plugin crate ships a format the same way, and an application offers it with the plugin's type in its tuple. A queued file is served under the media type of the format that wrote it; a file whose format the export has since dropped takes the media type of its extension.

## Bound large exports

CSV streams UTF-8 with a byte order mark, reading 500 records at a time. The default cap is 50,000 rows and the timeout five minutes; configure `max_rows` and `timeout` for your workload.

An explicit `queued()`, a format that can't stream or a list above the cap runs as queued jobs, and a database notification links the requester to the result. Without database notifications, a configuration that needs the queue fails boot, and an oversized stream is refused until the user narrows the list.

Planning freezes the matching keys, in list order, in files of 10,000. Each job reads its batch under the originating panel and tenant, repeats authorization and skips records that were deleted or became ineligible. Records added after the export started aren't included, and changing a record's sort value doesn't write it twice. A final callback assembles the file and notifies the requester.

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

A selection intersects the current query. Selecting every match excludes the records the user unchecked. The toolbar's export replaces the header's button; a custom header keeps `add_export()` where it wants one. A missing export, an unsupported placement or no placement at all fails boot.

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

Without it, listing access suffices. Starting an export, each job and each download check access again. A denied user sees no export control.

A queued download belongs to its requester. Files go to the panel's disk or the action's `file_disk`; an unconfigured or public disk fails boot unless you permit it explicitly. Files are kept for a week by default. An expired download answers `410` before pruning removes its file, and the history keeps each export's outcome and row counts.

## Export a relationship

A relation manager's exporter keeps its owner boundary:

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

It exports the customer's orders, never every order.

## Collect export options

Typed input supplies validated dialog options:

```rust,ignore {title="src/admin/resources/products.rs"}
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
```

## Verify the output

`export::<R>()` starts an export with the dialog's defaults, and `export_with::<R>(choice)` with the columns, the format and the records an `ExportChoice` picks; `ExportChoice::format` takes `Xlsx`, `JsonLines` or any other format. [Export tests](../testing/exports-and-imports.md) cover streamed content, queued completion, denials and downloads. A plugin's own tests offer `FakeExportFormat`, which records the columns and rows of each file it wrote. A timeout fails the download rather than presenting a partial file as complete.

## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Import records](imports.md)
- Reference: [Optional features](../reference/optional-features.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
