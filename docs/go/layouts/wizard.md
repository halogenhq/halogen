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

The orders resource asks for the customer first, then where the order ships, and ends on a review of its number, total and date. `shipToCustomer` runs between the first two steps and [suggests the country](#stepafter_validation).

::include[../../../go/examples/shop/docs/layouts/wizard/admin/orders.go#layouts/wizard/3]{meta='title="admin/orders.go"'}

**Binds to:** nothing of its own. Every step holds fields over the same `models.Order`.

**Checked at boot:** each component inside, as the form checks it anywhere. The error names the step, such as `the "Review" step`.

**Next** sends a Precognition request for the visible fields of the open step. It uses the form's usual destination, such as the create or update route, an action's run or a page's submit. Halogen checks authorization and field restrictions without saving the record or running the action. Each user has 60 of these requests a minute, which [live validation](../forms/validation.md) shares.

A 204 response advances the wizard. A 422 keeps the current step open, marks the errors and focuses the first one. On a resource page the URL tracks the step, for example `?step=shipping`.

Final submission validates the full form. If an earlier step has an error, the first such step opens. View shows all steps in order.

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

[Apply visibility to a group](compose.md#apply-visibility-to-a-group) covers the restrictions that a step's fields inherit. The fields keep their [individual options](../forms/field-basics.md).

## Navigation

### Steps [#step]

`Wizard.Step` appends a step. The orders resource asks for the customer before the shipping country, so the form can suggest one from the other.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.Step).

### Free navigation [#skippable]

`Skippable` lets users jump to any visible step on Create and Edit. Skipping ahead leaves the final validation intact.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.Skippable).

### Operation-specific navigation [#skippable_on]

`SkippableOn(schema.OperationEdit)` lets staff go straight to an existing order's review. Create still follows the sequence.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.SkippableOn).

### Initial step [#start_on_step]

`StartOnStep` takes a position starting at one. A step in the URL takes priority. If the chosen position is hidden or missing, the wizard opens the first visible step.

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

`NewStep` takes a label. Give steps distinct labels so each has its own kebab-case key in `?step=`.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewStep).

### Step content [#stepschema]

`Step.Schema` appends fields and layouts. The rules of a step's fields run both on **Next** and on submission.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Schema).

### Step description [#stepdescription]

Use `Step.Description` for a line below the label. **Customer** explains who the step asks about.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Description).

### Step icon [#stepicon]

`Step.Icon` replaces the step number. The order form uses `schema.IconTruck` to identify **Shipping**.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Icon).

### Step columns [#stepcolumns]

`Step.Columns` overrides the form's grid for one step. **Review** uses two columns and gives the notes field a full row.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.Columns).

### After validation [#stepafter_validation]

Use `AfterValidation` to supply a default for a later step. In the [orders resource](#usage), `shipToCustomer` looks up the customer once **Customer** passes validation and sets the country for **Shipping**.

The hook takes the request's context and the form's `*form.State`, whose `Get` and `Set` take pointers into the model that the form's function receives. That is why `shipToCustomer` takes `o` and returns the hook. `Get` reports `false` when the state holds no value for the field. A missing customer leaves the country alone. The user can edit the suggested country before saving.

The browser applies permitted state changes before opening the next step. As with `AfterStateUpdated`, it preserves edits made while the request was in flight. To stop the step, return a `*web.InputError` with an error on a field such as `customer_id`. Any other error fails the request.

The hook runs when Precognition validates exactly the step's visible fields. For a step of a single field, validation on blur can also trigger it. Keep writes for the final submit.

Use the hook on the create and edit form of a resource or a [relation manager](../resources/relation-managers.md). The boot check rejects it in an action's modal, a page's form and the items of a repeater or a builder.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.AfterValidation).

## Restrictions

### Placement [#placement]

Set the wizard's span, start and visual order in the parent grid. `ColumnSpan` takes a number of columns, and `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder` take values that vary by container size.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Wizard.ColumnSpan).

### Visibility [#visibility]

The wizard skips empty steps and steps hidden by expressions. A denied step and its values stay off the page. Submission validates the fields the user can submit.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Step.VisibleFor).

## Testing

Send a Precognition request to the create route that names the fields of a step. As staff, supply a shipping country and omit the customer. The test expects 422 and an error on `customer_id`.

::include[../../../go/examples/shop/docs/layouts/wizard/tests/orders_test.go#layouts/wizard/4]{meta='title="tests/orders_test.go"'}

The last assertion checks that the request wrote no order: the seed ships nothing to Iceland.

A successful hook sends changes as percent-encoded JSON in the `Halogen-Form-State` header, which `url.PathUnescape` decodes. For an action's modal, post the same headers to the action's endpoint, as [Validate an action's input without running it](../testing/actions.md#validate-an-actions-input-without-running-it) shows. For a schema page, send them with the form's submit.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Action modals](../actions/modals.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
