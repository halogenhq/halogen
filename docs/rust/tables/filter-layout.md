---
title: Lay out filters
description: Place and size table filters, arrange their controls and choose live or deferred application.
type: how-to
related:
  - tables
  - tables/filter-basics
  - tables/layout
  - layouts/grid-and-flex
prerequisites:
  - tables
filament: FiltersLayout
---

Place filter controls where they support the list and choose whether changes apply immediately or as a draft.

Before you start, declare a resource and its typed table as described in [Tables, queries and filters](index.md).

## Keep the filters behind the Filters button

The default Dropdown layout keeps controls in a popover behind **Filters**. Its badge counts active filters. Controls sit outside the toolbar’s search and action row; phones use a bottom sheet. Set the layout explicitly in the resource’s `table` if the declaration should show this choice.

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

## Put the filters beside the list

Set `filters_layout` to Dropdown or Modal for a popup, AboveContent or BelowContent for inline controls, or BeforeContent or AfterContent for an aside. AboveContent, BeforeContent and AfterContent also have Collapsible variants. Collapsible layouts start open and offer **Hide filters** and **Show filters**. An aside has a Filters landmark.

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

## Let the list's width decide

Inline above/below layouts appear from a 48rem table container; asides appear from 56rem and occupy 20rem. Narrower containers fall back to popups and chips below the toolbar. Below 28rem, **View** includes filters before its sort, group and column controls. The active-filter count opens a sheet.

## Choose when the filters apply

Inline controls normally apply changes immediately. Typed query-builder and custom-form input waits for a 500ms pause. Popovers, modals, sheets and narrow View controls collect a draft; **Apply** announces its change count and submits one visit.

Call `defer_filters()` for an Apply step on inline controls. Its opt-out, `without_deferred_filters()`, also makes popup changes apply immediately.

```rust,standalone_crate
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

## Arrange the filters in columns

Set `filters_form_columns` to a maximum numeric count or responsive declaration. The automatic grid fits up to four 14rem columns. Popovers, sheets and asides use one; modals use two. Query builders span the grid. Labels sit above inputs except adjacent switch and checkbox labels.

```rust,standalone_crate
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

## Size the popover or the modal

Use `filters_form_width` for popup width and `filters_form_max_height` for its scrollable height. Popovers default to `Width::Small` and modals to `Width::Large`, constrained by the window. Height accepts positive CSS lengths in px, rem, em, vh, dvh or svh. Invalid lengths panic while building the declaration.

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

## Group the filters into grids and sections

Pass named filter placements to `filters_form_schema`. `FiltersGrid` sets a column count; `FiltersSection` adds a heading, description, columns and optional collapsibility. Tuples mix up to eight parts; arrays or vectors hold one kind. Unplaced filters follow the parts; empty parts disappear. Unknown and duplicate placements fail boot.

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

```text
ProductResource's filters form lays out a `stock` filter, which isn't among its table's filters
ProductResource's filters form lays the `status` filter out twice
```

## Keep the everyday filters in view

Mark frequently used restrictions `always_visible()`. Once any filter declares that option, other controls appear only while active or after **Add filter**.

## Load only the filters a list uses

Controls load when drawn, reserving space with placeholders. Popup triggers remain disabled during that load. Calendars, query builders, custom forms, searchable choices and Add filter load with the first list that uses them.

## See also

- Reference: [Column basics](column-basics.md)
- How-to: [Search a table](search.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test tables](../testing/tables.md)
