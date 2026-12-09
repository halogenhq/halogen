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

Show, hide or disable fields as users enter values, using conditions evaluated in the browser and enforced on save.

Before you start: [Field basics](field-basics.md) introduces fields, and [Lay out a form](layout.md) introduces layouts.

## Show a field while another holds a value

An order's ship date can appear and become required when its status is shipped:

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order form with #10263, Shipped chosen among the colored status buttons and a required Shipped at picker holding its November 15 ship date."}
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

Start with `halogen::form::field` and a typed column. The column's type determines the available predicates:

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

Use `and`, `or` and `not`, or `!condition` for negation:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Toggle, field};
use crate::models::Product;
# fn main() { let _ =
Toggle::new(Product::featured)
    .visible_when(field(Product::status).eq("active").and(field(Product::stock).gt(0)))
# ; }
```

This switch appears only for active products with stock available.

## Require a field under a condition

`required_when` controls both the browser's required mark and the server rule:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Textarea, field};
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes)
    .rows(3)
    .required_when(field(Order::status).eq("cancelled"))
    .helper_text("Why the order was cancelled.")
# ; }
```

`required_if(Order::status, OrderStatus::Cancelled)` expresses an equality test with a typed value. [Require a value](validation.md#require-a-value) covers the other shorthands. Requirements accumulate: any matching requirement makes the field required.

## Disable a field under a condition

`disabled_when` keeps a control visible but excludes its value from submission, validation and writes:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{TextInput, field};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::shipping_country)
    .required()
    .disabled_when(field(Order::status).is_in(["shipped", "delivered"]))
# ; }
```

Editing a shipped order therefore preserves its shipping country.

## Show or hide a group of fields

Put conditions on a layout to control its children together. Content components can also react to form state:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Status;
use halogen::form::{Callout, Form, Group, TextInput, Toggle, field};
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

`Section`, `Grid`, `Flex`, `Group`, `Fieldset`, `FusedGroup`, `Tabs`, individual tabs and wizard steps support conditions. Layouts disappear when all their children are hidden. A [wizard](wizard.md) skips hidden steps.

## Keep a hidden field's value

`dehydrated_when_hidden()` retains a condition-hidden value for other conditions and includes it in validation and writes:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Toggle, field};
use crate::models::Product;
# fn main() { let _ =
Toggle::new(Product::featured)
    .visible_when(field(Product::status).eq("active"))
    .dehydrated_when_hidden()
# ; }
```

The featured choice survives while its switch is hidden for an archived product. Without this method, a condition-hidden field submits nothing and other conditions read it as `null`. Page-hidden, disabled and read-only fields remain excluded regardless of this option.

## Show a field on some pages only

Use `hidden_on`, `visible_on` or `disabled_on` with an `Operation` for page-specific behavior:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Operation, Select, TextInput};
use crate::models::{Customer, Order};
# fn main() { let _ = (
TextInput::new(Order::number).required().disabled_on(Operation::Edit),
Select::relationship(Order::customer_id, Customer::name).disabled_on(Operation::Edit),
DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create),
# ); }
```

The order number and customer are chosen on create, while a ship date belongs to later operations. [Field basics](field-basics.md#hide-and-disable) lists the operation options.

## Disable the whole form

`Form::disabled_when` evaluates the stored record to decide whether an edit form is read-only:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput, field};
use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> {
form.disabled_when(field(Order::status).is_in(["delivered", "cancelled"]))
    .components((TextInput::new(Order::number).required(),))
# }
# fn main() {}
```

A matching edit form omits its Save button, save shortcut and autosave; the server writes none of its fields. Create remains enabled because it has no stored record. To give a lock reason or consult the user, use the resource's [`form_locked`](field-authorization.md#lock-a-form).

## How conditions run

The browser evaluates the schema while users edit. The server evaluates submitted values after applying create defaults. A shared test corpus checks both evaluators.

Hidden and disabled values read as `null`, except condition-hidden values retained with `dehydrated_when_hidden`. Conditions inside repeater items or builder blocks read that item's values. Cycles among visibility or disabling dependencies stop boot, including dependencies introduced through field comparisons.

Use a [live field](live-fields.md) when a decision needs database access. A hook can load values that a condition then evaluates.

## Troubleshooting

### A field shows in the browser but its value isn't saved

Check page restrictions and the submitted values used by server conditions. Enum conditions must use serde values such as `"shipped"`, rather than display labels.

### The panel doesn't boot after adding a condition

A dependency cycle prevents the fields' states from settling. Remove a dependency so the fields do not read one another in a loop.

## See also

- Reference: [Field basics](field-basics.md#hide-and-disable)
- How-to: [Control who sees and changes a field](field-authorization.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
