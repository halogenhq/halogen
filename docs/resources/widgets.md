---
title: Add widgets to a resource's pages
description: Register resource widgets, restrict their pages and users, and query figures within resource and tenant scopes.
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

Place stats, charts and tables above or below a resource's list and record pages.

Before you start: [Write a widget](../dashboards-and-widgets/write-a-widget.md) describes the `Widget` contract.

## Show a widget above the list

Register widgets through `header_widgets` or `footer_widgets`. Both use `Widgets<User>`, as a dashboard does:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// The active products, and how many of them are low on stock or sold out.
#[derive(Widget)]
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

This stock summary appears between the products heading and table. Its data loads after the page, so the list can display before the count finishes.

## Choose the pages that show a widget

Without a page restriction, resource widgets appear on Index, Edit and View. Call `on` for each page you want to include:

| Page | Context |
|---|---|
| `WidgetPage::Index` | `context.table_query()` supplies search, filters, sorting and tab |
| `WidgetPage::Edit` | `context.record_key()` supplies the record's route key |
| `WidgetPage::View` | `context.record_key()` supplies the record's route key |

For example, `.on(WidgetPage::Edit).on(WidgetPage::View)` excludes the list. Excluded pages don't load or compute the widget. `context.page()` identifies the resource page and is `None` on a dashboard.

## Show a record's figures under its pages

Use the record key to query data for the record being read or edited:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets};

use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

/// The orders a customer placed and what they spent, cancelled orders left out.
#[derive(Widget)]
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

Keys arrive as text. Parse a customer's key as `i64`; a product uses its slug. The page authorizes and scopes its record before loading widgets, but each widget must still narrow its own queries.

## Count only what the user may see

`context.scope::<M>(query)` applies the model resource's [scope](scoping.md) and the request's [tenant](../panels/tenancy.md). A model without a registered resource retains the supplied query.

On Index, use `context.table_query()` as well when a figure should follow the list's search, filters, tab or sort. Those conditions are separate from the access scope.

## Set a widget's other options

Use `add_with` for access and refresh options. This registration limits the widget to permitted users and polls once a minute:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use std::time::Duration;
# use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
# use crate::models::{ProductPolicy, User};
# #[derive(Widget)]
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
            .visible_for(ProductPolicy::create)
            .poll(Duration::from_secs(60))
    })
}
# fn main() {}
```

Dashboard options also apply here: `visible_for`, `poll`, `live`, `cache`, `eager`, `visible_from` and `column_span`. A user who can't view a widget receives neither its display nor its computed data.

## What the boot checks

Registering the same widget above and below the same page prevents boot. Use `on` to put those registrations on different pages. Dashboard registrations can't use `on`, and custom widget components must be registered by an asset module.

[Nested resource](nested-resources.md) widgets run under their parent context. A [store-backed resource](record-stores.md) doesn't accept widget functions.

## Test the widgets

Read widget data from the list, Edit or View props with the panel test helpers in [Test pages, dashboards and widgets](../testing/pages-and-widgets.md).

## See also

- How-to: [Write a widget](../dashboards-and-widgets/write-a-widget.md)
- Reference: [Stats widgets](../dashboards-and-widgets/stats.md)
- How-to: [Customize the List page](list-page.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
