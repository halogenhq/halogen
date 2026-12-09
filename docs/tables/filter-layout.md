---
title: Lay out filters
description: Put a list's filters in a popover, a modal, above the table or in an aside, arrange them in grids and sections, and choose when they apply.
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

Place a list's filters where the people who use it work through them, from a popover that keeps the list's whole width to an aside that keeps every filter in view, and decide whether each change applies at once or waits for **Apply**.

Before you start: [Filters](filters.md) explains how a list's filters narrow its query.

## Keep the filters behind the Filters button

A list's toolbar is one row at every width: the search, the list's toolbar actions, then a **Filters** button and a **View** button. Unless the table chooses another place, the filters wait behind **Filters**, whose badge counts the filters in effect. The button opens a popover headed "Filters", with **Reset** beside the heading once a filter applies, and the list keeps its whole width for its records. On a phone, the popover is a sheet that rises from the bottom of the screen.

Name the layout when you want whoever reads the table to see where its filters go:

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

No filter ever moves into the toolbar's row, so it holds the same controls whatever the number of filters. While records are selected, the selection bar takes the row's place.

## Put the filters beside the list

`filters_layout` takes the place of the filters, a `FiltersLayout`:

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

The staff work through the orders list all day, by status, customer and date, so its filters sit in an aside that they fold away when they need the room:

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

A collapsible layout starts unfolded, and its button reads **Show filters** while the filters are folded away. An aside is a "Filters" landmark for screen readers.

## Let the list's width decide

A layout that sets the filters beside the records needs room for them. The list measures its own width rather than the window's, so a list beside a docked sidebar, in a narrow content area or on a tablet gets what fits its region:

- filters above or below the table show once the list is 48 rem wide, the `Xl3` container size;
- an aside, 20 rem wide, shows once the list is 56 rem wide, `Xl4`;
- in a narrower list, the layout gives way to the **Filters** button and its popover, and the chips of the filters in effect stay under the toolbar;
- below 28 rem, `Md`, as on a phone, the **Filters** button joins **View**. The **View** button counts the filters in effect and opens them first, above the sort, the group and the columns, in a sheet from the bottom of the screen.

The orders' aside therefore shows on a desktop, and on a phone the same filters open from **View** without taking room from the orders. [Lay out a table on every screen](layout.md) covers the rest of the list's behaviour by width.

## Choose when the filters apply

Filters beside the list are live: picking a choice reloads the list at once, and typing in a query builder's rule or a custom filter's field reloads it half a second after the last keystroke. Filters behind a button wait instead, in the popover, the modal, the sheet or a narrow list's **View**. Their changes collect until the user presses **Apply**, which counts them, as **Apply 3**, read by screen readers as "3 changes". It stays disabled while there are none. Apply reloads the list once for all the changes and closes what it sits in.

Make the filters beside the list wait for **Apply** too, for a costly list query or filters that people set several at a time:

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

`without_deferred_filters()` does the opposite: the filters behind a button apply as they change, in the sheet and **View** too, with no **Apply**. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.defer_filters)

## Arrange the filters in columns

In every layout the filters sit in a grid, each label above its control. A checkbox's or a switch's label sits beside it, and a query builder spans the grid's whole width. The grid takes as many of four columns as keep 14 rem each where the filters show: one in a popover, a sheet or an aside, two in a modal, and up to four above or below a wide table.

`filters_form_columns` sets another count. A number follows the same rule up to that many columns: `filters_form_columns(3)` gives three columns where the filters' place is 42 rem wide, two from 28 rem, and one below. A `Responsive` sets the count at each container size:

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

[Grid, Flex and container sizes](../forms/grid-and-flex.md) lists the sizes. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.Table.html#method.filters_form_columns)

## Size the popover or the modal

`filters_form_width` sets the popover's or the modal's width, a `Width`. Without it, a popover is `Width::Small`, 24 rem, unless `filters_form_columns` sets columns, when it grows as wide as its most columns need, and a modal is `Width::Large`. Either stays within the window. `filters_form_max_height` limits how tall the filters grow before they scroll:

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

A height is a positive length in `px`, `rem`, `em`, `vh`, `dvh` or `svh`. Anything else panics as the panel builds the table, with "a filters form's max height is a CSS length such as `32rem`, not `…`".

## Group the filters into grids and sections

`filters_form_schema` arranges the filters in parts, a tuple of up to 8, or an array or a `Vec` of one kind. Each part names its filters in the order it shows them:

- `FiltersGrid::new(columns)` gives its filters columns of their own, a number or a `Responsive`;
- `FiltersSection::new(heading)` puts its filters under a heading, with an optional `description` below it, in the form's columns or in `columns` of its own. With `collapsible()`, the heading folds them away.

The products' filters open in a modal: the catalog's state on one row, and the price and stock under a heading of their own.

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

The filters that no part names come after the parts, in the form's columns, and a part with none of its filters on screen is left out. The panel fails to boot when a part names a filter that the table lacks, or one that an earlier part placed:

```text
ProductResource's filters form lays out a `stock` filter, which isn't among its table's filters
ProductResource's filters form lays the `status` filter out twice
```

## Keep the everyday filters in view

Mark the filters that people use every day with [`always_on`](filter-basics.md#always_on). The others then show only while they filter the list, or once the user adds them from the **Add filter** menu below the filters, so a list with many filters stays short.

## Load only the filters a list uses

A list loads its filters' controls only when it draws them. The filters beside a list come in a chunk of their own, which loads with the first list that shows them, and a placeholder as tall as a row of filters holds their place until then. The popover, the modal and the sheet load the same way, and the **Filters** button stays disabled until they have. The date filter's calendar, the query builder, a custom filter's form, a select filter's searching list and the **Add filter** menu each load with the first list that has one, so a list's page carries only the filters it uses.

## See also

- Concept: [Filters](filters.md)
- Reference: [Filter basics](filter-basics.md)
- How-to: [Lay out a table on every screen](layout.md)
- Reference: [`QueryFilter`](query-filter.md), the "Low stock" filter above
