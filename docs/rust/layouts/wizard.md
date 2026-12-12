---
title: "Wizard"
description: Collect typed input in ordered steps, each validated on the server before the next opens, and submit the whole form from the last.
type: reference
related:
  - layouts/tabs
  - forms/validation
  - forms/live-fields
  - layouts/section-and-fieldset
  - actions/modals
prerequisites:
  - forms
filament: Wizard
---

`Wizard` splits a form into ordered steps. The server validates each step before the next one opens, and the last step submits the whole form.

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

**Binds to:** fields of the containing form's model. **Compiles only on:** form components of that model in every step.

**Next** sends a Precognition request for the open step's fields to where the form saves: a resource's `store` or `update` route, an action's run or a page's submit. The authorization and the fields' restrictions run, and nothing is written or run. A `204` opens the next step; a `422` keeps the step open, marks its errors and moves the focus to the first one. These requests share the live fields' budget of 60 a minute.

On a resource's page, the open step is kept in `?step=`, under the key that the contract derives from its label. The final submit validates the whole form and opens the first earlier step that has an error. The View page shows every step under one another, since nothing there is filled in.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Steps](#step) | `step` | `Step` | Append a step. |
| [Free navigation](#skippable) | `skippable` | Flag | Open any step. |
| [Operation-specific navigation](#skippable_on) | `skippable_on` | `Operation` | Open any step on one operation's page. |
| [Initial step](#start_on_step) | `start_on_step` | One-based `usize` | Choose the step that opens first. |
| [Submit wording](#submit_label) | `submit_label` | Text | Name the final button. |
| [Completed marker](#completed_icon) | `completed_icon` | `Icon` | Replace the check. |
| [Step label](#stepnew) | `Step::new` | Text | Name the step and its key. |
| [Step content](#stepschema) | `Step::schema` | Components | Append the step's components. |
| [Step description](#stepdescription) | `Step::description` | Text | Explain the step. |
| [Step icon](#stepicon) | `Step::icon` | `Icon` | Replace its number. |
| [Step columns](#stepcolumns) | `Step::columns` | Columns | Set the step's grid. |
| [After validation](#stepafter_validation) | `Step::after_validation` | Typed server hook | Run once the step's fields are valid. |
| [Placement](#placement) | `column_span / column_span_full / column_start / column_order` | Responsive values | Place the wizard. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Skip hidden steps and restrict their fields. |

[Field basics](../forms/field-basics.md) covers the options of the fields inside, and [section visibility](section-and-fieldset.md#visibility) the restrictions they take on.

## Navigation

### Steps [#step]

Append the steps in the order users complete the task.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.step).

### Free navigation [#skippable]

Let users open any step on Create and Edit. The final submit still validates every field.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable).

### Operation-specific navigation [#skippable_on]

Let users open any step on one operation's page, such as Edit for an order that was completed once.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable_on).

### Initial step [#start_on_step]

Open a one-based position when the URL names no step. A position that is missing or hidden falls back to the first step shown.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.start_on_step).

### Submit wording [#submit_label]

Name the final button after what submitting does.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.submit_label).

### Completed marker [#completed_icon]

Show an icon in place of a completed step's check.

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

The label names the step and derives its key in the query string. Keep the labels of one wizard distinct.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.new).

### Step content [#stepschema]

Append the step's typed fields and layouts. Their rules run when the step is validated and again on the final submit.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.schema).

### Step description [#stepdescription]

Show supporting text below the step's label.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.description).

### Step icon [#stepicon]

Replace the step's number with an icon, beside its label.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.icon).

### Step columns [#stepcolumns]

Set the step's grid. Without it, the step lays out in the form's columns.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.columns).

### After validation [#stepafter_validation]

Run a typed hook on the server once **Next** finds the step's fields valid, before the next step opens. The hook takes `&mut FormState<Order>` with the step's values as they validated and the panel's user, returns `laravel::Result<()>`, and may await queries. Here the order ships to its customer's country unless the user changes it on the next step:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, FormState, Select, Step, TextInput, Wizard};

use crate::models::{Customer, Order, User};

async fn ship_to_customer(state: &mut FormState<Order>, _user: &User) -> laravel::Result<()> {
    if let Some(id) = state.get(Order::customer_id)
        && let Some(customer) = Customer::find(id).await?
    {
        state.set(Order::shipping_country, customer.country);
    }
    Ok(())
}

fn form(form: Form<Order>) -> Form<Order> {
    form.components((Wizard::new()
        .step(
            Step::new("Customer")
                .schema((Select::relationship(Order::customer_id, Customer::name).required(),))
                .after_validation(ship_to_customer),
        )
        .step(Step::new("Shipping").schema((TextInput::new(Order::shipping_country).required(),))),))
}
# fn main() {}
```

The hook's values and changes reach the page as a live field's `after_state_updated` does (see [Live fields](../forms/live-fields.md)): the values of the fields the user may change, and how the page shows the fields they see. The page takes them before it opens the next step, and keeps a value the user typed after pressing **Next**. Nothing is written: the final submit validates every field again.

To fail the step, the hook returns an `InvalidInput` on the step's fields, such as `Err(InvalidInput::new().with("customer_id", "…").into())`, and the step shows it as it shows their rules' errors.

The hook runs on the Precognition request that validates exactly the step's fields that the user sees, which is what **Next** sends. A step of one field whose live validation runs as the user leaves it runs the hook then as well. The forms that run it are a resource's create and edit forms, a relation manager's, an action's modal, typed by the action's input, and a schema page's form with a submit. The panel refuses to boot with one in a page's read-only form, a record page's form, an attach modal's join row form or the form of a repeater's or a builder's items, since none of them sends that request. A hook that takes another user type than the panel's is a server error.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.after_validation).

## Restrictions

### Placement [#placement]

Place the wizard in the parent's grid with span, start and order setters, fixed or responsive.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.column_span).

### Visibility [#visibility]

A step that is empty or that its expressions hide is skipped. A step that a policy denies is left out with its values. The final submit validates the fields the user may submit.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.visible_for).

## Testing

Send the Precognition headers that **Next** sends, naming the step's fields, then assert the field errors and that nothing was written. A step whose `after_validation` ran answers its changes in the `halogen-form-state` header, as percent-encoded JSON. An action's modal takes the same headers on `call_action` or `call_page_action`, and a schema page's form on its submit.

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
- Reference: [Action modals](../actions/modals.md)
- Reference: [Live fields](../forms/live-fields.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
