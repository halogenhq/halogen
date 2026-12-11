---
title: Show, hide and disable fields
description: Show, hide, require or disable fields from other values with expressions, and choose which operations display them.
type: how-to
related:
  - forms/field-basics
  - forms/field-authorization
  - forms/live-fields
  - forms/validation
  - layouts/compose
prerequisites:
  - forms
filament: Conditional fields
---

Show, hide, require and disable fields with expressions over the values in the same form. The browser evaluates an expression as users type, and the server evaluates it again on save.

Before you start: read [Field basics](field-basics.md) and [Lay out a form](../layouts/compose.md) for fields and the layouts that hold them.

## Show a field while another holds a value

Declare both the status and the ship-date fields. Choosing a shipped status reveals the date and requires it:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order form with #10263, Shipped chosen among the status buttons and a required Shipped at picker holding its November 15 ship date."}
# use app::*;
use halogen::form::{DateTimePicker, Form, TextInput, ToggleButtons, field};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Order, OrderPolicy, OrderStatus};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .colors(OrderStatus::colors())
                .icons(OrderStatus::icons())
                .default(OrderStatus::Pending),
            DateTimePicker::new(Order::shipped_at)
                .visible_when(field(Order::status).is_in(["shipped", "delivered"]))
                .required_when(field(Order::status).eq("shipped")),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

`visible_when` evaluates in the browser as the status changes. On save, the server evaluates it again and leaves a hidden field out of validation and writes, even when the request supplies a value for it. `hidden_when` takes the same expression and hides the field while it holds.

