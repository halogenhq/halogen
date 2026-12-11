---
title: Customize the List page
description: Customize a resource list with header actions, widgets, tabs, empty-state content and a content width.
type: how-to
related:
  - tables
  - tables/tabs
  - tables/empty-state
  - resources/widgets
prerequisites:
  - resources
filament: ListRecords
---

Put the actions, table views and summaries the team needs on the resource's List page.

First [define and register the resource](create-a-resource.md). The [table guide](../tables/index.md) owns column, search, filter and pagination configuration; [Resources](index.md) explains the surrounding page.

## Offer header actions

Declare resource actions in `index_header_actions`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Orders list with Cancel unpaid orders and New order buttons in its header, a search field and three order numbers."}
# use app::*;
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::time::{Dates, ToSpan};

use crate::models::{Order, OrderPolicy, OrderStatus, User};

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
        table.columns((TextColumn::new(Order::number).searchable(),))
    }

    fn index_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_action::<CancelUnpaidOrders>()
    }
}

/// Cancels the orders whose payment hasn't cleared in two weeks.
#[derive(Action)]
pub struct CancelUnpaidOrders;

impl ResourceAction<OrderResource> for CancelUnpaidOrders {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Cancel unpaid orders")
            .icon(Icon::CircleX)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin cancels unpaid orders."),
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let cutoff = laravel::now().minus(14.days());
        let unpaid = Order::query()
            .filter(Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff))
            .get()
            .await?;
        let count = unpaid.len();
        for mut order in unpaid {
            order.update().status(OrderStatus::Cancelled).await?;
        }
        Ok(ActionResult::success(format!("Cancelled {count} unpaid orders.")))
    }
}
# fn main() {}
```

**Cancel unpaid orders** opens a confirmation before the primary creation button. Its authorization hides it from staff and refuses a direct run with `403`. Actions that don't fit move into **More**.

The function replaces default import/export placement. Include `add_import()` or `add_export()` to retain either configured operation. A header action requiring a record fails boot. The separate `create` policy decides whether **New order** appears.

## Add a summary above the records [#put-widgets-above-the-list]

Register header or footer widgets and restrict them to `WidgetPage::Index` when they need list context:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::widgets::{WidgetPage, Widgets};

use crate::admin::widgets::OrdersByStatus;
use crate::models::{Order, OrderPolicy, User};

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
        table.columns((TextColumn::new(Order::number).searchable(),))
    }

    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<OrdersByStatus>(|widget| widget.on(WidgetPage::Index))
    }
}
# fn main() {}
```

Deferred content lets the list display before its figures finish. [Resource widgets](widgets.md) explains scopes and the surrounding query.

## Offer task views [#split-the-list-into-tabs]

Declare tabs in `table`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An Orders list with All, Pending and Shipped tabs above three order numbers."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Tab, Table, TextColumn};
use halogen::Icon;

use crate::models::{Order, OrderPolicy, OrderStatus};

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
            .tabs([
                Tab::new("all"),
                Tab::new("pending")
                    .icon(Icon::Clock)
                    .filter(Order::status, OrderStatus::Pending),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
            ])
    }
}
# fn main() {}
```

The URL retains the chosen tab, such as `?tab=pending`. Tabs narrow records inside the resource's access scope. Use [tab badges](../tables/tabs.md) when the team needs counts.

## Explain an empty list

Give the empty table a heading, description and icon:

```rust,standalone_crate
# use app::*;
# use halogen::Icon;
# use halogen::form::Form;
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
# #[halogen::resource(model = Order, policy = OrderPolicy)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         let table = table.columns((TextColumn::new(Order::number),));
table
    .empty_state_heading("No orders yet")
    .empty_state_description("Orders show here once a customer checks out.")
    .empty_state_icon(Icon::ShoppingCart)
#     }
# }
# fn main() {}
```

`empty_state_action::<A>()` can expose a list header action. Search and filter misses use a separate message with reset controls, so an empty dataset isn't confused with an overly narrow query.

## Set heading and width

The navigation label supplies the heading. A top-level list omits a redundant breadcrumb. Set a resource width when the panel default doesn't suit its table:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::Width;
# use halogen::form::Form;
# use halogen::table::{Table, TextColumn};
# use crate::models::{Order, OrderPolicy};
#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    max_content_width = Width::Full,
    record_title_attribute = Order::number
)]
# impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form
#     }
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
# }
# fn main() {}
```

The page orders header, widgets, tabs, toolbar, rows and pagination. Selecting rows replaces toolbar content with selection count and bulk actions. Responsive row/card presentation follows the table's container. See [table layout](../tables/layout.md).

## Verify the list

Check the list as both authorized and denied users, then exercise tabs and empty states. A row appearing in a list doesn't grant Edit or Delete; each operation still uses its policy.


## See also

- How-to: [Save and share views](../tables/saved-views.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
