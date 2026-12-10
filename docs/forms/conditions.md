---
title: Show, hide and disable fields
description: Show, hide, require or disable fields from other values, and choose which operations display them.
type: how-to
related:
  - forms/field-basics
  - forms/field-authorization
  - forms/live-fields
  - forms/validation
  - forms/layout
prerequisites:
  - forms
filament: Conditional fields
---

Control field visibility, requirements and editing with conditions over the values in the same form. The browser evaluates them as users type; the server enforces them on save.

Before you start: read [Field basics](field-basics.md) and [Lay out a form](layout.md) for fields and their containers.

## Show a field while another holds a value

Declare both the status and ship-date fields. Selecting a shipped status can reveal the date and require it:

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

`visible_when` evaluates locally as the status changes. On save, the server evaluates it again and excludes a hidden field from validation and writes, even if the request supplies a value. `hidden_when` reverses the visibility test.

## Write a condition

Build a condition with `halogen::form::field` and a typed column. Its column type controls which predicates compile:

| Condition | On columns of | Holds when the field's value |
|---|---|---|
| `field(Order::status).eq("shipped")` | Every type | Equals the value |
| `field(Order::status).is_in(["pending", "processing"])` | Every type | Equals one of the values. A list matches when any of its items does. |
| `field(Order::notes).filled()`, `.blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank; `false` and `0` are filled. |
| `field(Product::featured).is_true()` | `bool` | Is `true` |
| `field(Product::stock).lt(10)`, `.gt`, `.gte`, `.lte` | Numbers, `Decimal`, `Timestamp`, `civil::Date`, `civil::DateTime`, and their `Option`s | Is below, above, at least or at most a value, or another field's value |
| `field(Customer::email).contains("@example.com")`, `.starts_with("+1")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively |
| `field(Product::images).count_gt(1)` | Lists | Holds more items than the count |

Enums compare by their serde text, so `eq("shipped")` matches `OrderStatus::Shipped`. Numeric selects compare numbers.

Ordered comparisons accept a literal or another field: `field(Order::shipped_at).gte(field(Order::placed_at))`. Numbers can compare across numeric types; dates must have the same date kind. Incompatible comparisons fail compilation. A missing value fails every ordered comparison, so negating that comparison succeeds.

## Combine conditions

Combine predicates with `and`, `or` and `not`, or negate one with `!`. This form displays the featured switch for an active product with stock available:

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

## Require a field under a condition

`required_when` adds a required mark and a server requirement while the condition holds. Include the status field so that users can change the condition:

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

`required_if(Order::status, OrderStatus::Cancelled)` is the typed equality shorthand. [Require a value](validation.md#require-a-value) covers the other shorthands. Requirements accumulate: any matching requirement requires a value.

## Disable a field under a condition

`disabled_when` leaves a control visible while excluding its value from submission, validation and writes. A shipped order keeps its stored shipping country:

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

A layout’s condition governs all its children. Declare the controlling fields alongside it; the stock field also controls this form’s warning:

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

Conditions work on `Section`, `Grid`, `Flex`, `Group`, `Fieldset`, `FusedGroup`, `Tabs`, tabs and wizard steps. A layout with no visible children disappears, and a [wizard](wizard.md) skips hidden steps.

## Keep a hidden field's value

`dehydrated_when_hidden()` keeps a condition-hidden field available to other conditions and includes it in validation and writes:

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

The featured choice survives when a user selects Archived. Without this option, a condition-hidden field submits nothing and other conditions read it as `null`. Page-hidden, disabled and read-only fields stay excluded.

## Show a field on some pages only

Use `Operation` to restrict a field by page. The form keeps a status field available to its ship-date condition:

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

`hidden_on` excludes the named operation. `visible_on` limits a field to the operations named by repeated calls:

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

[Field basics](field-basics.md#hide-and-disable) describes the operation restrictions and their write behavior.

## Disable the whole form

`Form::disabled_when` reads the stored record to lock an Edit form. Include the status in the form so its reason is visible:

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

A matching form offers no Save button, save shortcut or autosave, and the server writes none of its fields. Create stays enabled because there is no stored record. The resource’s [`form_locked`](field-authorization.md#lock-a-form) can consult the user and supply a reason.

## How conditions run

The browser evaluates conditions while users edit. The server evaluates submitted values after create defaults are applied. Both evaluators share a test corpus.

Hidden and disabled values read as `null`, except condition-hidden values retained with `dehydrated_when_hidden`. Conditions inside repeater items or builder blocks read that item's values. Cycles among visibility or disabling dependencies stop boot, including dependencies introduced through field comparisons.

Use a [live field](live-fields.md) when a decision needs database access. A hook can load values that a condition then evaluates.

## Troubleshooting



### A field shows in the browser but its value isn't saved

Check the field’s page restrictions and the submitted values its server condition reads. Compare enum serde values, such as `"shipped"`, rather than display labels.

### The panel doesn't boot after adding a condition

A cycle prevents dependent states from settling. Remove a dependency so fields do not read one another in a loop.

## See also

- Reference: [Field basics](field-basics.md#hide-and-disable)
- How-to: [Control who sees and changes a field](field-authorization.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
