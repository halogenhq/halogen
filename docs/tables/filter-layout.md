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

Place filters around a list and choose whether edits apply immediately or wait for **Apply**.

Before you start: read [Filters](filters.md) for how declarations narrow the list query.

## Keep the filters behind the Filters button

By default, **Filters** opens a popover with the controls. Its badge counts active filters, and **Reset** appears when a filter applies. The toolbar holds search, toolbar actions, **Filters** and **View**; a selection bar replaces it while records are selected.

Declare the default layout explicitly in the resource's `table`:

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

Filters stay outside the toolbar row. On phones, popup controls open in a bottom sheet.

## Put the filters beside the list

Choose a position with `filters_layout`:

| `FiltersLayout` | The filters |
|---|---|
| `Dropdown` | In a popover behind the **Filters** button, the default |
| `Modal` | In a modal behind the **Filters** button, under the same heading and **Reset** |
| `AboveContent` | Above the table |
| `AboveContentCollapsible` | Above the table, under a **Hide filters** button that folds them away |
| `BelowContent` | Below the table and its pagination |
| `BeforeContent` | In an aside at the table's start |
| `AfterContent` | In an aside at the table's end |
| `BeforeContentCollapsible` | In an aside at the table's start, which **Hide filters** folds away |
| `AfterContentCollapsible` | In an aside at the table's end, which **Hide filters** folds away |

An aside keeps frequently used order filters visible:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Collapsible layouts start expanded. Their button alternates between **Hide filters** and **Show filters**. Asides provide a **Filters** landmark for screen readers.

## Let the list's width decide

Filter placement responds to the list container:

- Above and below layouts appear from `Xl3`, 48 rem.
- Asides appear from `Xl4`, 56 rem, and occupy 20 rem.
- Narrower containers use the popup, retaining active chips beneath the toolbar.
- Below `Md`, 28 rem, **View** includes filters before sort, grouping and columns. It counts active filters and opens in a bottom sheet.

See [Lay out a table on every screen](layout.md) for the table's other responsive controls.

## Choose when the filters apply

Inline filters apply when changed. Typed query-builder rules and custom-form values wait 500 ms after typing stops. Popup, modal, sheet and narrow **View** filters collect a draft instead.

**Apply** shows the number of changed filters, announces that count to screen readers and stays disabled without changes. Submitting applies the draft in one visit and closes the popup.

Use `defer_filters()` to require **Apply** for inline filters:

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::{FiltersLayout, Table};
# fn table(table: Table<Order>) -> Table<Order> {
table
    .filters_layout(FiltersLayout::AboveContent)
    .defer_filters()
# }
# fn main() {}
```

`without_deferred_filters()` makes popup filters live too. See [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.defer_filters).

## Arrange the filters in columns

Controls display labels above them, except switches and checkboxes, which use adjacent labels. Query builders span the grid. The default grid fits up to four columns with 14 rem each: one in a popover, sheet or aside, two in a modal, and up to four above a wide table.

Set `filters_form_columns` with a maximum count or explicit responsive sizes:

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::{ContainerSize, FiltersLayout, Responsive, Table};
# fn table(table: Table<Order>) -> Table<Order> {
table
    .filters_layout(FiltersLayout::AboveContent)
    .filters_form_columns(
        Responsive::new(1)
            .at(ContainerSize::Sm, 2)
            .at(ContainerSize::Lg, 4),
    )
# }
# fn main() {}
```

A count of 3 produces three columns at 42 rem, two at 28 rem and one below. [Grid, Flex and container sizes](../forms/grid-and-flex.md) lists the breakpoints. See [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.filters_form_columns).

## Size the popover or the modal

Set `filters_form_width` and `filters_form_max_height` to size popup controls:

```rust,standalone_crate
# use app::models::Order;
# use halogen::table::{FiltersLayout, Table, Width};
# fn table(table: Table<Order>) -> Table<Order> {
table
    .filters_layout(FiltersLayout::Modal)
    .filters_form_width(Width::ThreeExtraLarge)
    .filters_form_max_height("70vh")
# }
# fn main() {}
```

The default popover width is `Width::Small`, 24 rem, or enough for the configured columns. Modals default to `Width::Large`; both stay within the window. Maximum height accepts a positive CSS length in `px`, `rem`, `em`, `vh`, `dvh` or `svh`. Invalid values panic with "a filters form's max height is a CSS length such as `32rem`, not `…`".

## Group the filters into grids and sections

Use `filters_form_schema` to arrange named filters. It accepts a tuple of up to eight parts, or an array or `Vec` of one kind. `FiltersGrid` gives a set its own columns. `FiltersSection` adds a heading, optional description and optional columns; `collapsible()` lets users fold it away:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::HasOptions;
use halogen::form::{Form, TextInput};
use halogen::table::{
    FilterValue, FiltersGrid, FiltersLayout, FiltersSection, QueryFilter, SelectFilter,
    Table, TernaryFilter, TextColumn, Width,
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

Unplaced filters follow the declared parts. Parts without visible filters are omitted. Unknown filter names and duplicate placements fail the boot check:

```text
ProductResource's filters form lays out a `stock` filter, which isn't among its table's filters
ProductResource's filters form lays the `status` filter out twice
```

## Keep the everyday filters in view

Mark frequently used controls with [`always_on`](filter-basics.md#always_on). Once any filter has that setting, others appear only when active or added through **Add filter**.

## Load only the filters a list uses

Filter controls load when drawn, with placeholders reserving their space. Popup triggers remain disabled while their controls load. Calendars, query builders, custom forms, searchable option lists and **Add filter** load with the first list that needs them.

## See also

- Concept: [Filters](filters.md)
- Reference: [Filter basics](filter-basics.md)
- How-to: [Lay out a table on every screen](layout.md)
- Reference: [`QueryFilter`](query-filter.md), the "Low stock" filter above
