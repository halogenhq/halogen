---
title: Add widgets to a resource's pages
description: Show stats and charts above or below a resource's list and its records' edit and View pages, and choose which pages show each.
type: how-to
related:
  - dashboards-and-widgets/write-a-widget
  - dashboards-and-widgets/stats
  - resources/list-page
  - testing/pages-and-widgets
prerequisites:
  - dashboards-and-widgets
filament: Resource widgets
---

Show the catalog's stock above the products list, and a customer's orders below their edit page, with the same widgets a dashboard shows.

Before you start: a widget is a type that implements `Widget`, as [Write a widget](../dashboards-and-widgets/write-a-widget.md) shows.

## Show a widget above the list

`header_widgets` lists the widgets above a resource's pages, and `footer_widgets` the widgets below them. Both take and return the panel's `Widgets<User>`, the same list a dashboard fills, so a widget is written once and placed wherever it answers a question. The admins restock from the products list, so it opens with what's running out:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// The active products, and how many of them are low on stock or sold out.
pub struct StockLevels;

impl Widget for StockLevels {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let active = || {
            context
                .scope::<Product>(Product::query())
                .filter(Product::status.eq(ProductStatus::Active))
        };
        Ok(StatsOverviewWidget::new([
            Stat::count::<Product>().query(active()).label("Active products").await?,
            Stat::count::<Product>()
                .query(active().filter(Product::stock.between(1, 9)))
                .label("Low on stock")
                .await?
                .description("Below 10 units")
                .icon(Icon::TriangleExclamationPoint)
                .color(Color::Warning),
            Stat::count::<Product>()
                .query(active().filter(Product::stock.le(0)))
                .label("Sold out")
                .await?
                .color(Color::Danger),
        ]))
    }
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<StockLevels>(|widget| widget.on(WidgetPage::Index))
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required().max_length(255),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The three stats sit between the page's header and the table. They load right after the page, so the list never waits for them.

## Choose the pages that show a widget

A widget in `header_widgets` or `footer_widgets` shows on the list and on every record's edit and View pages. `on` places it on one page alone; call it once for each page that shows it, as in `widget.on(WidgetPage::Edit).on(WidgetPage::View)`:

| `WidgetPage` | The page | What the widget reads |
|---|---|---|
| `Index` | The list | `context.table_query()`: the list's search, filters, sort and tab |
| `Edit` | A record's edit page | `context.record_key()`: the record's route key |
| `View` | A record's View page | `context.record_key()` |

The pages left out neither show the widget nor compute its data nor load its code. `context.page()` tells the widget which page it is on, and is `None` on a dashboard.

## Show a record's figures under its pages

A widget on an edit or View page reads the record's route key and queries what belongs to it. The team checks a customer's history before answering them:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

/// The orders a customer placed and what they spent, cancelled orders left out.
pub struct CustomerOrders;

impl Widget for CustomerOrders {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let key = context.record_key().and_then(|key| key.parse::<i64>().ok());
        let Some(customer) = key else {
            return Ok(StatsOverviewWidget::new([]));
        };
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::customer_id.eq(customer))
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        Ok(StatsOverviewWidget::new([
            Stat::count::<Order>().query(paid()).label("Orders").await?,
            Stat::sum(Order::total).query(paid()).label("Spent").await?.money("USD"),
        ]))
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<CustomerOrders>(|widget| {
            widget.on(WidgetPage::Edit).on(WidgetPage::View)
        })
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}
# fn main() {}
```

The key is text, as the URL carries it, so the widget parses it as the model's route key: an `i64` for a customer, the slug for a product. The page has already found the record within the resource's scope and the policy, but the widget's own query runs as you write it, so narrow it as the sample does.

## Count only what the user may see

`context.scope::<M>(query)` narrows a query of a model to what the user reaches through that model's resource in the panel: its [`query` scope](scoping.md), and the request's tenant in a panel with [tenants](../panels/tenancy.md). A widget that counts through it counts what the list shows. A model without a resource keeps its query.

A widget on the list can also follow the table's state through `context.table_query()`, whose `search`, `filters` and `sort` are the list's as the URL carries them, so a stat can count the records that the list's filters select.

## Set a widget's other options

`add_with` takes every option a dashboard's widget does, and they work the same on a resource's pages: `can_view` to show the widget to some users, `poll` and `live` to refresh it, `cache`, `eager` to send its data with the page, `visible_from` for a container size, and `column_span`. [Write a widget](../dashboards-and-widgets/write-a-widget.md) describes each. A widget the user may not view is neither shown nor computed.

Only the admins restock, so the stock levels show to the users whom `ProductPolicy::create` allows, and refresh every minute while the list is open. In `ProductResource`'s `impl`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use std::time::Duration;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
# use crate::models::{ProductPolicy, User};
# pub struct StockLevels;
# impl Widget for StockLevels {
#     type User = User;
#     type Filters = ();
#     type Content = StatsOverviewWidget;
#     async fn content(_context: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
#         Ok(StatsOverviewWidget::new([]))
#     }
# }
fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add_with::<StockLevels>(|widget| {
        widget
            .on(WidgetPage::Index)
            .can_view(ProductPolicy::create)
            .poll(Duration::from_secs(60))
    })
}
# fn main() {}
```

## What the boot checks

The panel checks each resource's widgets when it starts, and doesn't boot when:

- the same widget is in both `header_widgets` and `footer_widgets` on the same page: place each on other pages with `on`;
- a dashboard's widget calls `on`, since a dashboard shows each of its widgets;
- a widget draws a custom component that no asset module registers.

A [nested resource](nested-resources.md) refuses widgets, and a resource over a [record store](record-stores.md) declares none: `header_widgets` there fails to compile.

## Test the widgets

A widget's data is a prop of the page, which the panel's test helpers read on the list, the edit page and the View page. See [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

## See also

- How-to: [Write a widget](../dashboards-and-widgets/write-a-widget.md)
- Reference: [Stats widgets](../dashboards-and-widgets/stats.md)
- How-to: [Customize the List page](list-page.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
