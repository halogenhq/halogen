---
title: Customize the List page
description: Customize a resource's list with header actions, widgets, tabs, an empty state and a width, and add actions and columns to every list.
type: how-to
related:
  - tables
  - tables/tabs
  - tables/empty-state
  - resources/widgets
  - resources/authorization
prerequisites:
  - resources
filament: ListRecords
---

Put the actions, table views and summaries the team needs on a resource's List page, and the actions and columns that every list shares on the panel.

First [define and register the resource](create-a-resource.md). The [table guide](../tables/index.md) owns columns, search, filters and pagination; [Resources](index.md) explains the page around them.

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

**Cancel unpaid orders** opens a confirmation, and sits before the **New order** button. Its authorization hides it from staff and refuses a direct run with `403`. Actions that don't fit move into **More**.

The function replaces the default placement of imports and exports, so include `add_import()` or `add_export()` to keep either. A header action that needs a record fails the boot. The `create` policy method decides whether **New order** shows.

## Add a summary above the records [#put-widgets-above-the-list]

Register header or footer widgets, and restrict them to `WidgetPage::Index` when they need the list's context:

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

Deferred content lets the list show before its figures arrive. [Resource widgets](widgets.md) explains their scopes and the query around them.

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

The URL keeps the chosen tab, such as `?tab=pending`. A tab narrows the records inside the resource's access scope. Add [tab badges](../tables/tabs.md) when the team needs counts.

## Explain an empty list

Give the empty table a heading, a description and an icon:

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

`empty_state_action::<A>()` offers one of the list's header actions in the empty state. A search or filter that matches nothing shows a message of its own with controls that reset it, so an empty list never reads as a query that is too narrow.

## Set heading and width

The navigation label gives the page its heading, and a top-level list leaves out the breadcrumb that would repeat it. Set a width for the resource when the panel's default doesn't suit its table:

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

The page shows the header, the widgets, the tabs, the toolbar, the rows and the pagination, in that order. Selecting rows replaces the toolbar's content with the selection's count and the bulk actions. Rows turn into cards by the table's container width; see [table layout](../tables/layout.md).

## Add actions and columns to every resource

`Panel::resources_with` adds actions and columns to every resource's list, your plugins' resources among them, as Filament's `configureUsing` does for its tables. Its closure receives each resource's `ResourceIdentity` and the `ResourceAdditions` to build on, and runs once as the panel boots, after its plugins register:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use std::collections::BTreeMap;

use halogen::action::PanelRecordAction;
use halogen::json::Value;
use halogen::{
    Action, ActionDefinition, ActionResult, Icon, Notification, Panel, PanelColumn,
    RecordAbility, ResourceIdentity,
};

use crate::models::{ActivityEntry, Role, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).resources_with(|resource, additions| {
        // An order's items list under their order, which is what an admin looks at.
        if resource.parent_model().is_some() {
            return additions;
        }
        additions
            .add_record_action::<FlagForAdmin>()
            .add_column(PanelColumn::new("changes", changes).toggleable())
    })
}

/// How many changes the activity log holds for each listed record.
async fn changes(
    slug: &str,
    keys: &[String],
    _user: Option<&User>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let entries = ActivityEntry::query()
        .filter(ActivityEntry::resource.eq(slug) & ActivityEntry::record_key.is_in(keys))
        .get()
        .await?;
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for key in entries.into_iter().filter_map(|entry| entry.record_key) {
        *counts.entry(key).or_default() += 1;
    }
    Ok(counts.into_iter().map(|(key, count)| (key, Value::from(count))).collect())
}

/// Asks the shop's admins to look at a record that seems wrong, from any list.
#[derive(Action)]
pub struct FlagForAdmin;

impl PanelRecordAction<User> for FlagForAdmin {
    type Input = ();

    const ABILITY: RecordAbility = RecordAbility::View;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition.label("Flag for an admin").icon(Icon::Flag)
    }

    async fn handle(
        user: &User,
        resource: &dyn ResourceIdentity<User>,
        key: &str,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
        for admin in &admins {
            Notification::new(format!("{} flagged {} {key}", user.name, resource.slug()))
                .send_to_database(admin)
                .await?;
        }
        Ok(ActionResult::success("The admins will take a look."))
    }
}
# fn main() {}
```

**Flag for an admin** shows on each row that the member may view, after the resource's own record actions, and the **Changes** column follows its own columns. The column's function receives the resource's slug, the route keys of the page's records and the user, and returns a value for each route key; a record without one shows an empty cell. An added column sorts and searches nothing.

| Addition | Method | Shows | Needs |
|---|---|---|---|
| Header action | `add_header_action::<A>()`, `A: PanelResourceAction<User>` | The list's header | Its `ABILITY` of the policy, `view_any` by default, then its own `authorize` |
| Record action | `add_record_action::<A>()`, `A: PanelRecordAction<User>` | Each row | Its `ABILITY` over the record: `view`, `update` by default, or `delete` |
| Bulk action | `add_bulk_action::<A>()`, `A: PanelBulkAction<User>` | The toolbar, over the selected rows | Its `ABILITY` over each selected record |
| Column | `add_column(PanelColumn::new(name, values))` | After the table's own columns | The list's `view_any` |

Each resource's policy decides the actions it gains. An action shows only where its ability allows the member, and its run asks the policy that ability again, and no other: a record outside the member's scope answers `404`, one that the policy denies `403`, and a bulk run rejects each selected record that the policy denies. An action that sets `requires_password_confirmation` asks for the password first, as [a resource's own action](../actions/confirmation.md#ask-for-the-password-first) does.

With the panel's `database_transactions` on, a record action runs in a transaction that holds its record locked from that check to its end, and a bulk action gets one for each record. An `atomic` bulk action runs the whole selection in one transaction, whatever the panel's setting: a failure rolls back every record, reports that record as failed and the others as not attempted, and a `Skip` rolls back its own record alone, as [Run on all or none](../actions/bulk-actions.md#run-on-all-or-none) describes. A store-backed resource has no transaction, so an `atomic` run on its records fails before it writes any. The actions are typed by the panel's user rather than by a resource: `handle` receives the resource's `ResourceIdentity`, and a record's route key.

The boot fails when an addition takes a name that the resource's own actions or columns use, and when a record or bulk action needs `restore` or `force_delete`, which a list's rows don't carry. An added action that sets a rate limit or takes a file upload panics as the panel boots, since its runs belong to no resource of its own. So does a header or record action that is `atomic` or sets `success_notification_title` or `failure_notification_title`, which only a bulk run reads.

## Verify the list

Check the list as an authorized and as a denied user, then try its tabs, its empty state and each action that the panel adds to it. A row in a list grants neither Edit nor Delete: each operation checks its own ability.

## See also

- How-to: [Save and share views](../tables/saved-views.md)
- How-to: [Authorize a resource](authorization.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
