---
title: Lay out a table on every screen
description: Configure mobile cards, card grids, responsive columns, grouped headers, user layouts and read-only tables.
type: how-to
related:
  - tables/column-basics
  - tables/empty-state
  - tables/saved-views
  - panels/layout
  - testing/browser-tests
prerequisites:
  - tables
filament: stackedOnMobile
---

Arrange records for the available screen and let users keep a column layout suited to their work.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Show records as cards on a phone

Below the window’s `sm` breakpoint, 40rem, rows become cards. Assign `card_title`, `card_description`, `card_badge` and `card_meta` to place values deliberately. The title carries the record link.

### Choose what a card shows

Without explicit roles, the record-title column supplies the heading, falling back to the first non-badge text column. The first badge supplies its badge; the first two eligible visible values after the title supply metadata. Images are excluded from that fallback.

Any explicit role selects explicit placement. Hidden columns stay off cards. Selection and record actions remain reachable; **Sort by** replaces header clicks. Call `without_stacked_on_mobile()` to retain scrolling rows on phones.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasOptions};

use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((
            TextColumn::new(Order::number).prefix("#").card_title(),
            TextColumn::relationship(Order::customer, Customer::name)
                .label("Customer")
                .card_description(),
            TextColumn::new(Order::status)
                .badge()
                .labels(OrderStatus::options())
                .colors(OrderStatus::colors())
                .card_badge(),
            TextColumn::new(Order::total).money("USD").card_meta(),
            TextColumn::new(Order::placed_at).since().card_meta(),
            TextColumn::new(Order::shipping_country),
        ))
    }
}
# fn main() {}
```

## Lay records out as cards

Use `columns_layout` to place column builders in `Split`, `Stack` and `Panel` layouts. Split places siblings beside each other from its container breakpoint and lets growing children share spare space. Stack places them vertically. Panels can be collapsible or initially collapsed.

Use `content_grid` for multiple cards per row. Numeric grids maintain a 14rem minimum per card; `Responsive` gives explicit breakpoints. The column manager and sort menu continue to work.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{
    ContainerSize, FontWeight, ImageColumn, Panel, Responsive, Split, Stack, Table,
    TextColumn,
};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns_layout((
                ImageColumn::new(Product::images)
                    .decorative()
                    .disk("public")
                    .stacked()
                    .limit(3),
                Split::new((
                    Stack::new((
                        TextColumn::new(Product::name)
                            .weight(FontWeight::SemiBold)
                            .sortable()
                            .searchable(),
                        TextColumn::relationship(Product::category, Category::name)
                            .label("Category"),
                    )),
                    TextColumn::new(Product::price).money("USD").sortable(),
                ))
                .from(ContainerSize::Xs),
                Panel::new((TextColumn::new(Product::sku).label("SKU"),)).collapsed(),
            ))
            .content_grid(
                Responsive::new(1)
                    .at(ContainerSize::Xl3, 2)
                    .at(ContainerSize::Xl5, 3),
            )
    }
}
# fn main() {}
```

## Hide columns on narrow tables

Use a column’s `visible_from` against the table’s container width. Wide tables scroll inside their frame and keep headers beneath the panel bar. Selection, expansion and pinned columns remain at the start. Record actions stay at their configured edge. `record_actions_position` accepts `BeforeColumns` or `BeforeCells` when actions belong before data.

## Head columns together

Pass a `ColumnGroup` to `column_group` for a shared heading. Choose its alignment and allow wrapping when necessary. Hidden columns reduce the span; moving members can split it, and hiding every member removes the heading.

```rust,standalone_crate {preview="A Fulfilment heading over two columns, Ships to with each order's country and Shipped at with 10263's date and Not yet for the others."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table.column_group(ColumnGroup::new(
    "Fulfilment",
    (
        TextColumn::new(Order::shipping_country).label("Ships to"),
        TextColumn::new(Order::shipped_at).date_time().placeholder("Not yet"),
    ),
))
# }
# fn main() {}
```

## Let users arrange their columns

A toggleable column enables **Columns** inside **View**. Users can choose visibility, order, start pins and widths between 48 and 960 pixels. Changes wait for **Apply**; **Reset layout** returns to the declaration.

The manager can be a dropdown or modal with one to four form columns. Density is Compact by default; `density(TableDensity::Comfortable)` changes rows. Layouts are remembered per user, panel and resource, cleared on logout, and stripped of absent column names. Saved views store layouts on the server.

```rust,standalone_crate {preview="Orders 10263, 10264 and 10265 with their statuses and dollar totals in comfortable rows, under a View button."}
# use app::*;
use halogen::table::{ColumnManagerLayout, Table, TableDensity, TextColumn};
use crate::models::*;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::status).toggleable(),
            TextColumn::new(Order::total).money("USD").toggleable(),
        ))
        .column_manager_layout(ColumnManagerLayout::Modal)
        .column_manager_columns(2)
        .density(TableDensity::Comfortable)
}
# fn main() {}
```

## Shade, border and tint rows

Give the table a `heading` and supporting `description`. Use `striped()` for alternate shading and `column_borders()` for vertical separators. `record_color_with` computes a row or card tint from each typed record on the server.

```rust,standalone_crate
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;
use halogen::Color;

fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock),
        ))
        .striped()
        .record_color_with(|product: &Product| (product.stock < 30).then_some(Color::Danger))
}
# fn main() {}
```

## Make a table read-only for some users

Pass a record-free policy ability to `read_only_for`. Users it allows can read, navigate and refine the list, but receive no selection, table action or reorder controls. Editable cells are disabled and empty-state and column actions suppressed.

Cell writes return `403`. Record actions may still be offered independently by View or Edit headers, and resource actions by page headers, subject to their own authorization.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::{Product, ProductPolicy, User};

pub struct CatalogPolicy;

#[policy]
impl CatalogPolicy {
    /// The staff read the catalog; only admins change it.
    pub fn reads_only(user: &User) -> bool {
        !user.is_admin()
    }
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .read_only_for(CatalogPolicy::reads_only)
    }
}
# fn main() {}
```

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
