---
title: Wizard
description: Fill a form in steps, validate each step before advancing, and submit from the final step.
type: reference
related:
  - layouts/tabs
  - forms/validation
  - layouts/section-and-fieldset
  - actions/modals
prerequisites:
  - forms
filament: Wizard
---

`Wizard` guides the user through a form one step at a time, with submission on the last step.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order's form as a wizard of three steps, Customer, Items and Review, on its first step with the customer and the shipping country."}
# use app::*;
use halogen::Icon;
use halogen::form::{
    DateTimePicker, Form, Operation, Repeater, Select, Step, TableColumn, TextInput,
    Textarea, Wizard,
};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderItem, OrderPolicy, Product};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        let items = Repeater::has_many(Order::items)
            .schema(|item: Form<OrderItem>| {
                item.components((
                    Select::relationship(OrderItem::product_id, Product::name).required(),
                    TextInput::new(OrderItem::quantity).required().min_value(1),
                    TextInput::new(OrderItem::unit_price).prefix("$").required(),
                ))
            })
            .table([
                TableColumn::new("Product"),
                TableColumn::new("Quantity").width("8rem"),
                TableColumn::new("Unit price").width("10rem"),
            ])
            .min_items(1);

        form.components((Wizard::new()
            .skippable_on(Operation::Edit)
            .submit_label("Place order")
            .step(
                Step::new("Customer")
                    .description("Who the order is for, and where it ships.")
                    .icon(Icon::User)
                    .schema((
                        Select::relationship(Order::customer_id, Customer::name)
                            .searchable()
                            .required(),
                        TextInput::new(Order::shipping_country).required().max_length(100),
                    )),
            )
            .step(Step::new("Items").icon(Icon::Package).schema((items,)))
            .step(Step::new("Review").icon(Icon::Receipt).columns(2).schema((
                TextInput::new(Order::number).prefix("#").required().unique(),
                TextInput::new(Order::total).prefix("$").required().min_value(0.0),
                DateTimePicker::new(Order::placed_at).required(),
                Textarea::new(Order::notes).rows(3).column_span_full(),
            ))),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

Pressing **Next** sends a [Precognition](https://laravel.com/docs/precognition) request for the current step's fields to the store or update route. The request applies save authorization and field access restrictions without writing data. Success returns `204` and advances; validation failure returns `422` and keeps the step open. Step requests share the panel's 60-per-minute budget with [live fields](../forms/live-fields.md).

The page stores the open label's slug in `?step=`. In the example, **Items** contains the order-item table, while **Review** contains the number, total, date and notes. Final submission validates every field and reveals a failing step when needed. Wizard buttons replace the sticky save bar. Progress reads "Step 2 of 3" below 42 rem container width; View stacks every step in order.

## Options

| Method | Takes | Does |
|---|---|---|
| [`step`](#step) | `Step` | Adds a step |
| [`skippable`](#skippable) | | Lets the user open any step |
| [`skippable_on`](#skippable_on) | `Operation` | Lets the user open any step on one page |
| [`start_on_step`](#start_on_step) | `usize` | The step that opens when the URL names none |
| [`submit_label`](#submit_label) | `impl Into<String>` | Words the last step's submit button |
| [`completed_icon`](#completed_icon) | `Icon` | Marks completed steps |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its parent's grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Steps

### `step`

`Wizard::step` appends a step with the following options:

| `Step` method | Takes | Does |
|---|---|---|
| [`new`](#stepnew) | `impl Into<String>` | Creates the step under its label |
| [`schema`](#stepschema) | components | Sets its components |
| [`description`](#stepdescription) | `impl Into<String>` | Text under the label |
| [`icon`](#stepicon) | `Icon` | Replaces the step's number |
| [`columns`](#stepcolumns) | `impl Into<Columns>` | Lays its components out in columns of its own |
| [`after_validation`](#stepafter_validation) | a hook | Runs once the step's fields pass |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | | Shows, hides or skips the step |

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.step)

### `Step::new`

`Step::new` takes a label whose slug identifies the step in the query string.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.new)

### `Step::schema`

`Step::schema` adds components after those already declared in the step.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.schema)

### `Step::description`

`Step::description` displays explanatory text below the step label.

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.description)

### `Step::icon`

`Step::icon` displays an icon in place of the step number.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.icon)

### `Step::columns`

`Step::columns` defines a child grid with one-column default spans. Without it, the step uses the form's grid.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.columns)

### `Step::after_validation`

`Step::after_validation` runs a typed server hook between successful step validation and the `204` response. It receives validated step state and can return field errors or fill fields for the next step.

### Skipped steps

Empty steps and steps hidden by expressions are skipped. A policy-hidden step and its values are omitted for denied users. Apply [grid placement](grid-and-flex.md#column_span) and [section visibility](section-and-fieldset.md#visibility) methods to the wizard as needed.

[`Step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html)

## Moving between steps

### `skippable`

`Wizard::skippable` permits opening any step directly on Create and Edit. Submitting still validates all fields.

[`skippable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable)

### `skippable_on`

`Wizard::skippable_on` permits direct step navigation for a selected operation, such as `Operation::Edit`.

[`skippable_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable_on)

### `start_on_step`

`Wizard::start_on_step` sets a one-based initial position when the URL has no step. A hidden or unavailable position resolves to the first visible step.

[`start_on_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.start_on_step)

## Look

### `submit_label`

`Wizard::submit_label` changes the final step's submit-button wording.

[`submit_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.submit_label)

### `completed_icon`

`Wizard::completed_icon` uses a chosen icon instead of the check for completed steps.

```rust,standalone_crate {preview="A two-step wizard open on Review with a Total of 378.00, its Customer step marked done with a circled check."}
# use app::*;
# use halogen::form::*;
use halogen::Icon;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Wizard::new()
    .start_on_step(2)
    .completed_icon(Icon::CircleCheck)
    .step(Step::new("Customer").schema((TextInput::new(Order::shipping_country).required(),)))
    .step(Step::new("Review").schema((TextInput::new(Order::total).required(),)))
# ,)) }
# fn main() {}
```

[`Wizard` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html)

[`completed_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.completed_icon)

## Testing

Send a store or update request with `precognition: true` and `precognition-validate-only` naming the step fields. Assert the `204` or `422` response and verify that the request wrote nothing. The [form testing guide](../testing/forms.md) explains Precognition assertions.

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_customer_step_needs_a_customer(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .store::<OrderResource>(FormData::new().set(Order::shipping_country, "France"))
        .header("precognition", "true")
        .header("precognition-validate-only", "customer_id,shipping_country")
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["customer_id"]);
    app.assert_database_missing("orders", json!({ "shipping_country": "France" }))
        .await;
    Ok(())
}
```

## See also

- Reference: [`Tabs`](tabs.md), for parts of a form opened in any order
- How-to: [Validate input](../forms/validation.md)
- How-to: [Ask for input in a modal](../actions/modals.md), whose modal can hold steps
- Reference: [`Repeater`](../forms/repeater.md#repeaterhas_many), for the order's items
