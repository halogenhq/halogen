---
title: Show, hide and disable fields
description: Show, hide, require or disable controls with expressions evaluated over the same form values in the browser and on the server.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Conditional fields
---

Show, hide, require or disable controls with expressions evaluated over the same form values in the browser and on the server.

Before you start, declare the referenced fields in the form and read [field access](field-authorization.md) for user-dependent decisions.

## Show a field while another holds a value

Use `visible_when` with `field(column)` to reveal a field when another value matches. Here Shipped reveals and requires the shipment date. The save reevaluates the expression and excludes a hidden field from rules and writes even if a direct request supplies it. `hidden_when` reverses which result hides the field. Setters ending in `_when` take expressions; `_with` takes a server closure and `_on` takes an operation.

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

## Write an expression

`field(column)` supplies an `Expression<M>` through methods permitted by the column type. Compare enums with serde values such as `"shipped"`. Blank values include `null`, blank text, empty lists and empty objects; `false` and `0` are filled. Ordered comparisons accept literals or compatible typed fields. Numeric kinds can compare across types, while date kinds must match; a missing value fails an ordered comparison.

| Expression | Applicable value | Meaning |
|---|---|---|
| `eq(value)`, `is_in(values)` | Any | Equality or membership; lists match any item |
| `filled()`, `blank()` | Any | Presence or absence of content |
| `is_true()` | `bool` | Boolean true |
| `gt`, `gte`, `lt`, `lte` | Numbers and dates | Ordered comparison |
| `contains(text)`, `starts_with(text)` | Text | Case-sensitive text match |
| `count_gt(n)` | Lists | More than the supplied item count |

## Combine expressions

Compose predicates with `and`, `or` and `not`; `!` also negates an expression. The featured toggle below appears for active products that still have stock. All referenced fields must belong to this form’s expression context.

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

`required_when` updates the visible requirement and adds the server requirement when its expression holds. Requirements accumulate: any matching requirement makes a value required. Laravel’s `required_if` takes a typed column and value for an equality-based requirement; [Validation rules](validation-rules.md) lists its siblings.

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

## Disable a field while an expression holds

`disabled_when` leaves the control visible but excludes its value from submission, validation and writes. The stored value survives Edit. Disabling is distinct from requiring a value; a requirement does not authorize writing an excluded field.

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

Apply visibility to a Section, Grid, Flex, Group, Fieldset, FusedGroup, Tabs, tab or wizard step to govern its children together. An empty hidden layout removes its space, and a wizard skips hidden steps. Declare the fields that control the layout outside it so they can remain available.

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

## Keep a hidden field's value

`dehydrated_when_hidden()` lets an expression-hidden field submit, validate and write its value. Other expressions can still read that value. It does not override operation hiding, policy denial, disabling or read-only access. Use it only where the value remains meaningful when its control is hidden.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

## Show a field on some pages only

`hidden_on(Operation::Create)` omits a field from that operation. `visible_on` includes only the operations named by its repeated calls. These restrictions operate independently of live-value expressions and are enforced by the write path.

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

## Disable the whole form

`Form::disabled_when` evaluates the stored record to lock Edit. A locked form has no Save button, save shortcut or autosave, and writes none of its fields. Create has no stored record and stays enabled. Use the resource’s `form_locked` hook when the decision needs a user or an explanatory reason.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

## How expressions run

The browser reacts during editing; the server resolves submitted values after Create defaults. Both evaluators use the shared expression and field-state vectors. Hidden and disabled fields read as `null`, except expression-hidden values kept by `dehydrated_when_hidden`. Repeater and builder expressions read their own item. A visibility or disabling dependency cycle stops boot. Use a live hook when a decision needs database data, and let its returned values feed an expression.

## Troubleshooting

Compare the expression’s inputs at the point the server evaluates them, including defaults and excluded fields.

### A field shows in the browser but its value isn't saved

Check operation restrictions, policy abilities, disabled state and the serialized enum value. A field the server excludes cannot be written by keeping it visible in the browser.

### The panel doesn't boot after adding an expression

Remove the cycle between fields that read one another to decide visibility or disabling. Each field state must settle without a dependency loop.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
