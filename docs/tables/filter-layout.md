---
title: Lay out filters
description: Place and size table filters, arrange their controls and choose live or deferred application.
type: how-to
related:
  - tables/filters
  - tables/filter-basics
  - tables/layout
  - forms/grid-and-flex
prerequisites:
  - tables/filters
filament: FiltersLayout
---

Place filters beside a list or behind a button, and choose whether edits apply immediately or wait for **Apply**.

Before you start: read [Filters](filters.md) for how filter declarations narrow the query.

## Keep the filters behind the Filters button

**Filters** opens a popover by default. Its badge counts active filters, and **Reset** appears when a filter applies. The toolbar contains search, toolbar actions, **Filters** and **View**. Selecting records replaces it with the selection bar.

Set the default layout explicitly in the resource's `table`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{FiltersLayout, SelectFilter, Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters((
                SelectFilter::new(Product::status).options(ProductStatus::options()),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
            ))
            .filters_layout(FiltersLayout::Dropdown)
    }
}
# fn main() {}
```

Filter controls stay outside the toolbar row. On phones, popup controls use a bottom sheet.

## Put the filters beside the list

Choose their position with `filters_layout`:

| `FiltersLayout` | Placement |
|---|---|
| `Dropdown` | A popover behind **Filters**, the default |
| `Modal` | A modal behind **Filters**, with a heading and **Reset** |
| `AboveContent` | Above the table |
| `AboveContentCollapsible` | Above the table, folded away with **Hide filters** |
| `BelowContent` | Below the table and pagination |
| `BeforeContent` | An aside at the table's start |
| `AfterContent` | An aside at the table's end |
| `BeforeContentCollapsible` | A collapsible aside at the table's start |
| `AfterContentCollapsible` | A collapsible aside at the table's end |

An aside keeps frequently used order filters in view:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="Orders 10263, 10264 and 10265 beside Status, Customer, Placed and Shipped filters with a Hide filters control."}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{
    DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
};

use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number).searchable(),))
            .filters((
                SelectFilter::new(Order::status)
                    .options(OrderStatus::options())
                    .multiple(),
                SelectFilter::relationship(Order::customer, Customer::name).searchable(),
                DateFilter::new(Order::placed_at).label("Placed"),
                TernaryFilter::new(Order::shipped_at).label("Shipped"),
            ))
            .filters_layout(FiltersLayout::BeforeContentCollapsible)
    }
}
# fn main() {}
```

Collapsible layouts open expanded. The control alternates between **Hide filters** and **Show filters**. Asides have a **Filters** landmark for screen readers.

## Let the list's width decide

Placement follows the list container's width:

- Above and below layouts appear from `Xl3`, 48 rem.
- Asides appear from `Xl4`, 56 rem, occupying 20 rem.
- Narrower containers use a popup, with active chips beneath the toolbar.
- Below `Md`, 28 rem, **View** includes filters before sort, grouping and columns. Its active-filter count opens in a bottom sheet.

[Lay out a table on every screen](layout.md) covers the other responsive controls.

## Choose when the filters apply

Inline controls apply edits as they change. Typed query-builder rules and custom-form values wait until typing stops for 500 ms. Popovers, modals, sheets and narrow **View** controls collect a draft.

**Apply** displays and announces the number of changed filters. It is disabled when nothing has changed. Submitting applies the draft in one visit and closes the popup.

Use `defer_filters()` to give inline controls an **Apply** button:

```rust,standalone_crate {preview="Status, Placed and Shipped filters above orders 10263, 10264 and 10265 with a disabled Apply button."}
# use app::*;
use halogen::table::{
    DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn,
};
use crate::models::*;
use halogen::HasOptions;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number),))
        .filters((
            SelectFilter::new(Order::status).options(OrderStatus::options()),
            DateFilter::new(Order::placed_at).label("Placed"),
            TernaryFilter::new(Order::shipped_at).label("Shipped"),
        ))
        .filters_layout(FiltersLayout::AboveContent)
        .defer_filters()
}
# fn main() {}
```

`without_deferred_filters()` also makes popup filters apply as they change. See [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.defer_filters).

## Arrange the filters in columns

Controls place labels above their inputs; switches and checkboxes use adjacent labels. Query builders span the grid. The default grid fits up to four columns of 14 rem each: one in a popover, sheet or aside, two in a modal, and up to four above a wide table.

Pass a maximum count or a responsive declaration to `filters_form_columns`:

