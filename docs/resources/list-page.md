---
title: Customize the List page
description: Customize a resource list with header actions, widgets, tabs, empty-state content and a content width.
type: how-to
related:
  - tables
  - tables/tabs
  - tables/empty-state
  - resources/widgets
  - actions/placing-actions
prerequisites:
  - resources
filament: ListRecords
---

Choose the header actions, widgets and table presentation users need when working through a resource’s records.

Before you start: [Create a resource](create-a-resource.md). Set columns, filters and pagination through [Tables](../tables/index.md).

## Add an action to the header

Declare resource actions in `index_header_actions`. Shop’s order list offers admins an action that cancels orders awaiting payment:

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

**Cancel unpaid orders** precedes the primary **New order** button and opens a confirmation. Authorization hides the action from staff; a direct attempt returns `403`. Actions that exceed the header’s available space move into **More**.

Providing `index_header_actions` replaces the default import and export placement. Keep either by including `add_import()` or `add_export()`. The boot check rejects a header action that requires a record. [Place actions on pages](../actions/placing-actions.md) covers the supported kinds.

The resource policy checks `create` separately to decide whether **New order** appears.

## Know the page's regions

At `/admin/orders`, the list contains its header, optional [header widgets](#put-widgets-above-the-list), [tabs](#split-the-list-into-tabs), toolbar, records and pagination. Search, actions and **Filters** sit in the toolbar. **View** contains sort, grouping, column and saved-view controls.

Selecting rows replaces the toolbar’s content with a count and [bulk actions](../actions/bulk-actions.md). The table responds to its container’s width. [Lay out a table on every screen](../tables/layout.md) describes its row, card and pagination layouts.

## Put widgets above the list

Register widgets with `header_widgets` or `footer_widgets`. Use `WidgetPage::Index` when a widget belongs only on the list:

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

Widgets load their data after the page unless their registration requests eager loading. [Add widgets to a resource’s pages](widgets.md) explains record context and scoped counts.

## Split the list into tabs

Declare tabs on the table to offer views of pending and shipped orders. These tabs have no count badges:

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

Choosing a tab updates the URL, for example to `?tab=pending`, so the selection survives a reload. [Add tabs to a list](../tables/tabs.md) covers defaults, conditions and count badges.

## Design the empty state

Give a table without records an icon, heading and explanation:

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

Offer a list header action with `empty_state_action::<A>()`. [Design the empty state](../tables/empty-state.md) covers custom content. When search or filters find no matches, the table uses a separate message and offers to reset filters.

## Set the title and the width

The list heading uses the navigation label. A top-level list omits a breadcrumb that would repeat it. [Set labels, URLs and navigation](labels-and-urls.md) describes resource naming.

Set `max_content_width` to give this resource its own content width:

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

The panel’s width applies when the resource specifies none. [Set the layout](../panels/layout.md) covers that default.

## See also

- Reference: [`TextColumn`](../tables/text-column.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Save and share views](../tables/saved-views.md)
- Testing: [Test tables](../testing/tables.md)
