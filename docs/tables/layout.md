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

Arrange lists for phones and wider screens, and let each user choose the column layout they need.

Before you start: declare a resource table as described in [Tables](index.md).

## Show records as cards on a phone

Below the window's `sm` breakpoint, 40 rem, records display as cards. Each column can fill one of these roles:

| Method | Place on the card |
|---|---|
| `card_title()` | The heading, which holds the link to the record, with the column's `description` under it |
| `card_badge()` | A badge at the card's end, beside the title |
| `card_description()` | A line of text under the title, cut to one line |
| `card_meta()` | A short value among the facts at the card's foot, each a label and its value |

### Choose what a card shows

By default, the record-title column becomes the card title. Without one, the first non-badge text column fills that role. The first badge becomes the card badge, and two initially visible columns after the title become meta values, excluding images.

Declare any card role to choose the card's contents explicitly:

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

This card omits the shipping country. The column carrying the record link remains available: it supplies a missing title or joins the meta. Columns hidden in the column manager also leave the card.

Selection appears at the card's start and record actions at the end of its first line. **Sort by**, in **View**, replaces clickable headers. Search, filters, tabs, groups and pagination keep their behavior. Use `without_stacked_on_mobile()` to retain horizontally scrolling rows on phones.

## Lay records out as cards

Use `columns_layout` for cards at every width. It adds columns and arranges them with:

- `Split`, which places parts side by side. `from(ContainerSize::Sm)` stacks them below a card width of 24 rem. Parts fit their content unless `grow()` shares the remaining width.
- `Stack`, which places parts vertically. `alignment` controls their cross-axis position.
- `Panel`, which places details on a separate surface. `collapsible()` adds an expand control; `collapsed()` starts it closed.

Use `content_grid` to place cards side by side. A count of 3 yields one column on narrow lists, two from `md` and three from `2xl`, keeping a 14 rem minimum. A `Responsive` value declares breakpoints explicitly. Without a grid, cards fill one line each.

For a product catalog, place photos beside the product details:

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

Layouts nest through tuples of up to 32 columns and layouts. Visual labels are omitted inside layouts, but accessible names remain. The column manager controls these columns too, and **View** offers their sortable values.

## Hide columns on narrow tables

Use [`visible_from`](column-basics.md#visible_from) to hide a column below a container size. It measures the table frame, so embedded tables respond to their available space.

A wide table scrolls within its frame; its header stays below the panel top bar while scrolling vertically. Selection and expansion controls remain at the start, followed by pinned columns and the record-link column. On phones, the record-link column scrolls with the other cells. Record actions remain reachable at their configured edge, with shadows indicating hidden content.

`record_actions_position(RecordActionsPosition::BeforeColumns)` places actions after selection controls; `BeforeCells` places them before all cells.

## Head columns together

Use `column_group` to add columns under a shared heading:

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

Headings are centered unless `alignment` changes that, and `wrap_header()` permits multiple lines. Hiding columns reduces the heading's span; moving a column can split it. An entirely hidden group has no heading.

## Let users arrange their columns

**Columns**, in **View**, opens the column manager when at least one column is [`toggleable()`](column-basics.md#toggleable). Users can change visibility for toggleable columns, set widths from 48 to 960 pixels, pin columns at the start, and move them within the pinned or unpinned set. Clearing a width restores automatic sizing.

**Compact** and **Comfortable** choose density. Changes wait for **Apply**, and **Reset layout** restores the resource's declaration:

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

Choose a dropdown or `ColumnManagerLayout::Modal`. `column_manager_columns` sets one to four form columns. Tables default to compact density; `density(TableDensity::Comfortable)` changes that default. The panel's [`density`](../panels/layout.md) controls its surrounding controls.

The browser stores layouts per user, panel and resource, clearing them on logout. Stored column names absent from the table are discarded. [Saved views](saved-views.md) persist layouts on the server.

## Shade, border and tint rows

`heading` supplies a title and accessible name; `description` adds supporting text. Use `striped()` for alternate-row shading and `column_borders()` for vertical borders.

`record_color` evaluates a typed closure for each returned record and tints its row or card with a panel color:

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

Pass a record-free policy ability to `read_only_when`:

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

The ability runs for each request. Allowed users can read, navigate and refine the list, but see no selection, table actions or reorder handles. Editable cells are disabled, and empty-state and column actions are suppressed.

Cell writes return `403`. Record-action requests are denied unless an edit or View header independently offers that action. Resource actions can also remain available through a page header; their own authorization still applies. Record pages retain their separately authorized controls.

## See also

- Reference: [Column basics](column-basics.md)
- Guide: [Save and share views](saved-views.md)
- Guide: [Set the layout](../panels/layout.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