```rust,standalone_crate {preview="Status, Placed and Shipped filters arranged across the top of the three-order list."}
# use app::*;
use halogen::table::{
    ContainerSize, DateFilter, FiltersLayout, Responsive, SelectFilter, Table,
    TernaryFilter, TextColumn,
};
use crate::models::*;
use halogen::HasOptions;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number),))
        .filters((
            SelectFilter::new(Order::status).options(OrderStatus::options()),
            DateFilter::new(Order::placed_at).label("Placed"),
            TernaryFilter::new(Order::shipped_at).label("Shipped"),
        ))
        .filters_layout(FiltersLayout::AboveContent)
        .filters_form_columns(
            Responsive::new(1)
                .at(ContainerSize::Sm, 2)
                .at(ContainerSize::Lg, 4),
        )
}
# fn main() {}
```

A count of 3 gives three columns at 42 rem, two at 28 rem and one below. [Grid, Flex and container sizes](../forms/grid-and-flex.md) lists the breakpoints. See [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.filters_form_columns).

## Size the popover or the modal

Use `filters_form_width` and `filters_form_max_height` to size popup controls:

```rust,standalone_crate
# use app::*;
use halogen::table::{
    DateFilter, FiltersLayout, SelectFilter, Table, TernaryFilter, TextColumn, Width,
};
use crate::models::*;
use halogen::HasOptions;

fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((TextColumn::new(Order::number),))
        .filters((
            SelectFilter::new(Order::status).options(OrderStatus::options()),
            DateFilter::new(Order::placed_at).label("Placed"),
            TernaryFilter::new(Order::shipped_at).label("Shipped"),
        ))
        .filters_layout(FiltersLayout::Modal)
        .filters_form_width(Width::ThreeExtraLarge)
        .filters_form_max_height("70vh")
}
# fn main() {}
```

Popovers default to `Width::Small`, 24 rem, or enough width for their configured columns. Modals default to `Width::Large`. Both remain within the window.

Maximum height accepts a positive CSS length in `px`, `rem`, `em`, `vh`, `dvh` or `svh`. Invalid values panic with "a filters form's max height is a CSS length such as `32rem`, not `…`".

## Group the filters into grids and sections

`filters_form_schema` arranges named filters. Pass a tuple of up to eight parts, or an array or `Vec` of one kind. `FiltersGrid` gives its filters a column count. `FiltersSection` adds a heading, optional description and optional columns. `collapsible()` lets users fold the section away:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{
    FilterValue, FiltersGrid, FiltersLayout, FiltersSection, QueryFilter,
    SelectFilter, Table, TernaryFilter, TextColumn, Width,
};
use laravel::db::Builder;

use crate::models::{Category, Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name).searchable(),))
            .filters((
                SelectFilter::new(Product::status).options(ProductStatus::options()),
                SelectFilter::relationship(Product::category, Category::name)
                    .label("Category"),
                TernaryFilter::new(Product::featured),
                QueryFilter::new("low_stock").label("Low stock").toggle(),
            ))
            .filters_layout(FiltersLayout::Modal)
            .filters_form_width(Width::TwoExtraLarge)
            .filters_form_schema((
                FiltersGrid::new(3).filters(["status", "category", "featured"]),
                FiltersSection::new("Inventory")
                    .description("Reordered below 10 units.")
                    .collapsible()
                    .filters(["low_stock"]),
            ))
    }

    #[filter("low_stock")]
    fn low_stock(
        query: Builder<Product>,
        _user: &User,
        _value: &FilterValue,
    ) -> Builder<Product> {
        query.filter(Product::stock.lt(10))
    }
}
# fn main() {}
```

Unplaced filters follow the declared parts. Parts without visible filters are omitted. The boot check rejects unknown names and duplicate placements:

```text
ProductResource's filters form lays out a `stock` filter, which isn't among its table's filters
ProductResource's filters form lays the `status` filter out twice
```

## Keep the everyday filters in view

Use [`always_on`](filter-basics.md#always_on) for frequently used controls. Once one filter declares it, others appear only when active or added through **Add filter**.

## Load only the filters a list uses

Controls load when drawn, with placeholders reserving their space. Popup triggers stay disabled while controls load. Calendars, query builders, custom forms, searchable options and **Add filter** load with the first list that needs them.

## See also

- Concept: [Filters](filters.md)
- Reference: [Filter basics](filter-basics.md)
- How-to: [Lay out a table on every screen](layout.md)
- Reference: [`QueryFilter`](query-filter.md), used for **Low stock** above
