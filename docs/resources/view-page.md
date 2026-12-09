---
title: Add a View page
description: Show a record read-only, from its form or from an infolist of entries, with its own header actions and its own policy method.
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

Give the team a page that shows a record and changes nothing, such as an order with its customer, status, total and lines, for whoever packs it or answers the customer's email.

Before you start: the resource exists ([Create a resource](create-a-resource.md)).

## Open the View page

Every resource has a View page, at `/admin/orders/10263`. Its heading is "View" and the record's title, and its breadcrumbs lead back through the record to the list. A resource without an `infolist` shows its form there, read-only, with each field as its value under its label:

- text as text, a choice as its option's label, a color as its swatch;
- Markdown and rich content rendered;
- a dash for a field without a value, and no hint, placeholder or toolbar.

Some fields keep a read-only control, because a bare value would lose what they show: an upload, a repeater, a builder, a slider, a rich editor that stores JSON, and a field with prefix or suffix actions. The page keeps the form's width and its cards: each section is a card, and the fields between sections share one.

The row of the list opens the edit page for a user who may update the record, and the View page for one who may only view it.

## Lay the page out with an infolist

An `infolist` lays the page out with [entries](../infolists/index.md) instead of the form, and the page then receives only the values those entries show. An order reads better as a summary than as its form:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The infolist spans the page's content width in two columns, in cards as the form's fields are. An entry's `visible_to` and `visible` keep it, and its value, off the page for the users or records they exclude. [Infolists](../infolists/index.md) covers the entries and the layouts that arrange them.

## Let people view what they can't edit

The policy's `update` authorizes the View page, unless the resource sets `view = true`. Then the policy's own `view(user, record)` decides. Shop's staff read every order, and change only the orders that haven't shipped, so `OrderPolicy` gains a `view` and a narrower `update`:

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

The resource hands the View page to that method:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

A member of the staff who opens a shipped order from its row lands on its View page, with no **Edit**. With `view = true`, a policy that lacks `view` fails to compile, naming the method. `make:halogen-resource --view` writes the method into a policy it creates.

## Change the header's actions

The View page's header holds **Edit** alone, as its primary action, unless `view_header_actions` lists others. The team prints a packing slip from the order they're reading, through a URL action, and edits it from there:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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
        .url(|order: &Order| format!("/orders/{}/packing-slip", order.number))
        .open_url_in_new_tab()
}
# fn main() {}
```

A record action shows here as the record's row shows it, under its own `authorize`. The primary action, **Edit** here, comes last and is filled, and the others are outlined before it. [Link out with an action](../actions/url-actions.md) covers URL actions, and [Place actions on pages](../actions/placing-actions.md) every page's places.

## Open a record in a modal instead

A record that holds little reads well in a modal over the list. `ViewAction` with `in_modal()` opens the View page's content there, as the row's action:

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

The modal is authorized as the page is, and shows the same entries or read-only fields.

## Show more below the record

The View page shows the resource's [relation managers](relation-managers.md) under the record, read-only: each row keeps its **View** alone, and the headers and toolbars are empty. [Widgets](widgets.md) placed with `WidgetPage::View` show above or below it. A record whose View page grows long splits into [pages under the record](record-pages.md), where the View page is one item of the record's sub-navigation.

## See also

- Reference: [`TextEntry`](../infolists/text-entry.md)
- Reference: [`RepeatableEntry`](../infolists/repeatable-entry.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
