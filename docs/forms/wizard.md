---
title: Wizard
description: A layout component that fills a form one step at a time, validating each step on the server before the next opens.
type: reference
related:
  - forms/tabs
  - forms/validation
  - forms/section-and-fieldset
  - actions/modals
prerequisites:
  - forms
filament: Wizard
preview: An order's form as a wizard of three steps, Customer, Items and Review, on its first step with the customer and the shipping country.
---

`Wizard` divides a form into steps and submits from the final step.

![Creating an order in three steps: Customer, Items and Review, with Items open on a table of products and quantities](/previews/forms/wizard.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

**Next** validates the current step through a [Precognition](https://laravel.com/docs/precognition) request to the form's store or update route. Normal save authorization and field access restrictions apply. Valid fields produce `204`; invalid fields produce `422` and leave the step open. These requests write nothing and share the 60-per-minute panel budget with [live fields](live-fields.md).

The current step's label slug is stored in `?step=`. Final submission validates every field and opens an earlier failing step when needed. The last step's buttons replace the sticky save bar. Below a 42 rem container width, progress reads as "Step 2 of 3". View displays all steps together in order.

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
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Steps

### `step`

Appends a step with these options:

| `Step` method | Takes | Does |
|---|---|---|
| [`new`](#stepnew) | `impl Into<String>` | Creates the step under its label |
| [`schema`](#stepschema) | components | Sets its components |
| [`description`](#stepdescription) | `impl Into<String>` | Text under the label |
| [`icon`](#stepicon) | `Icon` | Replaces the step's number |
| [`columns`](#stepcolumns) | `impl Into<Columns>` | Lays its components out in columns of its own |
| [`after_validation`](#stepafter_validation) | a hook | Runs once the step's fields pass |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows, hides or skips the step |

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.step)

### `Step::new`

Creates a step whose label slug identifies it in the query string.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.new)

### `Step::schema`

Appends components to the step.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.schema)

### `Step::description`

Adds explanatory text below the step label.

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.description)

### `Step::icon`

Replaces the step number with an icon.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.icon)

### `Step::columns`

Declares a child grid with one-column default spans. Without it, the step inherits the form's grid.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.columns)

### `Step::after_validation`

Runs a typed server hook after the step passes validation and before the `204` response. The hook receives validated step state and can return field errors or fill values for the next step.

### Skipped steps

Condition-hidden and empty steps are skipped. Policy-hidden steps and their values are omitted for denied users. The wizard uses [grid placement](grid-and-flex.md#column_span) and [section visibility](section-and-fieldset.md#visibility) methods too.

[`Step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html)

## Moving between steps

### `skippable`

Allows direct navigation to any step on Create and Edit. Final submission still validates the whole form.

[`skippable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable)

### `skippable_on`

Enables direct navigation for one operation, such as `Operation::Edit`.

[`skippable_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable_on)

### `start_on_step`

Sets the initial position, counted from one, when the URL names none. An invalid or hidden position falls back to the first visible step.

[`start_on_step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.start_on_step)

## Look

### `submit_label`

Overrides the final step's submit-button text.

[`submit_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.submit_label)

### `completed_icon`

Replaces the check marking completed steps.

```rust,standalone_crate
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

Send a store or update request with `precognition: true` and `precognition-validate-only` listing the step's fields. Assert `204` or `422` and verify that nothing was written. [Test forms](../testing/forms.md) explains these requests.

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
- How-to: [Validate input](validation.md)
- How-to: [Ask for input in a modal](../actions/modals.md), whose modal can hold steps
- Reference: [`Repeater`](repeater.md#repeaterhas_many), for the order's items
