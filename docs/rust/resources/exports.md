---
title: Export records
description: Export matching or selected records with typed columns, CSV and workbook formats, scoped authorization and queued downloads.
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

Export the current matching records or a selection as CSV or an Excel workbook, under the same resource access boundary.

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

The dialog starts with visible columns selected and shows the matching row count. Search, filters, tab and sort determine records and order. Display formatting carries through; screen decorations such as truncation and icons don't become cell content.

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

Formula-like values receive a leading quote to prevent spreadsheet evaluation. Only trusted content should use `without_formula_injection_protection()`. User-hidden columns remain excluded.

`without_default_selection()` starts with no checked columns. Output keeps declared column order, regardless of checkbox selection order.

## Offer workbook output

Choose allowed formats in preference order:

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

CSV is the default. XLSX uses the default-enabled `xlsx` feature and always queues because the archive must finish before downloading. Workbooks use bounded temporary storage and continue onto further sheets as needed.

## Bound large exports

CSV streams UTF-8 with a byte order mark in batches of 500. The default cap is 50,000 rows and the timeout five minutes; configure `max_rows` and `timeout` for your workload.

An explicit `queued()`, workbook format or oversized matching list uses jobs and sends a database notification linking the result. Without database notifications, configurations requiring queues fail boot; an oversized stream is refused until the query is narrowed.

Planning freezes ordered keys in files of 10,000. Jobs read bounded batches under the originating panel and tenant, repeat authorization and omit deleted or ineligible records. Later additions aren't included. Changing an eligible record's sort value doesn't duplicate it. A final callback assembles output and notifies the requester.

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

Selections intersect the current query. Selecting every match excludes explicitly unchecked records. Toolbar export suppresses default header placement. A custom header must retain `add_export()` if needed. Missing configuration, unsupported placement or no placement fails boot.

## Authorize every stage

The optional export ability narrows `view_any`:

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

Without it, listing access suffices. Starting, processing jobs and downloading repeat access checks. Denied users receive no export control.

Queued downloads belong to their requester. Files use the panel disk or `file_disk`; unconfigured/public disks fail boot unless explicitly permitted. Retention defaults to a week. Expired downloads return `410` before pruning removes their files; history records outcome and row counts.

## Export a relationship

A manager exporter retains its owner boundary:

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

It doesn't become an export of every related model record.

## Collect export options

Typed input supplies validated dialog options:

```rust,ignore {title="src/admin/resources/products.rs"}
fn export(action: ExportAction<Product>) -> ExportAction<Product> {
    action.options::<PriceListOptions>()
}
```

## Verify the output

Use `export::<R>()` for defaults and `export_with::<R>(choice)` for columns, format and selection. [Export tests](../testing/exports-and-imports.md) cover streamed content, queued completion, denials and downloads. A timeout must fail the download rather than present incomplete output as complete.


## See also

- Testing: [Test exports and imports](../testing/exports-and-imports.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
