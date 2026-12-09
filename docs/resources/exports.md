---
title: Export records
description: Download the records a list shows, or a selection of them, as CSV or an Excel workbook, streamed or queued, under the policy.
type: how-to
related:
  - resources/imports
  - actions/built-in-actions
  - testing/exports-and-imports
  - production/workers
prerequisites:
  - resources
filament: Export action
roadmap: [P17]
---

Download the products the list shows as a CSV file or an Excel workbook, from the list's header or from a selection, with the columns the team picks.

Before you start: an export reads the list as the user sees it, so set up the [list page](list-page.md) first.

## Add an export

`fn export` configures the resource's export. Declared with no changes, it writes the table's columns as the user sees them:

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

The list's header shows **Export**. It opens a dialog that says how many records the file will hold, and lists the export's columns as checkboxes, checked where the table shows the column. The file holds the records that the list's search, filters, tab and sort select, in the list's order, with each value formatted as the table formats it, without what only a screen shows, such as colors, icons and cut text.

`laravel make:halogen-exporter Product` writes this `fn export` into the resource. `--generate` adds an `ExportColumn` for each of the model's columns that the table doesn't show, secrets left out, and `--xlsx` offers a workbook.

## Choose the columns

`columns` changes how the export writes a column of the table, or adds one the table doesn't show. It takes a tuple of columns of any types, or an array of columns of one type. The warehouse's price list holds each product's SKU, category, price, status, units sold and the start of its description:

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
                .format(|status: ProductStatus| status.label().to_uppercase()),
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

| `ExportColumn` | Writes |
|---|---|
| `new(Product::sku)` | The column's value, headed by the table column's label |
| `relationship(Product::category, Category::name)` | The related records' values; a to-many relation's joined by `, ` or by `separator("; ")` |
| `count(Customer::orders)`, `sum(..)`, `avg(..)` | An aggregate of the related records, as the table's aggregate columns compute it |
| `.state(\|product: &Product\| ..)` | What the closure computes from the record, in place of the column's value |
| `.format(\|status: ProductStatus\| ..)` | Each value as the closure writes it, a list's items one at a time |
| `.label(..)` | The header's text, words or a catalog key |
| `.prefix(..)`, `.suffix(..)` | Text before or after every cell that isn't empty |
| `.limit(n)` | Each cell cut to `n` characters, ending with `...` |
| `.without_formula_injection_protection()` | The cells exactly as they are, for a column whose values are all trusted |

Every cell that a spreadsheet would run as a formula, such as `=1+1` or a phone number that starts with `+`, starts with a single quote, unless its column opts out. A column that the table withholds from the user, because it is hidden from them or its `visible_when` denies them, stays out of their file.

## Shape the dialog

| Method | Does |
|---|---|
| `formats([ExportFormat::Xlsx, ExportFormat::Csv])` | Offers both kinds of file, the first chosen until the user picks another. CSV alone by default. |
| `without_default_selection()` | Starts with every column unchecked, so the user picks each one |

Whatever order the user checks the columns in, the file keeps the export's order.

## Offer an Excel workbook

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use crate::models::{Product, ProductPolicy};
use halogen::export::{ExportAction, ExportFormat};

# #[halogen::resource(model = Product, policy = ProductPolicy, record_title_attribute = Product::name)]
# impl ProductResource {
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.formats([ExportFormat::Xlsx, ExportFormat::Csv])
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

A workbook's cells hold text and numbers, never formulas, and its rows go on over further sheets beyond what one sheet holds. It is written a row at a time through temporary files, so a workbook of a million rows takes the memory of one. Workbooks need the `xlsx` Cargo feature, which is on by default.

A workbook can't be sent while it's written, so it always runs on the queue, as the next section describes.

## Export large lists

A CSV export streams to the browser as it's written, with no queue worker. It reads the records 500 at a time, each batch after the last record of the one before by the sorted columns and the key, so a batch deep in a large list costs what the first does, and records that sort alike are each written once. The file is UTF-8 with a byte order mark, so Excel opens it as such.

| Method | Default | Does |
|---|---|---|
| `max_rows(n)` | 50,000 | The most rows the export streams during the request |
| `timeout(duration)` | 5 minutes | How long a streamed export may take; past it the download stops and the browser marks it failed |
| `queued()` | off | Exports over a queue batch whatever the list's size |

These exports run over a queue batch, and a [database notification](../notifications/database.md) brings the user who asked a link to the file:

- a list above `max_rows`;
- an export marked `queued()`;
- an Excel workbook.

A queued export has no row cap. As it starts, it reads the keys of the list's records once, in the list's order, and writes them to the files disk 10,000 to a file, which freezes the export's records. Each job reads the records of its own keys a page at a time, under the panel and tenant of the request that started it. A record that the list held at the start is written once, however its values move it in the list's order meanwhile. One added since waits for the next export, and one deleted since, or that the user's scope leaves out by then, is left out. Once every job has run, the file is assembled from the parts as streams and the notification goes out. A list of a million records takes the memory of a short one.

An export that may queue needs the panel's [database notifications](../notifications/database.md), or the panel fails to boot. Without them, a streamed export refuses a list above its cap, which the user narrows first. Queued exports need a running [queue worker](../production/workers.md).

## Export a selection

`ExportBulkAction`, among the bulk actions, opens the same dialog from the selection bar, with the export's columns, formats, row cap and queue. Its file holds the selected records alone, among those that the list's search, filters and tab select. Once the user has selected every match, it holds every matching record but the rows unticked since.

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

`ExportBulkAction` needs `fn export`, or the panel fails to boot. It counts as the list's export, so the header drops its own **Export** while the toolbar holds it.

## Place the Export button elsewhere

Unless the resource places it, **Export** sits in the list's header. `add_export()` puts it in `index_header_actions` or `toolbar_actions` instead, where it opens at once without waiting for a selection. The panel fails to boot when an export is placed without `fn export`, configured and placed nowhere, or placed anywhere else.

## Choose who may export

An export needs the policy's `view_any`, then its optional `export(user)`, which allows when the policy has none. Only an admin hands the customers' list out of the panel:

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

For a user the policy refuses, the list leaves out **Export** and `ExportBulkAction`. The panel asks again when an export starts, before a download, and in every job of a queued one. The resource asks it as `halogen::ResourceAbility::Export`, which your own code can check too.

## Keep the files

A queued export's file lives on the panel's files disk, or on the disk that the export's `.file_disk("exports")` names. The panel fails to boot when that disk isn't configured, or is public without `Panel::allow_public_files_disk`. Only the user who asked downloads it.

Files stay for the panel's `exports_retention`, a week unless `.exports_retention(30.days())` sets another span of fixed length. Past it, the link in the notification answers `410` with a page that says the file expired, even before the scheduled `halogen:prune` deletes it.

Each export is also recorded with who ran it, when, how many rows it wrote, how it ended and its file, and every user finds their own exports in their history.

## Export a related list

A [relation manager](relation-managers.md) declares `fn export` as a resource does, and its file holds the owner's related records alone. The team sends a customer the list of their orders:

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

## Ask for options in the dialog

`options::<I>()` adds the fields of a struct that derives `halogen::Input` to the export's dialog, validated as an action's input is:

```rust,ignore {title="src/admin/resources/products.rs"}
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
```

## Test the export

`export::<ProductResource>()` starts an export as the dialog does, and `export_with::<ProductResource>(choice)` picks its columns, file and selection. [Test exports and imports](../testing/exports-and-imports.md) shows both, and how to check a queued one.

## See also

- How-to: [Import records](imports.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