Every setter that ends in `_when` takes an expression, which runs in both places. A setter that ends in `_with` takes a closure that the server alone runs, and one that ends in `_on` takes an [operation](#show-a-field-on-some-pages-only).

## Write an expression

Build an expression with `halogen::form::field` and a typed column. The column's type decides which comparisons compile:

| Expression | On columns of | Holds when the field's value |
|---|---|---|
| `field(Order::status).eq("shipped")` | Every type | Equals the value |
| `field(Order::status).is_in(["pending", "processing"])` | Every type | Equals one of the values. A list matches when any of its items does. |
| `field(Order::notes).filled()`, `.blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank; `false` and `0` are filled. |
| `field(Product::featured).is_true()` | `bool` | Is `true` |
| `field(Product::stock).lt(10)`, `.gt`, `.gte`, `.lte` | Numbers, `Decimal`, `Timestamp`, `civil::Date`, `civil::DateTime`, and their `Option`s | Is below, above, at least or at most a value, or another field's value |
| `field(Customer::email).contains("@example.com")`, `.starts_with("+1")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively |
| `field(Product::images).count_gt(1)` | Lists | Holds more items than the count |

Each of them returns an `Expression<M>` over the form's model. Enums compare by their serde text, so `eq("shipped")` matches `OrderStatus::Shipped`, and numeric selects compare numbers.

Ordered comparisons take a literal or another field: `field(Order::shipped_at).gte(field(Order::placed_at))`. Numbers compare across numeric types, while dates must be of the same kind, and a comparison of incompatible types fails to compile. A missing value fails every ordered comparison, so the comparison's `not` holds for it.

## Combine expressions

Combine expressions with `and`, `or` and `not`, or negate one with `!`. This form shows the featured switch for an active product with stock left:

```rust,standalone_crate {preview="An Active status select and Stock input holding 25 above the Featured switch, which is on."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        TextInput::new(Product::stock),
        Toggle::new(Product::featured).visible_when(
            field(Product::status)
                .eq("active")
                .and(field(Product::stock).gt(0)),
        ),
    ))
}
# fn main() {}
```

## Require a field while an expression holds

`required_when` adds a required mark in the browser and a requirement on the server while its expression holds. Include the status field, so that users can change what the expression reads:

```rust,standalone_crate {preview="A Shipped status select and a Notes textarea without a required mark."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        Textarea::new(Order::notes)
            .rows(3)
            .required_when(field(Order::status).eq("cancelled"))
            .helper_text("Why the order was cancelled."),
    ))
}
# fn main() {}
```

`required_if(Order::status, OrderStatus::Cancelled)` is Laravel's rule for the same typed equality. [Require a value](validation.md#require-a-value) covers its siblings. Requirements add up: any one that holds requires a value.

## Disable a field while an expression holds

`disabled_when` keeps a control on the page while leaving its value out of the submission, validation and writes. A shipped order keeps its stored shipping country:

```rust,standalone_crate {preview="A Shipped status select above a disabled Shipping country input holding United States."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        TextInput::new(Order::shipping_country)
            .required()
            .disabled_when(field(Order::status).is_in(["shipped", "delivered"])),
    ))
}
# fn main() {}
```

## Show or hide a group of fields

A layout's expression governs every component inside it. Declare the fields it reads beside it; here the stock field also decides the form's warning:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Aria Wireless Headphones with Active status, Stock 25 units and the Featured switch on, with no Running low warning."}
# use app::*;
use halogen::Status;
use halogen::form::{Callout, Form, Group, Select, TextInput, Toggle, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Select::new(Product::status).enum_options(),
            TextInput::new(Product::stock).min_value(0).default(0).suffix("units"),
            Callout::new("Running low")
                .description("Fewer than 10 units are left. Reorder before they run out.")
                .status(Status::Warning)
                .visible_when(field(Product::stock).lt(10)),
            Group::new()
                .visible_when(field(Product::status).eq("active"))
                .schema((Toggle::new(Product::featured),)),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

`Section`, `Grid`, `Flex`, `Group`, `Fieldset`, `FusedGroup`, `Tabs`, a tab and a wizard step all take `visible_when` and `hidden_when`. A layout whose components are all hidden hides itself, and a [wizard](../layouts/wizard.md) skips a hidden step.

## Keep a hidden field's value

`dehydrated_when_hidden()` keeps the value of a field that an expression hides: other expressions still read it, and it is validated and written:

```rust,standalone_crate
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        Toggle::new(Product::featured)
            .visible_when(field(Product::status).eq("active"))
            .dehydrated_when_hidden(),
    ))
}
# fn main() {}
```

The featured choice survives when a user picks Archived. Without it, a field that an expression hides submits nothing, and other expressions read it as `null`. A field hidden on its page, disabled or read-only stays out either way.

## Show a field on some pages only

Restrict a field by page with an `Operation`. This form keeps the status field that the ship date's expression reads:

```rust,standalone_crate {preview="An order’s Edit form with Number 10263 and Customer id Ethan Carter disabled, Shipped status and a Shipped at date of November 15, 2026."}
# use app::*;
use crate::models::Customer;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::number)
            .required()
            .disabled_on(Operation::Edit),
        Select::relationship(Order::customer_id, Customer::name)
            .disabled_on(Operation::Edit),
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .hidden_on(Operation::Create)
            .visible_when(field(Order::status).eq("shipped")),
    ))
}
# fn main() {}
```

`hidden_on` leaves out the named operation, and `visible_on` keeps a field to the operations that its repeated calls name:

```rust,standalone_crate {preview="A Shipped status select and Shipped at picker on the order’s Edit form."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        DateTimePicker::new(Order::shipped_at)
            .visible_on(Operation::Edit)
            .visible_on(Operation::View)
            .visible_when(field(Order::status).eq("shipped")),
    ))
}
# fn main() {}
```

[Field basics](field-basics.md#hide-and-disable) describes the operations' restrictions and what they do to writes.

## Disable the whole form

`Form::disabled_when` evaluates its expression over the stored record to lock an Edit form. Include the status in the form, so that its reason shows:

```rust,standalone_crate
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.disabled_when(field(Order::status).is_in(["delivered", "cancelled"]))
        .components((
            Select::new(Order::status).enum_options(),
            TextInput::new(Order::number).required(),
        ))
}
# fn main() {}
```

A form whose expression holds offers no Save button, save shortcut or autosave, and the server writes none of its fields. Create stays enabled, since it has no stored record. The resource's [`form_locked`](field-authorization.md#lock-a-form) can ask about the user and give a reason.

## How expressions run

The browser evaluates expressions while users edit, and the server evaluates the submitted values after a create's defaults apply. Both evaluators pass one shared set of test cases, so they agree.

Hidden and disabled fields read as `null`, except a hidden field kept with `dehydrated_when_hidden`. An expression inside a repeater's item or a builder's block reads that item's values. A cycle among the fields that hide or disable one another, comparisons between fields included, stops the boot.

Use a [live field](live-fields.md) when a decision needs the database: its hook can load values that an expression then reads.

## Troubleshooting

### A field shows in the browser but its value isn't saved

Check the field's page restrictions and the submitted values that the server's evaluation reads. Compare enum serde values, such as `"shipped"`, rather than their labels.

### The panel doesn't boot after adding an expression

A cycle keeps the fields' states from settling. Remove one dependency, so that no fields read one another in a loop.

## See also

- Reference: [Field basics](field-basics.md#hide-and-disable)
- How-to: [Control who sees and changes a field](field-authorization.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
