---
title: Field basics
description: Shared field options define labels, initial values, editing access and placement around a typed control.
type: reference
related:
  - forms/form-state
  - forms/validation-rules
  - forms/form-actions
  - testing/forms
prerequisites:
  - forms/form-state
filament: Field
---

Shared field options define labels, initial values, editing access and placement around a typed control.

## Usage

Every field of package `form` takes these setters, after its constructor's pointer to a field of the probe that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/1]{meta='title="admin/products.go"'}

**Binds to:** the model's field, or an action input's field, that the chosen constructor accepts.

**Checked at boot:** what each setter asks of its field, beside the types that Go's compiler checks on the constructor. These setters don't widen the types a field can write. The resource's form function supplies them wherever its fields appear, including simple-resource and relation-manager forms.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a character count after a product name's label:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: a character count goes below the input: add it with BelowContent
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `Label` | `string` or an `i18n.Label` | Replaces the column-derived label. |
| [Accessible-only label](#hidden_label) | `HiddenLabel` | None | Hides the visible label while preserving the control's accessible name. |
| [Label beside the input](#inline_label) | `InlineLabel` | None | Places the label beside the input from the `sm` container size, 24 rem, up. |
| [Empty input hint](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Displays example text while a control is empty. |
| [Supporting text](#helper_text) | `HelperText` | `string`, `form.Markdown` or an `i18n.Label` | Associates a description below the field with its control. |
| [Label-row hint](#hint) | `Hint` | `string`, `form.Markdown` or an `i18n.Label` | Places a short description at the end of the label row. |
| [Hint icon](#hint_icon) | `HintIcon` | `schema.Icon` | Places an icon beside the hint, or alone when there is no hint text. |
| [Hint color](#hint_color) | `HintColor` | `schema.Color` | Applies a semantic color to the hint and its icon. |
| [Hint explanation](#hint_icon_tooltip) | `HintIconTooltip` | `string` or an `i18n.Label` | Provides hover and focus text for the hint icon, also exposed as its accessible description. |
| [Content after the label](#after_label) | `AfterLabel` | `*form.Slot` | Inserts a text or icon slot between the label and hint. |
| [Content below the input](#below_content) | `BelowContent` | `*form.Slot` | Inserts a slot after helper text. |
| [Required value](#required) | `Required` | None | Requires a value on Create and Edit. |
| [Operation-specific requirement](#required_on) | `RequiredOn` | `...schema.Operation` | Requires a value on the supplied operations. |
| [Hidden required mark](#without_required_mark) | `WithoutRequiredMark` | None | Removes the label's visible and accessible required mark while retaining the rule and control's required state. |
| [Initial value](#default) | `Default` | a value of the column's type | Uses a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Computes the Create value for the request, whose context carries the user. |
| [Excluded operation](#hidden_on) | `HiddenOn` | `...schema.Operation` | Omits a field on the supplied Create, Edit or View operations. |
| [Included operations](#visible_on) | `VisibleOn` | `...schema.Operation` | Limits a field to the supplied operations. |
| [Disabled control](#disabled) | `Disabled` | None | Shows the field as inactive and excludes it from validation and writes. |
| [Operation-specific disabling](#disabled_on) | `DisabledOn` | `...schema.Operation` | Disables the field on the supplied operations and excludes it from their validation and writes. |
| [Read-only value](#read_only) | `ReadOnly` | None | Shows the value without accepting changes. |
| [Initial focus](#autofocus) | `Autofocus` | None | Requests focus when the page opens. |
| [Grid span](#column_span) | `ColumnSpan`, `ResponsiveColumnSpan` | `int`, or a `schema.Responsive[schema.ColumnSpan]` | Chooses a fixed or responsive number of parent-grid columns for the component. |
| [Full grid row](#column_span_full) | `ColumnSpanFull` | None | Spans every column of the parent grid at every container size. |
| [Starting grid column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Chooses a one-based starting column, optionally with responsive values. |
| [Visual grid order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Places negative orders before unordered components and positive orders after them. |
| [Server action beside the hint](#hint_action) | `HintAction` | `action.NewFormAction(...)` | Places a form action beside the label-row hint. |
| [Browser action beside the hint](#hint_client_action) | `HintAction` | a client action | Places a client action beside the hint, such as filling a slug or copying a value. |

The operations are the constants of package `schema`: `schema.OperationCreate`, `schema.OperationEdit` and `schema.OperationView`. [Expressions](expressions.md), [validation](validation.md) and [transformation hooks](transforming-values.md) each have their own guide. `VisibleFor` and `EditableFor` show a field to, and let it be changed by, the users whom a policy ability allows; `Rules` adds any of Laravel for Go's validation rules.

## Label and help

A sentence-case column name supplies the default label. Labels identify controls; helper text and hints add their accessible descriptions. A placeholder alone cannot replace a label.

Every text here takes words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. Helper text and hints also take `form.Markdown`, which the server renders and sanitizes.

### Field label [#label]

`Label` replaces the column-derived label, such as **Number** with **Order number** on an order:

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/2]{meta='title="admin/orders.go"'}

[`TextInput.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Label)

### Accessible-only label [#hidden_label]

`HiddenLabel` hides the visible label while preserving the control's accessible name. Give surrounding content enough context to identify the field visually.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/3]{meta='title="admin/products.go"'}

[`TextInput.HiddenLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HiddenLabel)

### Label beside the input [#inline_label]

`InlineLabel` places the label beside the input when its container reaches the `sm` size, 24 rem. Narrower containers keep the label above it.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/4]{meta='title="admin/customers.go"'}

[`TextInput.InlineLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.InlineLabel)

### Empty input hint [#placeholder]

`Placeholder` displays example text while a control is empty. Use helper text for instructions users still need after typing.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/5]{meta='title="admin/customers.go"'}

[`TextInput.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Placeholder)

### Supporting text [#helper_text]

`HelperText` associates a description below the field with its control.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/6]{meta='title="admin/products.go"'}

[`TextInput.HelperText` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HelperText)

### Label-row hint [#hint]

`Hint` places a short description at the end of the label row, which contributes to the accessible description.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/7]{meta='title="admin/orders.go"'}

[`TextInput.Hint` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Hint)

### Hint icon [#hint_icon]

`HintIcon` places an icon beside the hint, or alone when there is no hint text.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/8]{meta='title="admin/orders.go"'}

[`TextInput.HintIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintIcon)

### Hint color [#hint_color]

`HintColor` applies a semantic color to the hint and its icon.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/9]{meta='title="admin/products.go"'}

[`TextInput.HintColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintColor)

### Hint explanation [#hint_icon_tooltip]

`HintIconTooltip` provides hover and focus text for the hint icon, also exposed as its accessible description. The icon then shows as a button that the keyboard reaches.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/10]{meta='title="admin/orders.go"'}

[`TextInput.HintIconTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintIconTooltip)

### Content after the label [#after_label]

`AfterLabel` inserts a text or icon slot, from `form.NewTextSlot` or `form.NewIconSlot`, between the label and hint. A character count is refused here at boot, as the boot error above shows.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/11]{meta='title="admin/products.go"'}

[`TextInput.AfterLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.AfterLabel)

### Content below the input [#below_content]

`BelowContent` inserts a slot after helper text. `form.NewCharacterCountSlot()` shows the current length and maximum, turning red above the limit.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/12]{meta='title="admin/products.go"'}

[`TextInput.BelowContent` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.BelowContent)

## The required mark

Required fields display an asterisk and expose their requirement to assistive technology. Expressions can update that requirement while users edit. Server rules still decide whether a submission is valid.

### Required value [#required]

`Required` requires a value on Create and Edit. Trimming makes whitespace-only text empty before this rule runs.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/13]{meta='title="admin/customers.go"'}

[`TextInput.Required` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Required)

### Operation-specific requirement [#required_on]

`RequiredOn` requires a value on the supplied operations. A password can be required on Create while an empty Edit input preserves its value.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/14]{meta='title="admin/orders.go"'}

[`TextInput.RequiredOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.RequiredOn)

### Hidden required mark [#without_required_mark]

`WithoutRequiredMark` removes the label's visible and accessible required mark while retaining the rule and control's required state.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/field-basics/15]{meta='title="admin/categories.go"'}

[`TextInput.WithoutRequiredMark` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.WithoutRequiredMark)

## Defaults

Create starts from writable defaults or URL prefill. Edit loads stored values. At boot, each field over a column that the model requires needs an unconditional Create requirement, a default or a server assignment; a pointer column, the key, the timestamps and a column tagged `db:",default"` don't need that coverage. A potentially hidden or locked requirement does not count as unconditional. A `TextInput` over a number column that isn't a pointer is required wherever the page writes it, unless it has a default, since an empty input has no number to write. `laravel.New` returns, for Shop's product form whose SKU isn't required:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: a create could leave out sku, whose column the model requires: show the field on create, with no expression or policy that hides or locks it, and make it Required or RequiredOn(schema.OperationCreate), give it a Default, set it with a Hidden field's FillOnCreateFunc, or make the column a pointer or tag it db:",default"
```

### Initial value [#default]

`Default` sets a fixed Create value, which a create also writes when the request leaves a writable field out. Edit uses the stored value. A value that isn't of the column's type stops the boot.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/17]{meta='title="admin/products.go"'}

[`Select.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Default)

### Initial value from the user [#default_with]

`DefaultFunc` computes the Create value for the request, whose user `auth.User` reads from the context. Its `V` must be the column's type or the type a nullable column points to, or the boot stops; a field takes a `Default` or a `DefaultFunc`, not both. An error it returns fails the request.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/18]{meta='title="admin/orders.go"'}

[`DateTimePicker.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DefaultFunc)

## Hide and disable

Operation-hidden, disabled and read-only fields skip validation and writes. Edit retains their stored values. A Create default does not supply an excluded field; use a model default, a resource hook or a server assignment where needed. Access-sensitive values belong behind policy abilities, not form-value expressions.

### Excluded operation [#hidden_on]

`HiddenOn` omits a field on the supplied Create, Edit or View operations. The server excludes that operation's hidden field from validation and writes.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/19]{meta='title="admin/orders.go"'}

[`DateTimePicker.HiddenOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.HiddenOn)

### Included operations [#visible_on]

`VisibleOn` limits a field to the supplied operations. Each call adds to the operations of the earlier ones.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/20]{meta='title="admin/orders.go"'}

[`TextInput.VisibleOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.VisibleOn)

### Disabled control [#disabled]

`Disabled` shows the field as inactive and excludes it from validation and writes. Create defaults can still affect its display.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/21]{meta='title="admin/products.go"'}

[`TextInput.Disabled` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Disabled)

### Operation-specific disabling [#disabled_on]

`DisabledOn` disables the field on the supplied operations and excludes it from their validation and writes.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/22]{meta='title="admin/orders.go"'}

[`Select.DisabledOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DisabledOn)

### Read-only value [#read_only]

`ReadOnly` shows the value without accepting changes. The server excludes it from validation and writes, including a forged submission.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/23]{meta='title="admin/orders.go"'}

[`TextInput.ReadOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ReadOnly)

## Focus

Choose initial focus only when it helps the user's first task. Errors can subsequently move focus to the first invalid control.

### Initial focus [#autofocus]

`Autofocus` requests focus when the page opens. The first visible requesting field receives it.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/24]{meta='title="admin/products.go"'}

[`TextInput.Autofocus` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autofocus)

## Place in the grid

Fields occupy their parent's grid. Fixed placement applies at all sizes; `schema.Responsive` values adapt to container width, as `schema.NewResponsive(1).From(schema.ContainerSizeXL, 2)` does. [Grid, Flex and container sizes](../layouts/grid-and-flex.md) covers parent columns.

### Grid span [#column_span]

`ColumnSpan` chooses a fixed number of parent-grid columns for the component, and `ResponsiveColumnSpan` one by container size.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/25]{meta='title="admin/orders.go"'}

[`TextInput.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnSpan)

### Full grid row [#column_span_full]

`ColumnSpanFull` spans every column of the parent grid at every container size.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/26]{meta='title="admin/orders.go"'}

[`Textarea.ColumnSpanFull` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.ColumnSpanFull)

### Starting grid column [#column_start]

`ColumnStart` chooses a one-based starting column, optionally with responsive values. Set a span that leaves room for other fields.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/27]{meta='title="admin/orders.go"'}

[`TextInput.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnStart)

### Visual grid order [#column_order]

`ColumnOrder` places negative orders before unordered components and positive orders after them. Keyboard and screen-reader order still follows declarations.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/28]{meta='title="admin/orders.go"'}

[`TextInput.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnOrder)

## Actions beside a field

Form actions operate on unsaved values. Text inputs can also place actions inside the input box with `PrefixAction` and `SuffixAction`; other controls place them beside the hint.

### Server action beside the hint [#hint_action]

`HintAction` with an `action.NewFormAction` places a form action beside the label-row hint. Its type's `Handle` changes unsaved form state through `*form.State`, and its `Authorize` runs on the server, with a `nil` record on Create.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/29]{meta='title="admin/orders.go"'}

[`TextInput.HintAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintAction)

### Browser action beside the hint [#hint_client_action]

`HintAction` with a client action, such as `action.NewSetClientAction` or `action.NewCopyClientAction`, fills a slug or copies a value in the browser. Saving still validates values it sets.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/30]{meta='title="admin/products.go"'}

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

## The panel's form defaults

The panel's `FormDefaults` supplies request-wide defaults. Text trims and time pickers show seconds unless overridden. `halogen.NewFormDefaults()` with `WithoutTrim()`, `WithoutSeconds()` and `LiveValidation()` changes those defaults. Explicit field setters win, and a resource that two panels share takes each one's defaults.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/panel.go#forms/field-basics/31]{meta='title="admin/panel.go"'}

## Testing

Submit an accepted value and a rejected value, then read the record again to check what persisted. This test posts a product without its SKU as JSON, and asserts the `422` and the field's error with `AssertUnprocessable` and `AssertInvalid`:

::include[../../../go/examples/shop/docs/forms/field-basics/tests/products_test.go#forms/field-basics/32]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- How-to: [Show, hide and disable fields](expressions.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Reference: [TextInput](text-input.md)
