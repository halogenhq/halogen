---
title: "Wizard"
description: Collect typed input in ordered steps with server validation before advancing and a final complete-form submit.
type: reference
related:
  - layouts/tabs
  - forms/validation
  - layouts/section-and-fieldset
  - actions/modals
prerequisites:
  - forms
filament: Wizard
roadmap: [P29]
---

`Wizard` guides users through a form in validated steps and submits from the last step.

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

**Binds to:** fields of the containing form's model. **Compiles only on:** matching form components in every step.

**Next** sends Precognition to the form's store or update endpoint for the current fields. Save authorization and field restrictions run, but the request writes nothing. A `204` advances; `422` retains the step and marks its errors. These requests share the live-field budget of 60 per minute.

The selected step is stored in `?step=` using the label's contract-derived key. Final submission validates the entire form and reveals an earlier failing step. A View page presents the steps for reading rather than requiring write validation.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Steps](#step) | `step` | `Step` | Append a step. |
| [Free navigation](#skippable) | `skippable` | Flag | Open any step. |
| [Operation-specific navigation](#skippable_on) | `skippable_on` | `Operation` | Open any step for an operation. |
| [Initial step](#start_on_step) | `start_on_step` | One-based `usize` | Choose fallback selection. |
| [Submit wording](#submit_label) | `submit_label` | Text | Name the final button. |
| [Completed marker](#completed_icon) | `completed_icon` | `Icon` | Replace the check. |
| [Step label](#stepnew) | `Step::new` | Text | Name the step and key. |
| [Step content](#stepschema) | `Step::schema` | Components | Append child fields. |
| [Step description](#stepdescription) | `Step::description` | Text | Explain the step. |
| [Step icon](#stepicon) | `Step::icon` | `Icon` | Replace its number. |
| [Step columns](#stepcolumns) | `Step::columns` | Columns | Set a child grid. |
| [After validation](#stepafter_validation) | `Step::after_validation` | Typed server hook | Run after successful step validation. |
| [Placement](#placement) | `column_span / column_span_full / column_start / column_order` | Responsive values | Place the wizard. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Skip hidden steps and restrict their fields. |

Use [Field basics](../forms/field-basics.md) for child options and [section visibility](section-and-fieldset.md#visibility) for inherited restrictions.

## Navigation


### Steps [#step]

Append a step in the order users complete the task.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.step).

### Free navigation [#skippable]

Permit direct navigation on Create and Edit. Final submission still validates every field.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable).

### Operation-specific navigation [#skippable_on]

Permit direct navigation on one operation, such as Edit for an already completed order.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable_on).

### Initial step [#start_on_step]

Use a one-based initial position when the URL names no step. Missing or hidden positions fall back to the first visible step.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.start_on_step).

### Submit wording [#submit_label]

Replace the final button label with the outcome of submission.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.submit_label).

### Completed marker [#completed_icon]

Use an icon in place of the completed-step check.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.completed_icon).

## Step content


### Step label [#stepnew]

A label names the step and derives its query-string key. Keep labels distinct.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.new).

### Step content [#stepschema]

Append typed fields; their validation rules also run on final submission.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.schema).

### Step description [#stepdescription]

Show supporting text below the step label.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.description).

### Step icon [#stepicon]

Replace the step’s number with an icon while retaining its label.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.icon).

### Step columns [#stepcolumns]

Set a child grid. Without it, the step inherits the form grid.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.columns).

### After validation [#stepafter_validation]

Run a typed hook after the step passes Precognition validation and before returning success. The hook receives validated state and can return field errors or patch following state.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.after_validation).

## Restrictions


### Placement [#placement]

Use parent-grid span, start and visual order setters with fixed or responsive values.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.column_span).

### Visibility [#visibility]

Empty and expression-hidden steps are skipped. Policy-denied steps and values are omitted. Final validation applies to the fields the user is allowed to submit.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.visible_for).

## Testing

Send Precognition headers naming the step fields, assert the field errors and verify the database remains unchanged:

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

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
