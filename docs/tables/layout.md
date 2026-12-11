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

Arrange records for phones and wide tables, and let users keep the column layout they need.

Before you start: define a resource table as described in [Tables](index.md).

## Show records as cards on a phone

Records become cards below the window's `sm` breakpoint, 40 rem. Column roles determine their contents:

| Method | Place on the card |
|---|---|
| `card_title()` | The heading and record link, with the column's `description` beneath |
| `card_badge()` | A badge beside the title at the card's end |
| `card_description()` | One line beneath the title |
| `card_meta()` | A labelled value at the card's foot |

### Choose what a card shows

Without explicit roles, the record-title column supplies the title. If it is absent, the first non-badge text column takes its place. The first badge supplies the card badge. The first two initially visible columns after the title supply meta values, excluding images.

Declare a role on any column to choose the contents explicitly:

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

Shipping country stays off this card. The record-link column remains available, supplying a missing title or joining the meta. Hiding a column in the column manager also removes it from cards.

Selection sits at the start of a card, with record actions at the end of its first line. **Sort by**, inside **View**, replaces header clicks. Search, filters, tabs, groups and pagination retain their behavior. To keep horizontally scrolling rows on phones, use `without_stacked_on_mobile()`.

## Lay records out as cards

`columns_layout` adds columns arranged as cards at every width:

- `Split` places parts beside each other. `from(ContainerSize::Sm)` stacks them below a card width of 24 rem. Parts fit their content; `grow()` shares the space left over.
- `Stack` places parts vertically, using `alignment` for their cross-axis position.
- `Panel` gives details a separate surface. `collapsible()` adds an expand control, while `collapsed()` starts it closed.

`content_grid` places cards side by side. A count of 3 gives one column on narrow lists, two from `md` and three from `2xl`, with a 14 rem minimum. Use `Responsive` to specify breakpoints. Without a grid, each card fills a line.

A product catalog can place photos beside its details:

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

Tuples nest up to 32 columns and layouts. Layouts omit visual labels while retaining accessible names. The column manager still controls these columns, and **View** offers their sortable values.

## Hide columns on narrow tables

[`visible_from`](column-basics.md#visible_from) hides a column below a table-container size. Embedded tables therefore respond to the space available to them.

Wide tables scroll inside their frame. During vertical scrolling, the header stays beneath the panel top bar. Selection and expansion controls remain at the start, followed by pinned columns and the record-link column. On phones, the record-link column scrolls with the cells. Record actions stay reachable at the configured edge; shadows indicate content outside the frame.

Use `record_actions_position(RecordActionsPosition::BeforeColumns)` to place actions after selection controls, or `BeforeCells` to place them before every cell.

## Head columns together

Add columns under one heading with `column_group`:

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

The heading is centered unless `alignment` specifies otherwise. `wrap_header()` allows it to span lines. Hiding columns reduces its span, moving a column can split it, and hiding the entire group removes its heading.

## Let users arrange their columns

**Columns**, inside **View**, opens the column manager when a column declares [`toggleable()`](column-basics.md#toggleable). Users can hide toggleable columns, set widths between 48 and 960 pixels, pin columns at the start, and reorder them within the pinned or unpinned set. Clearing a width restores automatic sizing.

**Compact** and **Comfortable** set density. Changes wait for **Apply**; **Reset layout** restores the resource declaration:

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

The manager can use a dropdown or `ColumnManagerLayout::Modal`. `column_manager_columns` accepts one to four form columns. Tables default to compact density; `density(TableDensity::Comfortable)` selects comfortable rows. The panel's [`density`](../panels/layout.md) sets the surrounding controls.

The browser remembers layouts per user, panel and resource, and clears them on logout. It discards stored column names absent from the table. [Saved views](saved-views.md) store layouts on the server.

## Shade, border and tint rows

`heading` gives the list a title and accessible name, and `description` supplies supporting text. `striped()` shades alternate rows; `column_borders()` draws vertical borders.

`record_color_using` runs a typed closure for each returned record and tints its row or card. This product list highlights stock below 30 units:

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
        .record_color_using(|product: &Product| (product.stock < 30).then_some(Color::Danger))
}
# fn main() {}
```

## Make a table read-only for some users

Give `read_only_when` a record-free policy ability:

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
            .read_only_when(CatalogPolicy::reads_only)
    }
}
# fn main() {}
```

The ability runs on each request. Users it allows can read, navigate and refine the list. Selection, table actions and reorder handles are withheld; editable cells are disabled, and empty-state and column actions are suppressed.

Cell writes return `403`. Record-action requests are denied unless an edit or View header offers the action independently. Resource actions may remain available through page headers, subject to their own authorization. Record pages keep their separately authorized controls.

## See also

- Reference: [Column basics](column-basics.md)
- Guide: [Save and share views](saved-views.md)
- Guide: [Set the layout](../panels/layout.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
