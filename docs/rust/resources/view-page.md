---
title: Add a View page
description: Display a record with an infolist or read-only form, separate view authorization, header actions and related records.
type: how-to
related:
  - infolists
  - resources/record-pages
  - resources/authorization
  - testing/resources
prerequisites:
  - resources
filament: ViewRecord
---

Give readers a record page with an infolist or a read-only rendering of the resource form.

Start with a [registered resource](create-a-resource.md). [Authorization](../concepts/authorization.md) explains the distinction between seeing a record and changing it.

## Build a read-only summary

Declare an infolist when the read page needs a different structure from Edit:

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

Only attributes needed by the entries reach the page. Visibility checks withhold both inaccessible entries and their values. Layout components arrange the summary into sections and columns.

The View route is `/admin/orders/10263`. Without an infolist, the form displays values under labels: choices use labels, empty values use a dash and rich content renders as content. Hints, placeholders and editing toolbars are omitted. Complex fields can retain read-only controls.

## Separate reading from editing

Provide a policy view ability:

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

Then opt into it on the resource:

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

Without `view = true`, View follows `update`. With it, a missing policy method fails compilation. The generator's `--view` flag adds the method when generating a policy. A list row opens Edit when permitted, otherwise View when permitted.

## Place record operations in the header

View defaults to **Edit**, subject to authorization. A custom header replaces that default:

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
        .url_with(|order: &Order| format!("/orders/{}/packing-slip", order.number))
        .open_url_in_new_tab()
}
# fn main() {}
```

Each action checks its own authorization. Navigation actions can link elsewhere; server actions perform their normal record checks. The [action placement guide](../actions/placing-actions.md) covers header presentation.

## Read without leaving the list

Configure `ViewAction::in_modal()`:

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

The modal retains the same policy and infolist or read-only form. It changes presentation rather than access.

## Add related information

View relation managers are read-only, keeping row **View** actions and omitting write-oriented headers and toolbars. Add widgets with `WidgetPage::View` for summaries. Use [record pages](record-pages.md) for substantial related tasks sharing sub-navigation.

Test a reader who can't update the record as well as an editor. Assert that hidden entry values don't appear in page props.


## See also

- Reference: [TextEntry](../infolists/text-entry.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
