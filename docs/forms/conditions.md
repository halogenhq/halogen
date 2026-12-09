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

Show a field only when it applies, from the values the user has already entered, with no request to the server.

Before you start: conditions sit on fields and layouts, which [Field basics](field-basics.md) and [Lay out a form](layout.md) introduce.

## Show a field while another holds a value

`visible_when` takes a condition over the form's values. An order's ship date shows once the order has shipped, and is required while it's shipped:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

The browser evaluates the condition as the user clicks **Shipped**, with no request and none of your code, so the date appears at once. The server evaluates it again when the form saves: a field the condition hides submits nothing, so it's neither validated nor written, whatever a request sends for it.

`hidden_when` is the opposite: it hides the field while the condition holds.

## Write a condition

A condition starts from `halogen::form::field` and a typed column. What it may ask depends on the column's type, and asking something the type doesn't support fails to compile:

| Condition | On columns of | Holds when the field's value |
|---|---|---|
| `field(Order::status).eq("shipped")` | Every type | Equals the value |
| `field(Order::status).is_in(["pending", "processing"])` | Every type | Equals one of the values. A list matches when any of its items does. |
| `field(Order::notes).filled()`, `.blank()` | Every type | Has content, or has none. `null`, blank text, an empty list and an empty object are blank; `false` and `0` are filled. |
| `field(Product::featured).is_true()` | `bool` | Is `true` |
| `field(Product::stock).lt(10)`, `.gt`, `.gte`, `.lte` | Numbers, `Decimal`, `Timestamp`, `civil::Date`, `civil::DateTime`, and their `Option`s | Is below, above, at least or at most a value, or another field's value |
| `field(Customer::email).contains("@example.com")`, `.starts_with("+1")` | `String`, `Option<String>` | Contains the text, or starts with it, case-sensitively |
| `field(Product::images).count_gt(1)` | Lists | Holds more items than the count |

An enum's field compares as the text it submits, its serde name, so `eq("shipped")` matches `OrderStatus::Shipped`. A select of numbers compares as numbers.

A comparison takes a value or another field of a type it can compare with: a number with any number, a date with a date of its own kind, as in `field(Order::shipped_at).gte(field(Order::placed_at))`. Comparing a number with a date, or an instant with a calendar date, fails to compile. A field without a value compares with nothing: every comparison fails for it, and the comparison's `not` holds.

## Combine conditions

`and`, `or` and `not` combine conditions, and `!condition` is `condition.not()`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Toggle, field};
use crate::models::Product;
# fn main() { let _ =
Toggle::new(Product::featured)
    .visible_when(field(Product::status).eq("active").and(field(Product::stock).gt(0)))
# ; }
```

A sold-out product can't be featured on the store's home page, so the switch only shows for an active product in stock.

## Require a field under a condition

`required_when` requires the field while the condition holds, both in the browser, where the field's required mark follows the condition, and on the server:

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

`required_if(Order::status, OrderStatus::Cancelled)` is a shorthand for `required_when(field(Order::status).eq(..))` with the value typed by the column, and `required_with`, `required_without` and `required_if_accepted` are its kin (see [Require a value](validation.md#require-a-value)). Every call adds to the others: any of them requires the field.

## Disable a field under a condition

`disabled_when` shows the field disabled while the condition holds. Like a hidden field, a disabled field submits nothing, so an edit keeps the record's value:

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

Once the parcel has left, its destination stays as it was.

## Show or hide a group of fields

A layout takes `visible_when` and `hidden_when` too, and hides every component inside it. A `Callout` with a condition shows its notice only while the condition holds:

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

`Section`, `Grid`, `Flex`, `Group`, `Fieldset`, `FusedGroup`, `Tabs`, each `Tab` and each wizard `Step` take conditions. A layout whose components are all hidden doesn't show either, so no empty section or tab stays on the page, and a [wizard](wizard.md) skips a step its conditions hide.

## Keep a hidden field's value

A field that a condition hides submits nothing, and other conditions read it as `null`. `dehydrated_when_hidden()` keeps its value instead: the form submits it, the server validates and writes it as a visible field's, and other conditions read it.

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

An archived product keeps its place on the home page for when it's active again, even though the switch is out of sight meanwhile. The option concerns conditions only: a field that its page hides, or that is disabled or read-only, still submits nothing.

## Show a field on some pages only

The create, edit and View pages share one form. `hidden_on`, `visible_on` and `disabled_on` take an `Operation` and decide per page, without a condition:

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

An order's number and customer are set when the team takes the order, and a fresh order hasn't shipped. [Field basics](field-basics.md#hide-and-disable) lists these options.

## Disable the whole form

`Form::disabled_when` takes a condition over the stored record that the edit page opens. While it holds, the edit page shows every field read-only, and an update writes none of them:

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

The form's schema says it's locked, so the page drops its Save button, its `Cmd+S` / `Ctrl+S` shortcut and its autosave, and never offers a save the server would refuse. The create page has no record to read, so it never disables the form. A lock that should tell the user why, or that depends on who they are, is the resource's `form_locked` (see [Lock a form](field-authorization.md#lock-a-form)).

## How conditions run

Each condition runs twice: in the browser while the user edits, from the schema, and on the server while it validates, over the values the save sends with the create page's defaults applied first. Both evaluators share one set of test cases, so they agree.

- A field that a condition hides or disables is neither validated nor written, and other conditions read it as `null`.
- In a repeater's or a builder's items, a condition reads the values of its own item.
- When conditions read one another in a cycle, even through a field a comparison reads, the panel fails to boot.

A condition decides from the form's values alone. When the decision needs the database, such as hiding a field once the chosen customer has an open order, use a [live field](live-fields.md), whose server hook can hide, require or disable a field.

## Troubleshooting

### A field shows in the browser but its value isn't saved

Another condition hides or disables it on the server's evaluation, or its page hides it. Check the values the save sends: an enum compares by its serde name, as `"shipped"`, not by its label **Shipped**.

### The panel doesn't boot after adding a condition

Two fields' conditions read each other, directly or through other fields. Break the cycle: one of them should depend on a value the other doesn't read.

## See also

- Reference: [Field basics](field-basics.md#hide-and-disable)
- How-to: [Control who sees and changes a field](field-authorization.md)
- How-to: [React to input on the server](live-fields.md)
- How-to: [Validate input](validation.md)
- Testing: [Test forms](../testing/forms.md)
