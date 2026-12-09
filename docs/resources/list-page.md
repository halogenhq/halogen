---
title: Customize the List page
description: Add header actions, widgets, tabs and an empty state to a resource's list, and set its title and width.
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

Shape the page a resource opens on, such as Shop's orders, which the team works through by status every day.

Before you start: the resource exists ([Create a resource](create-a-resource.md)). The columns, filters, search and pagination of the list belong to its table, which [Tables](../tables/index.md) covers.

## Know the page's regions

The list, at `/admin/orders`, stacks the same regions on every resource, from the top:

1. The header: the page's title, and its actions in one row, with **New order** last as the primary action.
2. The [header widgets](#put-widgets-above-the-list), when the resource places any there.
3. The [tabs](#split-the-list-into-tabs), when the table has any.
4. The toolbar, in one row at every width: the search, the toolbar's actions, the **Filters** button, and a **View** button with the sort, the groups, the column manager and the saved views.
5. The records, as rows, or as cards on a phone.
6. The pagination, whose previous and next buttons show at every width, and whose page numbers and summary show as the list's width allows.

Selecting records puts the selection bar in the toolbar's row, with the count and the [bulk actions](../actions/bulk-actions.md). Everything under the header lays out by the width of its own region rather than the window's, so the list reads the same beside a docked sidebar, on a tablet and on a wide screen. [Lay out a table on every screen](../tables/layout.md) covers rows, cards and the filters' place.

## Add an action to the header

`index_header_actions` lists the header's actions. An action there runs on no record, so it is a resource action, or the list's export or import. An admin cancels the orders that waited two weeks for a payment that never came:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The header shows **Cancel unpaid orders** before **New order**, outlined, and asks for confirmation before it runs. A member of the staff doesn't see it, and a request that runs it anyway answers `403`. Actions that don't fit the header's width move into a **More** menu.

Without `index_header_actions`, the header holds the import and the export that the resource configures, unless its toolbar shows them. Declaring the function replaces that default whole, so add `add_export()` or `add_import()` to keep them. A record action, which needs a record, fails the boot here. [Place actions on pages](../actions/placing-actions.md) lists every place and what it accepts.

**New order** shows to a user whom the policy's `create` allows, and the page has it whatever `index_header_actions` returns.

## Put widgets above the list

`header_widgets` places widgets above the list, and `footer_widgets` below it. `on(WidgetPage::Index)` keeps a widget to the list, so the orders' pages don't repeat it:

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

A widget's data loads once the page has shown, so a slow chart never holds up the list. [Add widgets to a resource's pages](widgets.md) covers placing them on the edit and View pages too, and counting what the list shows.

## Split the list into tabs

Tabs are part of the table. Shop's orders open on **All**, with a tab per status, and count the pending and processing orders on their tabs:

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

The open tab is in the URL, as `/admin/orders?tab=pending`, so a link or a reload opens it again. [Add tabs to a list](../tables/tabs.md) covers tab queries, badges and the default tab.

## Design the empty state

A list without a single record shows its empty state in place of the table: "No orders" under an icon, unless the table says otherwise. In the resource's `table`:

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

`empty_state_action::<A>()` offers one of the list's header actions there, such as an import. [Design the empty state](../tables/empty-state.md) covers the action and a component of your own. A search or a filter that matches nothing shows "No orders match" instead, with a button that resets the filters.

## Set the title and the width

The page's title, heading and breadcrumbs come from the resource's labels: the list of `Order` is titled "Orders", and has no breadcrumbs, since a lone crumb would only repeat the heading. [Set labels, URLs and navigation](labels-and-urls.md) renames them.

The list spans the panel's content width. `max_content_width` gives a resource's pages a width of their own, as a list with many columns takes the whole window:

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

[Set the layout](../panels/layout.md) sets the panel's own width.

## See also

- Reference: [`TextColumn`](../tables/text-column.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Save and share views](../tables/saved-views.md)
- Testing: [Test tables](../testing/tables.md)
