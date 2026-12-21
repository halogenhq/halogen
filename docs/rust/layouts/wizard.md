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

Use `Wizard` to check an order one step at a time. **Next** validates the open step on the server. **Place order** submits the entire form.

## Usage

Build the item table first in `OrderResource::form`. Its [repeater](../forms/repeater.md) requires at least one item, with a product, a positive quantity and a unit price. Put it between **Customer** and **Review**.

::include[../../../rust/examples/shop/docs/layouts/src/wizard.rs#layouts/wizard/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form as a wizard of three steps, Customer, Items and Review, on its first step with the customer and the shipping country."'}

**Binds to:** The fields of `Order`. Each row of `Order::items` has a separate `Form<OrderItem>`.

**Compiles only on:** Steps whose children implement the form component trait for the enclosing model.

**Next** sends a Precognition request for the visible fields of the open step. It uses the form's usual destination, such as `store`, `update`, an action run or a page submit. Halogen checks authorization and field restrictions without saving the record or running the action. These requests share the [live field](../forms/live-fields.md) limit of 60 per minute.

A 204 response advances the wizard. A 422 keeps the current step open, marks the errors and focuses the first one. On a resource page the URL tracks the step, for example `?step=items`.

Final submission validates the full form. If an earlier step has an error, the first such step opens. View shows all steps in order.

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

Each step follows the [section visibility rules](section-and-fieldset.md#visibility). Its fields keep their [individual options](../forms/field-basics.md).

## Navigation

### Steps [#step]

`Wizard::step` appends a step. The order resource asks for the customer before items so the shipping destination is available during review.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.step).

### Free navigation [#skippable]

`Wizard::skippable` lets users jump to any visible step on Create and Edit. Skipping ahead leaves the final validation intact.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable).

### Operation-specific navigation [#skippable_on]

`Wizard::skippable_on(Operation::Edit)` lets staff go straight to an existing order's items. Create still follows the sequence.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.skippable_on).

### Initial step [#start_on_step]

`Wizard::start_on_step` takes a position starting at one. A step in the URL takes priority. If the chosen position is hidden or missing, the wizard opens the first visible step.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.start_on_step).

### Submit wording [#submit_label]

`Wizard::submit_label` sets the last button's text. The order resource uses **Place order**.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.submit_label).

### Completed marker [#completed_icon]

`Wizard::completed_icon` replaces the default check. This two-step `Form<Order>` starts on **Review**, so **Customer** shows `Icon::CircleCheck` beside the active step.

::include[../../../rust/examples/shop/docs/layouts/src/wizard.rs#layouts/wizard/2]{meta='preview="A two-step wizard open on Review with a Total of 378.00, its Customer step marked done with a circled check."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.completed_icon).

## Step content

### Step label [#stepnew]

`Step::new` takes a label. Give steps distinct labels so each has its own kebab-case key in `?step=`.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.new).

### Step content [#stepschema]

`Step::schema` appends fields and layouts. The rules on the item repeater run both on **Next** and on submission.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.schema).

### Step description [#stepdescription]

Use `Step::description` for a line below the label. **Customer** explains that the step also collects the shipping destination.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.description).

### Step icon [#stepicon]

`Step::icon` replaces the step number. The order form uses `Icon::Package` to identify **Items**.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.icon).

### Step columns [#stepcolumns]

`Step::columns` overrides the form's grid for one step. **Review** uses two columns and gives the notes field a full row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.columns).

### After validation [#stepafter_validation]

Use `Step::after_validation` to supply a default for a later step. This version separates the customer selector and shipping country. After **Customer** passes validation, `ship_to_customer` looks up the customer and sets the country for **Shipping**.

::include[../../../rust/examples/shop/docs/layouts/src/wizard.rs#layouts/wizard/3]{meta='title="src/admin/resources/orders.rs"'}

The async function receives `&mut FormState<Order>` with the validated values and `&User` for the panel user. It returns `laravel::Result<()>`. A missing customer leaves the country alone. The user can edit the suggested country before saving.

The browser applies permitted state changes before opening the next step. As with `after_state_updated`, it preserves edits made while the request was in flight. To stop the step, return `InvalidInput` with an error on a field such as `customer_id`.

The hook runs when Precognition validates exactly the step's visible fields. For a single field, validation on blur can also trigger it. Keep writes for the final submit.

Use the hook on resource Create and Edit forms, relation managers, action modals or schema page forms with a submit. An action uses its own input type. A mismatched panel user type causes a server error.

The boot check rejects hooks in read-only page forms, record page forms, attach modal join rows and repeater or builder item forms. Those forms don't send the step request.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.after_validation).

## Restrictions

### Placement [#placement]

Set the wizard's span, start and visual order in the parent grid. Each setting accepts a fixed or responsive value.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Wizard.html#method.column_span).

### Visibility [#visibility]

The wizard skips empty steps and steps hidden by expressions. A denied step and its values stay off the page. Submission validates the fields the user can submit.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Step.html#method.visible_for).

## Testing

Send the headers for **Customer** to `store::<OrderResource>`. As staff, supply a shipping country and omit the customer. The test expects 422 and an error on `customer_id`.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/wizard.rs#layouts/wizard/4]{meta='title="tests/orders.rs"'}

The last assertion checks that the request wrote no order: the seed ships nothing to Iceland.

A successful hook sends changes as percent-encoded JSON in `halogen-form-state`. For an action modal, send the same request headers with `call_action` or `call_page_action`. For a schema page, send them with the form submit.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Action modals](../../actions/modals.md)
- Reference: [Live fields](../forms/live-fields.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
