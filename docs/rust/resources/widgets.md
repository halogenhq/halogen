---
title: Add widgets to resource pages
description: Register resource widgets, restrict their pages and users, and query figures within resource and tenant scopes.
type: how-to
related:
  - widgets/write-a-widget
  - widgets/stats
  - resources/list-page
  - testing/pages-and-widgets
prerequisites:
  - widgets
filament: Resource widgets
---

Place contextual summaries above or below a resource's List, Edit and View content.

[Write a widget](../widgets/write-a-widget.md) supplies the widget declaration. [Authorization](../concepts/authorization.md) explains the access boundary its data queries must respect.

## Register a list summary

Return `Widgets<User>` from `header_widgets` or `footer_widgets`:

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

The stock summary appears between the product heading and table. Deferred data lets records display before the count finishes. `eager` moves computation into the initial response when the page must wait for it.

## Select resource page kinds

Without restrictions, registrations appear on Index, Edit and View. Repeat `on` for every included page:

| Page | Context |
|---|---|
| `WidgetPage::Index` | `table_query()` gives table state. |
| `WidgetPage::Edit` | `record_key()` gives the route key. |
| `WidgetPage::View` | `record_key()` gives the route key. |

Excluded pages receive neither widget content nor component code. `page()` identifies the resource context and returns `None` on a dashboard.

## Compute record-specific figures

Use the route key to narrow the widget's own query:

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

Keys arrive as text: a customer key parses as `i64`, while products use slugs. The surrounding page authorizes its record before loading widgets, but doesn't automatically narrow arbitrary queries made by widget content.

## Retain scope and current filters

`context.scope::<M>(query)` applies the registered model resource's user and tenant scope. Without a registered resource, it leaves the query unchanged. On Index, also account for `table_query()` when the figure should match current search, filters and tabs. Access scope and table selection are separate restrictions.

## Set audience and refreshes

Configure registrations with `add_with`:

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

`visible_for` checks before sending schema or data. Shared widget options cover polling, live refresh, caching, responsive visibility and column span. Responsive hiding alone doesn't authorize content.

Overlapping registration of the same widget in header and footer fails boot. Use distinct `on` page sets to place it differently on different pages. Dashboard widgets can't use `on`; store-backed resources reject widget hooks. Nested widgets retain their parent context.

Check visibility and content from each registered resource page with the [widget assertions](../testing/pages-and-widgets.md), including a user denied access to the figures.


## See also

- Reference: [Stats widgets](../widgets/stats.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
