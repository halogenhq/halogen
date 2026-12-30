# Viewing Records

Show a record read-only, give readers their own permission and move through a filtered list.

## Introduction

The View page lets your team read a record without opening it for editing. By default, it shows the fields of your `form` method, read-only:

```rs title="src/admin/resources/orders.rs" preview="The View page for order 10263 with a read-only Number field and an Edit button."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::Order;

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

## Letting someone read a record they can't edit

By default, only users who may `update` a record can view it. To let others read it, add a `view` ability to the policy.

For example, everyone on the team may read a shipped order, but only an admin may change it:

```rs title="src/models/order.rs"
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
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes an order.")
        }
    }
}
```

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A form often isn't the best way to read a record. You may give View its own layout, called an [infolist](../infolists/index.md), using the `infolist` method. Here the packing team sees the customer, the dates and each item:

```rs title="src/admin/resources/orders.rs" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderItem, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.columns(2).components((
            TextEntry::relationship(Order::customer, Customer::name)
                .label("Customer"),
            TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors(),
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
                    TextEntry::new(OrderItem::unit_price)
                        .label("Each")
                        .money("USD"),
                ))
                .column_span_full(),
            TextEntry::new(Order::notes)
                .placeholder("No notes")
                .column_span_full(),
        ))
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

Create and Edit keep using the form.

View is as wide as the [form](../forms/layout.md#limiting-the-width-of-the-form), so the page doesn't move when someone opens Edit. It takes the whole page when its sections sit side by side, or when it also shows [related records](managing-relationships.md), widgets or [tabs](record-pages.md).

## Adding actions above the record

By default, the header offers **Edit**, unless the record's [tabs](record-pages.md) already lead to the Edit page. You may replace the header's actions using the `view_header_actions` method. This example adds a link to the packing slip and keeps the Edit action beside it:

```rs title="src/admin/resources/orders.rs" preview="Order 10263 with Packing slip and Edit buttons above the order number."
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
impl halogen::ResourceHooks for OrderResource {
    fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_url(packing_slip()).add::<EditAction>()
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required().max_length(20)])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}

/// The order's packing slip, which the store's site renders for printing.
pub fn packing_slip() -> UrlAction<Order> {
    UrlAction::new("Packing slip")
        .icon(Icon::Printer)
        .url_with(|order: &Order| format!("/orders/{}/packing-slip", order.number))
        .open_url_in_new_tab()
}
```

`UrlAction::new` makes a button that opens a link, and `url_with` builds its address from the record. Pass it to `add_url`. The `open_url_in_new_tab` method keeps the order open.

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs a quick look at a record, you may let them stay on the list. Add a View action to the row's menu using `record_actions`, and call its `in_modal` method:

```rs title="src/admin/resources/categories.rs" preview="The open row menu for Headphones offering View, Edit and Delete."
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
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components([TextInput::new(Category::name).required().max_length(255)])
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns([TextColumn::new(Category::name).searchable()])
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
```

The `add_with` method is what lets you customize `ViewAction`.

In a [simple resource](listing-records.md#simple-resources), Create and Edit already open in modals. View still has its own page, even when this action opens a modal.

## Moving through the list

When someone opens an order from the list, they can go to the **Next record** (`J`) or the **Previous record** (`K`) without returning to it. This works on View and Edit, and continues onto the next page of the list.

The address of the page remembers the tab, search, filters, grouping, sort and [lens](lenses.md) in its [`list` parameter](../shared/records-and-queries.md), so the user may reload the page or share the link. Without this parameter, the buttons don't appear. They also don't appear on a [record store](custom-data-sources.md).

A user only moves between records they can reach in their tenant and [scope](../users/authorization.md). View skips orders they can't view, and Edit skips orders they can't update. If about 100 records in a row are skipped, Halogen stops looking in that direction.

### Reading your position

The header shows a position such as **2 of 40**. If there are more than 10,000 records, it leaves out the total. If the record is past the first 10,000, it leaves out the position too.

You may set a lower limit using the `count_limit` method on the [table](../tables/index.md). It applies to both numbers:

```rs
table
    .columns([TextColumn::new(Customer::name)])
    .count_limit(10_000)
```

If an order leaves the **Pending** tab while it's open, it has no position, but the user can still move to the records around it. For named sorts and searches ordered by relevance, they can only move through the first 1,000 records.

### Hiding the navigation buttons

If your team handles one record at a time, you may hide both buttons using `without_record_navigation`. You can then use `J` and `K` as shortcuts for your own actions:

```rs title="src/admin/resources/customers.rs"
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    without_record_navigation,
    record_title_attribute = Customer::name
)]
```

## Available methods

These methods control how your team reads a record.

| Option | Method | Does |
|---|---|---|
| Permission | `view`, `update` | Allow reading separately or use the edit permission. |
| Default layout | `form` | Show the form read-only. |
| Summary | `infolist` | Give View its own layout. |
| Header | `view_header_actions` | Choose the buttons above the record. |
| Link | `add_url`, `UrlAction::new`, `url_with`, `open_url_in_new_tab` | Open a link built from the record. |
| Row | `record_actions`, `add_with::<ViewAction>`, `in_modal` | Open View over the list. |
| Position | `count_limit` | Limit how far the table counts. |
| Navigation | `without_record_navigation` | Remove both buttons and their shortcuts. |
