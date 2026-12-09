---
title: Lay out a table on every screen
description: Shape a list for phones, laptops and wide screens with cards, card grids, responsive columns, column groups, the column manager, density and read-only tables.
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

Make the products list read well on a phone in a warehouse, on a laptop and on a wide screen, and let each member of the team arrange its columns for their own work.

Before you start: a resource with a table, as in [Tables](index.md).

## Show records as cards on a phone

A row of every column would be several screens wide on a phone. Below the window's `sm` breakpoint, 40 rem, every record is therefore a card, compact enough for a phone to show five to seven records at once. Each column takes one of four places on the card, or none:

| Method | Place on the card |
|---|---|
| `card_title()` | The heading, which holds the link to the record, with the column's `description` under it |
| `card_badge()` | A badge at the card's end, beside the title |
| `card_description()` | A line of text under the title, cut to one line |
| `card_meta()` | A short value among the facts at the card's foot, each a label and its value |

### Choose what a card shows

Without these methods, the table places its columns itself: the column of the resource's `record_title_attribute`, or else the first text column that isn't a badge, titles the card; the first badge column is its badge; and the two columns that the table shows first after the title, other than images, are its meta. Once any column takes a place, the card shows the placed columns and no others:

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

The shipping country stays off the card, and the order's page shows it. The column that holds the record's link always shows: it titles a card that no column titles, and joins the meta otherwise. A column that the user hides in the column manager leaves the card too.

The checkbox leads the card, and the row actions end its first line, all within reach without scrolling sideways. A card has no header to click, so the **Sort by** select of the list's **View** menu sorts the cards. Search, filters, tabs, groups, the selection bar and the pager work above the cards as above the rows.

`without_stacked_on_mobile()` keeps rows on phones, which then scroll sideways as on any screen.

## Lay records out as cards

`columns_layout((..))` adds its columns as `columns` does, and makes every record a card at every width, arranged by these layouts:

- `Split::new((..))` sets its parts in a row, and `from(ContainerSize::Sm)` keeps that row once the card is that wide, 24 rem for `Sm`, stacking the parts in a narrower card. Each card measures its own width, so a card in a grid of three splits as one alone on a phone does. Each part is as wide as its content, except those that `grow()`, which share the width left over.
- `Stack::new((..))` sets its parts one above the other, at the start, or at the edge that `alignment(Alignment::End)` names.
- `Panel::new((..))` sets its parts on a muted background below the rest of the card, for details a reader looks up only when needed. `collapsible()` gives it a button that opens and closes it, and `collapsed()` starts it closed.

`content_grid` sets how many cards share a line by the list's width. A bare `content_grid(3)` gives one card a line on a narrow list, two from the `md` container size and three from `2xl`, so no card is narrower than 14 rem, while `Responsive::new(1).at(ContainerSize::Xl3, 2)` names the steps itself. Without it, each card takes a whole line.

The catalog reads best by its photos, so the products list can be a grid of cards:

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

Layouts nest, each holding a tuple of up to 32 columns and layouts. A column inside a layout shows no label, though screen readers still read it before the value. The column manager still shows and hides the layout's columns, and the **View** menu still sorts by them.

## Hide columns on narrow tables

[`visible_from`](column-basics.md#visible_from) shows a column only once the table itself is that wide, measured on the table's own frame rather than the window, so a column shows alike on a list page, in a relation manager beside a form and in a table widget on half a dashboard. Columns with `visible_from` leave the table as it narrows, before it has to scroll.

A table too wide for its page scrolls sideways within its own frame, and the page never does. Its header stays in sight under the panel's top bar as the page scrolls down. Three parts of a row hold still while the other columns slide under them, with a shadow on the edge that hides more:

- first, the selection's checkboxes, with the expand chevrons beside them;
- then any columns the user pinned, and the column that carries the row's link, usually the record's title, except on a phone, where it scrolls with the others;
- last, the row actions, so they never scroll out of reach.

`record_actions_position(RecordActionsPosition::BeforeColumns)` puts the row actions between the checkboxes and the columns, and `RecordActionsPosition::BeforeCells` before everything. They hold still in each place.

## Head columns together

`column_group(ColumnGroup::new("Fulfilment", (..)))` adds its columns as `columns` does, under a heading in a row above their headers, which screen readers take as the heading of the columns below it:

```rust,standalone_crate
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

The heading is centered unless `alignment(Alignment::Start)` places it, and `wrap_header()` breaks a long one. A column the user hides leaves its group, a column the user moves out splits the heading in two, and a group whose columns are all hidden from a user is gone from their page.

## Let users arrange their columns

The **View** menu's **Columns** button opens the column manager, where each user arranges the list without code. Each column has a line with:

- a checkbox that shows or hides it, enabled for a [`toggleable()`](column-basics.md#toggleable) column;
- a width in pixels, from 48 to 960, which the user empties to let the column fit its content;
- **Pin**, which keeps the column at the table's start while the others scroll under it;
- arrows that move it among the pinned columns or among the others.

**Compact** and **Comfortable** set the rows' density. Each change waits in a draft until the user presses **Apply**, and **Reset layout** returns to the table the resource declares. The **Columns** button shows only when a column is `toggleable()`.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> {
table
    .column_manager_layout(ColumnManagerLayout::Modal)
    .column_manager_columns(2)
    .density(TableDensity::Comfortable)
# }
# fn main() {}
```

The manager drops down from its button, or opens as a modal with `ColumnManagerLayout::Modal`, for a table of many columns. `column_manager_columns` lists the columns in one to four columns. Rows are compact until the user picks otherwise, or comfortable with `density(TableDensity::Comfortable)`, for lists read row by row on touch screens. The panel's own [`density`](../panels/layout.md) sets how much room every control takes.

The browser keeps each user's layout per panel and resource until they log out, and the server sees it only in a [saved view](saved-views.md). A column that a deploy removes drops out of the kept layout, and the rest stays.

## Shade, border and tint rows

- `heading("Orders to ship")` titles the table, which is also its accessible name, and `description(..)` adds a line under it.
- `striped()` shades every other row, and `column_borders()` draws lines between columns as well as rows.
- `record_color` tints a record's row, or its card, in the `Color` the closure returns, in the color's subtle shade that keeps text and badges readable in light and dark mode. The closure runs on the server for each row of the page:

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
use halogen::Color;

# fn table(table: Table<Product>) -> Table<Product> {
table
    .striped()
    .record_color(|product: &Product| (product.stock == 0).then_some(Color::Danger))
# }
# fn main() {}
```

## Make a table read-only for some users

`read_only_when` makes the table read-only for each user whom a policy method without a record allows, asked again on every request. Those users still read, search, filter, sort, group and page the list and open its records, but the table keeps every action and write from them: the row, toolbar and header actions, the checkboxes, the columns' `action` buttons, the empty state's action, reordering, and the editable columns, which show their values disabled.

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

The server keeps the same rule: a request made by hand that runs one of the list's actions or writes one of its cells gets a `403`. The record's own pages keep their actions under their own authorization.

## See also

- Reference: [Column basics](column-basics.md)
- Guide: [Save and share views](saved-views.md)
- Guide: [Set the layout](../panels/layout.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
