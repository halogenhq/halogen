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

`Wizard` is a layout component that shows a form one step at a time and submits it from its last step.

![Creating an order in three steps: Customer, Items and Review, with Items open on a table of products and quantities](/previews/forms/wizard.png)

## Usage

A new order takes its customer first, then its items, then the totals the team checks before placing it:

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

**Next** opens the next step only once the server has validated the step's fields. It sends them to the form's own `store` or `update` route as a [Precognition](https://laravel.com/docs/precognition) request: the server authorizes it as it would the save, with the policy and each field's `editable_by`, validates those fields alone, and stops before any write. It answers `204` when they pass, or `422` with their errors, which show under the fields while the step stays open. Each user may make 60 Precognition requests a minute, a budget shared with [live fields](live-fields.md).

The page keeps the open step in the `step` query string, by the slug of its label. The form submits from the last step, whose buttons take the place of the save bar of other forms, and the save validates every field. When a save's errors belong to an earlier step, the wizard goes back to it. In a wizard narrower than the `2xl` container size, 42 rem, the row of steps reads as "Step 2 of 3", and on the View page every step opens from the list of steps.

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

Adds a `Step`, in order. A step takes these:

| `Step` method | Takes | Does |
|---|---|---|
| [`new`](#stepnew) | `impl Into<String>` | Creates the step under its label |
| [`schema`](#stepschema) | components | Sets its components |
| [`description`](#stepdescription) | `impl Into<String>` | Text under the label |
| [`icon`](#stepicon) | `Icon` | Replaces the step's number |
| [`columns`](#stepcolumns) | `impl Into<Columns>` | Lays its components out in columns of its own |
| [`after_validation`](#stepafter_validation) | a hook | Runs once the step's fields pass |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows, hides or skips the step |

### `Step::new`

Creates a step under a label. The label's slug is its key in the `step` query string.

### `Step::schema`

Sets the step's components.

### `Step::description`

Shows text under the label in the row of steps.

### `Step::icon`

Shows an icon in place of the step's number.

### `Step::columns`

Lays the step's components out in columns of its own, each spanning one unless its `column_span` says otherwise. Without it, the step keeps the form's columns.

### `Step::after_validation`

Runs on the server once a step's Precognition request passes, before it answers `204`, with the step's validated state. It can fail the step with errors on its fields, which show as the rules' errors do, or fill in the next step's fields from what this one holds.

### Skipped steps

A step that its conditions hide is skipped, and a step whose components are all hidden doesn't show, so the wizard never stops on an empty step. A user whom `visible_to` denies receives neither the step nor its fields.

[`Step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Step.html)

## Moving between steps

### `skippable`

Lets the user open any step from the row of steps on the create and edit pages, without validating the steps before it. The save still validates every field.

### `skippable_on`

Lets the user open any step on one page alone, as `skippable_on(Operation::Edit)` does for an order whose steps were all filled in once.

### `start_on_step`

Opens the step at that position, counted from one, when the URL names none. The first step opens otherwise, and also when no step sits at that position or the user may not see it.

## Look

### `submit_label`

Words the button that submits the form on the last step, rather than the page's own.

### `completed_icon`

Marks each step the user has completed with that icon, rather than a check.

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

## Testing

A step's **Next** is a `store` or an `update` with the framework's Precognition headers: `precognition: true`, and `precognition-validate-only` listing the step's fields. It answers `204` or `422` and writes nothing. See [Test forms](../testing/forms.md):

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
