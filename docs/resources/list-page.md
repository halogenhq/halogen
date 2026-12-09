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

Arrange the actions, widgets and table state the team uses when working through a resource's records.

Before you start: [Create a resource](create-a-resource.md). Configure columns, filters and pagination through [Tables](../tables/index.md).

## Add an action to the header

Return resource actions from `index_header_actions`. This example lets admins cancel orders awaiting payment:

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

**Cancel unpaid orders** appears before the primary **New order** button and asks for confirmation. Its authorization hides it from staff and refuses a direct run with `403`. Header actions that don't fit move into **More**.

Declaring this function replaces the default import and export placement. Include `add_import()` or `add_export()` to retain them. A header action requiring a record fails the boot check. [Place actions on pages](../actions/placing-actions.md) lists the supported action types.

The policy's `create` controls **New order** independently of your header list.

## Know the page's regions

The list at `/admin/orders` has a header, optional [header widgets](#put-widgets-above-the-list), [tabs](#split-the-list-into-tabs), a toolbar, records and pagination. The toolbar holds search, actions, **Filters**, and **View** for sort, groups, columns and saved views.

Selecting records replaces the toolbar content with the selection count and [bulk actions](../actions/bulk-actions.md). Table regions respond to their container's width. [Lay out a table on every screen](../tables/layout.md) covers row and card layouts and pagination controls.

## Put widgets above the list

Place widgets with `header_widgets` or `footer_widgets`. Restrict them to the list with `WidgetPage::Index`:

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

Widget data loads after the page unless configured eagerly. [Add widgets to a resource's pages](widgets.md) covers record-specific widgets and scoped counts.

## Split the list into tabs

Define tabs on the table. Shop's orders use status tabs with counts for work awaiting attention:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Tab, Table, TextColumn};
use halogen::{Color, Icon};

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
                    .filter(Order::status, OrderStatus::Pending)
                    .badge_count()
                    .badge_color(Color::Warning),
                Tab::new("shipped")
                    .icon(Icon::Truck)
                    .filter(Order::status, OrderStatus::Shipped),
            ])
    }
}
# fn main() {}
```

The active tab appears in the URL, such as `?tab=pending`, and survives reloads. [Add tabs to a list](../tables/tabs.md) describes conditions, badges and defaults.

## Design the empty state

Configure the table's empty-state icon and text:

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

`empty_state_action::<A>()` offers a list header action there. [Design the empty state](../tables/empty-state.md) covers custom content. A search or filter with no matches shows a separate message and a filter-reset button.

## Set the title and the width

The navigation label supplies the list heading. A top-level list has no breadcrumb repeating that heading; [Set labels, URLs and navigation](labels-and-urls.md) covers its labels.

Use `max_content_width` for a resource-specific width:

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

Otherwise the panel's width applies. [Set the layout](../panels/layout.md) configures that default.

## See also

- Reference: [`TextColumn`](../tables/text-column.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Save and share views](../tables/saved-views.md)
- Testing: [Test tables](../testing/tables.md)
