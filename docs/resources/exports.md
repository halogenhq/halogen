---
title: Export records
description: Export matching or selected records with typed columns, CSV and workbook formats, scoped authorization and queued downloads.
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

Download the list's matching records or a selection as CSV or an Excel workbook.

Before you start: configure the [List page](list-page.md), whose query determines the export's records and ordering.

## Add an export

Declare `export` to offer the table's columns with their display formatting:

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

**Export** opens a dialog with the matching row count and column checkboxes. Visible table columns start checked. Search, filters, tab and sort determine the exported list. Screen decorations such as icons and truncation don't affect the cell values.

`laravel make:halogen-exporter Product` adds this function. `--generate` includes additional model columns except secrets; `--xlsx` offers workbook output.

## Choose the columns

Use `columns` to override table formatting or include other values. A tuple accepts mixed column types; an array accepts one type:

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
                .format_using(|status: ProductStatus| status.label().to_uppercase()),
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

| API | Cell content or formatting |
|---|---|
| `ExportColumn::new(Product::sku)` | Model value with the table label when available |
| `relationship(Product::category, Category::name)` | Related values, joined by `, ` for to-many relations |
| `count`, `sum`, `avg` | Related aggregates |
| `state(\|product: &Product\| ..)` | Computed record value |
| `format(\|status: ProductStatus\| ..)` | Formatted value, applied per list item |
| `label` | Header text or catalog key |
| `prefix`, `suffix` | Affixes for nonempty cells |
| `limit(n)` | Character limit with `...` |
| `separator("; ")` | Join separator for lists |
| `without_formula_injection_protection()` | Omit spreadsheet formula escaping for trusted values |

Formula-like cells, including values starting with `=` or `+`, receive a leading single quote by default. Columns withheld by user visibility checks stay out of the export.

## Shape the dialog

`formats([ExportFormat::Xlsx, ExportFormat::Csv])` offers those formats and initially selects the first. CSV is the default. `without_default_selection()` starts with no columns checked.

The output follows the export's column order regardless of checkbox selection order.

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

XLSX requires the `xlsx` Cargo feature, enabled by default. Cells contain text and numbers rather than formulas. Output continues onto further sheets when needed and uses temporary files to limit memory use.

Workbooks always use the queue because the completed archive must exist before downloading.

## Export large lists

CSV streams as UTF-8 with a byte order mark. It reads batches of 500 using sorted values and the record key to continue through the list.

| Option | Default | Effect |
|---|---|---|
| `max_rows` | 50,000 | Streamed row cap |
| `timeout` | Five minutes | Maximum streamed request time |
| `queued()` | Off | Queue regardless of row count |

An explicitly queued export, a workbook, or a list exceeding the streamed cap uses queue jobs. A [database notification](../notifications/database.md) links the requesting user to the result. Without notifications, an oversized streamed export is refused until the user narrows the list. Formats and configurations that require queuing fail boot without notifications.

Queued planning freezes the ordered keys in files of 10,000 keys. Jobs read their keys in bounded batches under the originating panel and tenant. They omit deleted records and records that fall outside the matching query or scope. Records added after planning aren't included; eligible records whose sort values change aren't duplicated.

A final callback assembles the parts and notifies the user. Queue workers must be [running](../production/workers.md). If a streamed export exceeds its timeout, the download fails rather than presenting a complete file.

## Export a selection

Add `ExportBulkAction` to export selected records with the same dialog and settings:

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

The selection is intersected with the list query. Selecting every match exports those matches except explicitly unchecked records. A toolbar export suppresses the default header export. Registering the bulk action without `export` prevents boot.

## Place the Export button elsewhere

Use `add_export()` in `index_header_actions` or `toolbar_actions` for an export that doesn't require selection. Explicit header functions replace default placement. Boot rejects unsupported placements, unconfigured export actions and configured exports with no placement.

## Choose who may export

The export checks `view_any` and the optional `export(user)` method. Without the latter, `view_any` suffices:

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

Denied users receive no export action. Authorization runs again when starting, downloading and processing queued jobs. Custom code can ask for `ResourceAbility::Export`.

## Keep the files

Queued files use the panel's files disk or the export's `file_disk("exports")`. Boot rejects an unconfigured disk or a public disk without `allow_public_files_disk`. Downloads belong to the requesting user.

Retention defaults to a week and can be set with `exports_retention(30.days())`. Expired links answer `410` even before `halogen:prune` removes the file. Export history records the user, timestamps, row count, outcome and file.

## Export a related list

A manager export contains only its owner's related records:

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

[Manage related records](relation-managers.md) covers owner and related-record access.

## Ask for options in the dialog

Add validated typed input fields through `options::<I>()`:

```rust,ignore {title="src/admin/resources/products.rs"}
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
```

## Test the export

Start a default export with `export::<ProductResource>()`. Use `export_with::<ProductResource>(choice)` to choose columns, format and selection. [Test exports and imports](../testing/exports-and-imports.md) covers streamed and queued results.

## See also

- How-to: [Import records](imports.md)
- Reference: [Built-in actions](../actions/built-in-actions.md)
- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- How-to: [Run queue workers, the scheduler and pruning](../production/workers.md)
