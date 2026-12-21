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

Build the item table first in the orders resource's form. Its [repeater](../forms/repeater.md) requires at least one item, with a product, a positive quantity and a unit price. Put it between **Customer** and **Review**.

::include[../../../go/examples/shop/docs/layouts/wizard/admin/orders.go#layouts/wizard/1]{meta='title="admin/orders.go"'}

**Binds to:** nothing of its own. Every step holds fields over the same `models.Order`, and each row of `o.Items` has a form over `models.OrderItem`.

**Checked at boot:** each component inside, as the form checks it anywhere. The error names the step, such as `the "Review" step`.

**Next** sends a Precognition request for the visible fields of the open step. It goes to the form's usual destination, such as the create or update route, an action's run or a page's submit. Halogen checks authorization and field restrictions without saving the record or running the action. These requests share the [live fields'](../forms/live-fields.md) limit of 60 a minute for each user.

A `204` advances the wizard. A `422` keeps the step open, marks the errors and focuses the first one. On a resource page the URL tracks the step, as in `?step=items`.

The final submit validates the whole form. If an earlier step has an error, the first such step opens. View shows every step in order.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Steps](#step) | `Step` | `*form.Step` | Append a step. |
| [Free navigation](#skippable) | `Skippable` | None | Open any step. |
| [Operation-specific navigation](#skippable_on) | `SkippableOn` | `...schema.Operation` | Open any step on one operation's page. |
| [Initial step](#start_on_step) | `StartOnStep` | One-based `int` | Choose the step that opens first. |
| [Submit wording](#submit_label) | `SubmitLabel` | Text, or a catalog's label | Name the final button. |
| [Completed marker](#completed_icon) | `CompletedIcon` | `schema.Icon` | Replace the check. |
| [Step label](#stepnew) | `NewStep` | `string` | Name the step and its key. |
| [Step content](#stepschema) | `Step.Schema` | `...form.Component` | Append the step's components. |
| [Step description](#stepdescription) | `Step.Description` | Text, or a catalog's label | Explain the step. |
| [Step icon](#stepicon) | `Step.Icon` | `schema.Icon` | Replace its number. |
| [Step columns](#stepcolumns) | `Step.Columns`, `Step.ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Set the step's grid. |
| [After validation](#stepafter_validation) | `Step.AfterValidation` | `func(context.Context, *form.State) error` | Run once the step's fields are valid. |
| [Placement](#placement) | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `int` or responsive values | Place the wizard. |
| [Visibility](#visibility) | `HiddenOn`, `VisibleWhen`, `HiddenWhen`, `VisibleFor` | Operation, expression or ability | Skip hidden steps and restrict their fields. |

A step's fields inherit its restrictions, as [Apply visibility to a group](compose.md#apply-visibility-to-a-group) describes. They keep their [own options](../forms/field-basics.md).

## Navigation

### Steps [#step]

`Wizard.Step` appends a step. The orders resource asks for the customer before the items, so the review follows both.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.Step).

### Free navigation [#skippable]

`Skippable` lets users jump to any visible step on Create and Edit. Skipping ahead leaves the final validation in place.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.Skippable).

### Operation-specific navigation [#skippable_on]

`SkippableOn(schema.OperationEdit)` lets staff go straight to an existing order's items. Create still follows the sequence.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.SkippableOn).

### Initial step [#start_on_step]

`StartOnStep` takes a position counted from one. A step in the URL takes priority. If the position is hidden or has no step, the wizard opens the first visible step.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.StartOnStep).

### Submit wording [#submit_label]

`SubmitLabel` sets the last button's text. The orders resource uses **Place order**.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.SubmitLabel).

### Completed marker [#completed_icon]

`CompletedIcon` replaces the default check. This two-step order form starts on **Review**, so **Customer** shows `schema.IconCircleCheck` beside the active step.

::include[../../../go/examples/shop/docs/layouts/wizard/admin/forms.go#layouts/wizard/2]{meta='title="admin/orders.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.CompletedIcon).

## Step content

### Step label [#stepnew]

`NewStep` takes a label. Give each step a distinct label, so each has its own kebab-case key in `?step=`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewStep).

### Step content [#stepschema]

`Step.Schema` appends fields and layouts, a [repeater](../forms/repeater.md) among them. The rules of the item repeater run both on **Next** and on the final submit.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Schema).

### Step description [#stepdescription]

`Step.Description` adds a line below the label. **Customer** says that the step asks where the order ships too.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Description).

### Step icon [#stepicon]

`Step.Icon` replaces the step's number. The order form marks **Items** with `schema.IconPackage`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Icon).

### Step columns [#stepcolumns]

`Step.Columns` overrides the form's grid for one step, and `Step.ResponsiveColumns` sets it by container size. **Review** uses two columns and gives the notes a full row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Columns).

### After validation [#stepafter_validation]

`AfterValidation` fills in a later step from the one the user finished. This form puts the customer and the shipping country in steps of their own. Once **Customer** passes validation, `shipToCustomer` looks up the customer and sets the country of **Shipping**.

::include[../../../go/examples/shop/docs/layouts/wizard/admin/shipping.go#layouts/wizard/3]{meta='title="admin/orders.go"'}

The hook takes the request's context and the form's `*form.State`, whose `Get` and `Set` take pointers into the model that the form's function receives. That is why `shipToCustomer` takes `o` and returns the hook. `Get` reports `false` when the state holds no value for the field, so a missing customer leaves the country alone. The user can still change the suggested country before saving.

The browser applies the hook's changes before it opens the next step. As with a [live field's](../forms/live-fields.md) `AfterStateUpdated`, it keeps the edits made while the request was in flight. To stop the step, return a `*web.InputError` with an error on a field such as `customer_id`. Any other error fails the request.

The hook runs when Precognition validates exactly the step's visible fields. A step of a single field can also run it when that field validates on blur. Keep writes for the final submit.

The hook runs on the create and edit form of a resource or a relation manager, in an action's modal and on the form of a schema page that submits. In a modal, the pointers are into the action's own input type.

The other forms send no step to the server, so the boot refuses the hook there: a read-only page's, a record page's, the join row's of an attach modal, the options' of an export or an import, a dashboard's filters and the items of a repeater or a builder.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.AfterValidation).

## Restrictions

### Placement [#placement]

Set the wizard's span, start and visual order in the parent grid. `ColumnSpan` takes a number of columns, and `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder` take values by container size.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.ColumnSpan).

### Visibility [#visibility]

The wizard skips empty steps and the steps that an expression hides. A denied step and its values stay off the page, and the final submit validates only the fields that the user may submit.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.VisibleFor).

## Testing

Send a Precognition request to the create route that names the fields of a step. As one of the staff, send a shipping country without a customer, and expect a `422` with an error on `customer_id`.

::include[../../../go/examples/shop/docs/layouts/wizard/tests/orders_test.go#layouts/wizard/4]{meta='title="tests/orders_test.go"'}

The last assertion checks that the request wrote no order: the seed ships nothing to Iceland.

A hook's changes come back as percent-encoded JSON in the `Halogen-Form-State` header, which `url.PathUnescape` decodes. To check a step of an action's modal, post the same headers to the action's endpoint, as [Validate an action's input without running it](../testing/actions.md#validate-an-actions-input-without-running-it) shows. For a schema page, send them with the form's submit.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Action modals](../../actions/modals.md)
- Reference: [React to input on the server](../forms/live-fields.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
