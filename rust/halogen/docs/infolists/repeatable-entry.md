# Repeatable Entry

Show each related record or stored item with entries of its own, one below another, side by side or in a table.

## Introduction

A repeatable entry shows the same entries for each item of a list. For example, a customer has several addresses, and each one has a label and a street. Pass the list to `RepeatableEntry::new` and the entries of an item to `schema`:

```rs title="src/admin/resources/customers.rs" preview="A View page with the Home address at 1480 Valencia Street, a line, and the Office address at 600 Montgomery Street."
use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Address, Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
    }

    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components([RepeatableEntry::new(Customer::addresses).schema((
            TextEntry::new(Address::label),
            TextEntry::new(Address::street),
        ))])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}
```

By default, the items stack with a line between them. In a modal or an expanded table row, each item gets a card instead. A customer without addresses shows the entry's [placeholder](entries.md#explaining-a-value).

A repeatable entry only works in an infolist. In a form, use a [repeater](../forms/repeater.md).

## Reading items from a field

The column holds the addresses as JSON, in a `Json<Vec<Address>>` that may sit in an `Option`. Derive `halogen::Input` on the item so its entries can name their fields:

```rs title="src/models/customer.rs"
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Address {
    pub label: String,
    pub street: String,
    pub city: String,
    #[serde(default)]
    pub postal_code: Option<String>,
    pub country: String,
    #[serde(default)]
    pub primary: bool,
}
```

The compiler rejects a column that holds no list, such as an order's notes:

```rust,compile_fail title="src/admin/resources/orders.rs"
use halogen::entries::{Infolist, RepeatableEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([RepeatableEntry::new(Order::notes)])
}
```

The compiler reports:

```text
error[E0277]: a repeatable entry can't repeat a column of type `Option<String>`
```

## Showing related records

You may show the records of a relationship using `RepeatableEntry::relationship`. It works with any relationship to many records. Here, the customer's orders appear in a [table](#showing-the-items-in-a-table):

```rs title="src/admin/resources/customers.rs" preview="A table of three orders with their number, status badge, total and date."
fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([RepeatableEntry::relationship(Customer::orders)
        .label("Orders")
        .schema((
            TextEntry::new(Order::number).prefix("#"),
            TextEntry::new(Order::status)
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::new(Order::total).money("USD"),
            TextEntry::new(Order::placed_at).date(),
        ))
        .table([
            TableColumn::new("Order"),
            TableColumn::new("Status"),
            TableColumn::new("Total")
                .alignment(Alignment::End)
                .width("8rem"),
            TableColumn::new("Placed"),
        ])])
}
```

If the panel has a resource for the related records, Halogen only loads those the user may list. A record that its policy doesn't let the user view shows without its private files.

The entries inside read the item itself. They can't show another relationship or sit in a section that loads later.

## Arranging the items

By default, the items stack and their entries share one column. You may put the items side by side using `grid` and arrange the entries inside each item using `columns`:

```rs title="src/admin/resources/customers.rs" preview="A View page with Home and Office side by side, each with a check or a cross, a street, a city and a country."
use halogen::entries::{IconEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::table::FontWeight;

use crate::models::{Address, Customer};

pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([RepeatableEntry::new(Customer::addresses)
        .label("Addresses")
        .grid(2)
        .columns(2)
        .schema((
            TextEntry::new(Address::label)
                .hidden_label()
                .weight(FontWeight::Medium),
            IconEntry::new(Address::primary)
                .boolean()
                .labels([(true, "Primary"), (false, "Other")])
                .icon_only(),
            TextEntry::new(Address::street).column_span_full(),
            TextEntry::new(Address::city),
            TextEntry::new(Address::country),
        ))])
}
```

When there's less room, fewer items share a row.

If the items are short, you may leave out the lines and the cards using `without_container`:

```rs title="src/admin/resources/customers.rs" preview="A View page with the Home and Office addresses below each other without a line between them."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([RepeatableEntry::new(Customer::addresses)
        .label("Addresses")
        .schema((
            TextEntry::new(Address::label),
            TextEntry::new(Address::street),
        ))
        .without_container()])
}
```

## Showing the items in a table

If your team compares the items, a table is easier to read. Pass a heading for each entry to `table`, as the orders above do. Use `TableColumn::new` to create one.

The first heading belongs to the first entry in `schema`, the second to the second, and so on. If the numbers differ, the panel fails to start. If a user may not see an entry, its heading disappears too.

If you put several entries in a [group](../forms/layout.md), they share one cell and need one heading. If you call `schema` again, its entries come after the ones you already added.

You may align a column using `alignment` and give it a fixed CSS width using `width`. The orders use both for their totals.

### Changing the headings

A narrow column may not need a visible heading. Use `hidden_header_label` to keep it for screen readers alone. To let a long heading take several lines, use `wrap_header`:

```rs title="src/admin/resources/customers.rs" preview="A table of addresses with a check or a cross under an empty heading and a heading on two lines."
pub fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components([RepeatableEntry::new(Customer::addresses)
        .schema((
            IconEntry::new(Address::primary).boolean().icon_only(),
            TextEntry::new(Address::label),
            TextEntry::new(Address::street),
        ))
        .table([
            TableColumn::new("Primary")
                .hidden_header_label()
                .width("3rem"),
            TableColumn::new("What the customer calls it")
                .wrap_header()
                .width("8rem"),
            TableColumn::new("Street"),
        ])])
}
```

## Limiting the number of items

By default, a repeatable entry shows up to 1,000 items. You may set another limit using `max_items_for_processing`:

```rs title="src/admin/resources/orders.rs"
RepeatableEntry::relationship(Order::items)
    .schema((
        TextEntry::new(OrderItem::quantity),
        TextEntry::new(OrderItem::unit_price).money("USD"),
    ))
    .max_items_for_processing(100),
```

If a record has more items than that, the View page fails with a 413 error. This way, your team never reads part of a list as if it were all of it.

If the list can keep growing, show the records in a [table below the page](../resources/managing-relationships.md) instead, which loads them a page at a time.

## Available methods

A repeatable entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Stored items | `RepeatableEntry::new` | Read a list from one field. |
| Related records | `RepeatableEntry::relationship` | Read a relationship to many records. |
| Contents | `schema` | Set the entries that each item shows. |
| Arrangement | `grid`, `columns` | Set the items in a row and the columns inside each. |
| Plain list | `without_container` | Leave out the lines or cards between the items. |
| Table | `table`, `TableColumn::new` | Show the items as rows under headings. |
| Heading | `hidden_header_label`, `wrap_header` | Hide a heading from view or let it wrap. |
| Column | `alignment`, `width` | Align a column or fix its width. |
| Limit | `max_items_for_processing` | Change the limit on items. |
