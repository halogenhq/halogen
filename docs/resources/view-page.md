---
title: Add a View page
description: Display a record with an infolist or read-only form, separate view authorization, header actions and related records.
type: how-to
related:
  - infolists
  - infolists/text-entry
  - resources/record-pages
  - actions/placing-actions
prerequisites:
  - resources
filament: ViewRecord
---

Give the team a read-only record page using the resource's form or a dedicated infolist.

Before you start: [Create a resource](create-a-resource.md).

## Lay the page out with an infolist

Declare `infolist` to organize a record with [entries](../infolists/index.md). This order summary shows the information the team needs while packing:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="The View page of order 10263 with an Edit button, showing its customer, Shipped status, total, dates, destination, two items and delivery notes."}
# use app::*;
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasOptions};

use crate::models::{Customer, Order, OrderItem, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.columns(2).components((
            TextEntry::relationship(Order::customer, Customer::name).label("Customer"),
            TextEntry::new(Order::status)
                .badge()
                .labels(OrderStatus::options())
                .colors(OrderStatus::colors()),
            TextEntry::new(Order::total).money("USD"),
            TextEntry::new(Order::placed_at).label("Placed").date_time(),
            TextEntry::new(Order::shipping_country).label("Ships to"),
            TextEntry::new(Order::shipped_at)
                .date_time()
                .placeholder("Not shipped yet"),
            RepeatableEntry::relationship(Order::items)
                .label("Items")
                .grid(2)
                .schema((
                    TextEntry::new(OrderItem::quantity),
                    TextEntry::new(OrderItem::unit_price).label("Each").money("USD"),
                ))
                .column_span_full(),
            TextEntry::new(Order::notes)
                .placeholder("No notes")
                .column_span_full(),
        ))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

The page receives the attributes its entries require. Entry visibility checks withhold both the entry and its value from excluded users or records. Layout components arrange entries into cards and columns.

## Open the View page

A resource's View URL is `/admin/orders/10263`. Its heading includes the record title and its breadcrumbs lead to the list.

Without an infolist, the page displays form values under their labels. Choices use option labels, colors use swatches, and empty values use a dash. Markdown and rich content render as content. Hints, placeholders and editing toolbars are omitted.

Uploads, repeaters, builders, sliders, JSON rich editors and fields with affix actions retain read-only controls. The form keeps its width and card layout. A list row opens Edit for a user who can update the record, otherwise View when permitted.

## Let people view what they can't edit

Add a `view` policy method when readers and editors differ:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, order: &Order) -> bool {
        user.is_admin() || order.status.is_open()
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }
}
# fn main() {}
```

Set `view = true` to use it:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="The View page of order 10263, showing its number, with an Edit button in its header."}
# use app::*;
# use laravel::auth::policy;
# use crate::models::User;
# pub struct OrderPolicy;
# #[policy]
# impl OrderPolicy {
#     pub fn view_any(_user: &User) -> bool { true }
#     pub fn view(_user: &User, _order: &Order) -> bool { true }
#     pub fn create(_user: &User) -> bool { true }
#     pub fn update(_user: &User, _order: &Order) -> bool { true }
#     pub fn delete(_user: &User, _order: &Order) -> bool { true }
# }
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::Order;

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    view = true,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

Otherwise `update` guards View. With `view = true`, omitting the policy's `view` method fails compilation. `make:halogen-resource --view` adds it to a policy the generator creates.

In the example, staff can read shipped orders without getting an **Edit** action.

## Change the header's actions

View defaults to **Edit**, subject to authorization. Replace the header with `view_header_actions`:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="The View page of order 10263 with Packing slip and Edit buttons in its header."}
# use app::*;
use halogen::Icon;
use halogen::action::{Actions, EditAction, UrlAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_url(packing_slip()).add::<EditAction>()
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required().max_length(20),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}

/// The order's packing slip, which the store's site renders for printing.
fn packing_slip() -> UrlAction<Order> {
    UrlAction::new("Packing slip")
        .icon(Icon::Printer)
        .url_using(|order: &Order| format!("/orders/{}/packing-slip", order.number))
        .open_url_in_new_tab()
}
# fn main() {}
```

Record actions use their own authorization. The primary action appears filled at the end of the header; other actions are outlined. [Link out with an action](../actions/url-actions.md) describes URL actions, and [Place actions on pages](../actions/placing-actions.md) covers placement.

## Open a record in a modal instead

Use `ViewAction::in_modal()` to read a record without leaving the list:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, CategoryPolicy};

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required().max_length(255),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name).searchable(),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| definition.in_modal())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
}
# fn main() {}
```

The modal uses the same View authorization and infolist or read-only form.

## Show more below the record

The View page's [relation managers](relation-managers.md) are read-only, retaining row **View** actions and omitting header and toolbar actions. [Widgets](widgets.md) can appear above or below the record with `WidgetPage::View`.

Use [record pages](record-pages.md) to divide longer content into pages sharing the record's sub-navigation.

## See also

- Reference: [`TextEntry`](../infolists/text-entry.md)
- Reference: [`RepeatableEntry`](../infolists/repeatable-entry.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
