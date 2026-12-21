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

**Checked at boot:** what each setter asks of its field, beside the types that Go's compiler checks on the constructor. These setters don't widen the types that a field can write. They work wherever the field appears, simple resources' and relation managers' forms included.

<details>
<summary>Boot error</summary>

For Shop with a character count after a product name's label, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: a character count goes below the input: add it with BelowContent
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `Label` | `string` or an `i18n.Label` | Replaces the label derived from the column. |
| [Accessible-only label](#hidden_label) | `HiddenLabel` | None | Hides the visible label and keeps the control's accessible name. |
| [Label beside the input](#inline_label) | `InlineLabel` | None | Places the label beside the input from the `sm` container size, 24 rem, up. |
| [Empty input hint](#placeholder) | `Placeholder` | `string` or an `i18n.Label` | Shows example text while the control is empty. |
| [Supporting text](#helper_text) | `HelperText` | `string`, `form.Markdown` or an `i18n.Label` | Adds a description below the field that describes its control. |
| [Label-row hint](#hint) | `Hint` | `string`, `form.Markdown` or an `i18n.Label` | Places a short description at the end of the label row. |
| [Hint icon](#hint_icon) | `HintIcon` | `schema.Icon` | Places an icon beside the hint, or alone when there's no hint text. |
| [Hint color](#hint_color) | `HintColor` | `schema.Color` | Colors the hint and its icon. |
| [Hint explanation](#hint_icon_tooltip) | `HintIconTooltip` | `string` or an `i18n.Label` | Gives the hint icon text on hover and focus, which also describes it to assistive technology. |
| [Content after the label](#after_label) | `AfterLabel` | `*form.Slot` | Inserts a text or icon slot between the label and the hint. |
| [Content below the input](#below_content) | `BelowContent` | `*form.Slot` | Inserts a slot after the helper text. |
| [Required value](#required) | `Required` | None | Requires a value on Create and Edit. |
| [Operation-specific requirement](#required_on) | `RequiredOn` | `...schema.Operation` | Requires a value on the operations given. |
| [Hidden required mark](#without_required_mark) | `WithoutRequiredMark` | None | Removes the label's visible and accessible required mark, and keeps the rule and the control's required state. |
| [Initial value](#default) | `Default` | A value of the column's type | Sets a fixed Create value, which a create also writes when its request leaves the field out. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works out the Create value for the request, whose context carries the user. |
| [Excluded operation](#hidden_on) | `HiddenOn` | `...schema.Operation` | Leaves the field out on the Create, Edit or View operations given. |
| [Included operations](#visible_on) | `VisibleOn` | `...schema.Operation` | Limits the field to the operations given. |
| [Disabled control](#disabled) | `Disabled` | None | Shows the field as inactive and leaves it out of validation and the write. |
| [Operation-specific disabling](#disabled_on) | `DisabledOn` | `...schema.Operation` | Disables the field on the operations given, and leaves it out of their validation and write. |
| [Read-only value](#read_only) | `ReadOnly` | None | Shows the value without accepting changes. |
| [Initial focus](#autofocus) | `Autofocus` | None | Asks for focus when the page opens. |
| [Grid span](#column_span) | `ColumnSpan`, `ResponsiveColumnSpan` | `int`, or a `schema.Responsive[schema.ColumnSpan]` | Spans a fixed number of the parent grid's columns, or a number by container size. |
| [Full grid row](#column_span_full) | `ColumnSpanFull` | None | Spans every column of the parent grid at every container size. |
| [Starting grid column](#column_start) | `ColumnStart` | `schema.Responsive[int]` | Starts the field at a column, counted from one, by container size if you like. |
| [Visual grid order](#column_order) | `ColumnOrder` | `schema.Responsive[int]` | Places negative orders before the unordered components and positive orders after them. |
| [Server action beside the hint](#hint_action) | `HintAction` | `action.NewFormAction(...)` | Places a form action beside the label row's hint. |
| [Browser action beside the hint](#hint_client_action) | `HintAction` | A client action | Places a client action beside the hint, such as one that fills a slug or copies a value. |

The operations are the constants of package `schema`: `schema.OperationCreate`, `schema.OperationEdit` and `schema.OperationView`. Look up constraints in [Validation rules](validation-rules.md), and add any of Laravel Go's rules with `Rules`. Use [expressions](expressions.md) for conditions, the `VisibleFor` and `EditableFor` [abilities](../../users-and-access/authorization.md#field-authorization) for access, and [transformation hooks](transforming-values.md) or [live fields](live-fields.md) to change values.

## Label and help

The column's name in sentence case is the default label. A label identifies its control, while helper text and hints describe it to assistive technology too. A placeholder alone can't replace a label.

Every text here takes words or a label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the request's locale. Helper text and hints also take `form.Markdown`, of words or an `i18n.Label`, which the server renders in the request's locale and sanitizes, a catalog's message as much as your own words.

### Field label [#label]

`Label` replaces the label derived from the column, such as **Number** with **Order number** on an order:

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/2]{meta='title="admin/orders.go"'}

[`TextInput.Label` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Label)

### Accessible-only label [#hidden_label]

`HiddenLabel` hides the visible label and keeps the control's accessible name. Give the content around it enough context to identify the field.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/3]{meta='title="admin/products.go"'}

[`TextInput.HiddenLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HiddenLabel)

### Label beside the input [#inline_label]

`InlineLabel` places the label beside the input when its container reaches the `sm` size, 24 rem. A narrower container keeps the label above it.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/4]{meta='title="admin/customers.go"'}

[`TextInput.InlineLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.InlineLabel)

### Empty input hint [#placeholder]

`Placeholder` shows example text while the control is empty. Use helper text for instructions that the user still needs after typing.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/5]{meta='title="admin/customers.go"'}

[`TextInput.Placeholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Placeholder)

### Supporting text [#helper_text]

`HelperText` adds a description below the field, which describes its control.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/6]{meta='title="admin/products.go"'}

[`TextInput.HelperText` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HelperText)

### Label-row hint [#hint]

`Hint` places a short description at the end of the label row, which joins the control's accessible description.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/7]{meta='title="admin/orders.go"'}

[`TextInput.Hint` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Hint)

### Hint icon [#hint_icon]

`HintIcon` places an icon beside the hint, or alone when there's no hint text.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/8]{meta='title="admin/orders.go"'}

[`TextInput.HintIcon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintIcon)

### Hint color [#hint_color]

`HintColor` colors the hint and its icon with one of the panel's colors.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/9]{meta='title="admin/products.go"'}

[`TextInput.HintColor` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintColor)

### Hint explanation [#hint_icon_tooltip]

`HintIconTooltip` gives the hint icon text on hover and focus, which also becomes its accessible description. The icon then shows as a button that the keyboard reaches.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/10]{meta='title="admin/orders.go"'}

[`TextInput.HintIconTooltip` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintIconTooltip)

### Content after the label [#after_label]

`AfterLabel` inserts a text or icon slot, from `form.NewTextSlot` or `form.NewIconSlot`, between the label and the hint. A character count here fails the boot, as the boot error under **Usage** shows.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/11]{meta='title="admin/products.go"'}

[`TextInput.AfterLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.AfterLabel)

### Content below the input [#below_content]

`BelowContent` inserts a slot after the helper text. `form.NewCharacterCountSlot()` shows the current length and the maximum, and turns red above the limit.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/12]{meta='title="admin/products.go"'}

[`TextInput.BelowContent` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.BelowContent)

## The required mark

A required field shows an asterisk and tells assistive technology that it's required. Expressions can change that requirement while the user edits. The server's rules still decide whether a submit is valid.

### Required value [#required]

`Required` requires a value on Create and Edit. Trimming makes text of whitespace alone empty before this rule runs.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/13]{meta='title="admin/customers.go"'}

[`TextInput.Required` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Required)

### Operation-specific requirement [#required_on]

`RequiredOn` requires a value on the operations given. A password can be required on Create, while an empty input on Edit keeps the stored value.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/14]{meta='title="admin/orders.go"'}

[`TextInput.RequiredOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.RequiredOn)

### Hidden required mark [#without_required_mark]

`WithoutRequiredMark` removes the label's visible and accessible required mark, and keeps the rule and the control's required state.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/field-basics/15]{meta='title="admin/categories.go"'}

[`TextInput.WithoutRequiredMark` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.WithoutRequiredMark)

## Defaults

Create starts from the writable fields' defaults or from values in its URL. Edit loads the stored values. At boot, each field over a column that the model requires needs a requirement on Create that nothing can lift, a default or a value that the server assigns. A pointer column, the key, the timestamps and a column tagged `db:",default"` need none of these. A requirement that an expression or a policy can hide or lock doesn't count. A `TextInput` over a number column that isn't a pointer is required wherever the page writes it, unless it has a default, since an empty input has no number to write. For Shop's product form whose SKU isn't required, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: a create could leave out sku, whose column the model requires: show the field on create, with no expression or policy that hides or locks it, and make it Required or RequiredOn(schema.OperationCreate), give it a Default, set it with a Hidden field's FillOnCreateFunc, or make the column a pointer or tag it db:",default"
```

### Initial value [#default]

`Default` sets a fixed Create value, which a create also writes when its request leaves a writable field out. Edit uses the stored value. A value that isn't of the column's type stops the boot.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/17]{meta='title="admin/products.go"'}

[`Select.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works out the Create value for the request, whose user `auth.User` reads from the context. Its `V` is the column's type, or the type that a nullable column points to, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both. An error that the function returns fails the request.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/18]{meta='title="admin/orders.go"'}

[`DateTimePicker.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.DefaultFunc)

## Hide and disable

A field that its operation hides, a disabled field and a read-only field skip validation and the write. Edit keeps their stored values. A Create default doesn't supply an excluded field, so use a model default, a resource hook or a value that the server assigns where the record needs one. Values that depend on access belong behind policy abilities, not expressions over the form's values.

### Excluded operation [#hidden_on]

`HiddenOn` leaves the field out on the Create, Edit or View operations given. The server leaves that operation's hidden field out of validation and the write.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/19]{meta='title="admin/orders.go"'}

[`DateTimePicker.HiddenOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#DateTimePicker.HiddenOn)

### Included operations [#visible_on]

`VisibleOn` limits the field to the operations given. Each call adds to the operations of the earlier ones.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/20]{meta='title="admin/orders.go"'}

[`TextInput.VisibleOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.VisibleOn)

### Disabled control [#disabled]

`Disabled` shows the field as inactive and leaves it out of validation and the write. A Create default still shows in it.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/21]{meta='title="admin/products.go"'}

[`TextInput.Disabled` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Disabled)

### Operation-specific disabling [#disabled_on]

`DisabledOn` disables the field on the operations given, and leaves it out of their validation and write.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/22]{meta='title="admin/orders.go"'}

[`Select.DisabledOn` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Select.DisabledOn)

### Read-only value [#read_only]

`ReadOnly` shows the value without accepting changes. The server leaves it out of validation and the write, a forged submit included.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/23]{meta='title="admin/orders.go"'}

[`TextInput.ReadOnly` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ReadOnly)

## Focus

Choose the first focus only when it helps the user's first task. Errors later move the focus to the first invalid control.

### Initial focus [#autofocus]

`Autofocus` asks for focus when the page opens. The first visible field that asks receives it.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/24]{meta='title="admin/products.go"'}

[`TextInput.Autofocus` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.Autofocus)

## Place in the grid

Fields take their places in their parent's grid. A fixed placement applies at every size, and a `schema.Responsive` value follows the container's width, as `schema.NewResponsive(1).From(schema.ContainerSizeXL, 2)` does. [Grid, Flex and container sizes](../layouts/grid-and-flex.md) covers the parent's columns.

### Grid span [#column_span]

`ColumnSpan` spans a fixed number of the parent grid's columns, and `ResponsiveColumnSpan` a number by container size.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/25]{meta='title="admin/orders.go"'}

[`TextInput.ColumnSpan` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnSpan)

### Full grid row [#column_span_full]

`ColumnSpanFull` spans every column of the parent grid at every container size.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/26]{meta='title="admin/orders.go"'}

[`Textarea.ColumnSpanFull` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.ColumnSpanFull)

### Starting grid column [#column_start]

`ColumnStart` starts the field at a column, counted from one, by container size if you like. Set a span that leaves room for the other fields.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/27]{meta='title="admin/orders.go"'}

[`TextInput.ColumnStart` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnStart)

### Visual grid order [#column_order]

`ColumnOrder` places negative orders before the unordered components and positive orders after them. The keyboard and screen readers still follow the order of the declarations.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/28]{meta='title="admin/orders.go"'}

[`TextInput.ColumnOrder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.ColumnOrder)

## Actions beside a field

Form actions work on the unsaved values. A text input can also place actions inside its box with `PrefixAction` and `SuffixAction`, while other controls place them beside the hint. [Form actions](form-actions.md) covers each kind.

### Server action beside the hint [#hint_action]

`HintAction` with an `action.NewFormAction` places a form action beside the label row's hint. Its type's `Handle` changes the unsaved form state through `*form.State`, and its `Authorize` runs on the server, with a `nil` record on Create.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/29]{meta='title="admin/orders.go"'}

[`TextInput.HintAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#TextInput.HintAction)

### Browser action beside the hint [#hint_client_action]

`HintAction` with a client action, such as `action.NewSetClientAction` or `action.NewCopyClientAction`, fills a slug or copies a value in the browser. The save still validates the values that it sets.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/30]{meta='title="admin/products.go"'}

[`action.NewSetClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#NewSetClientAction)

## The panel's form defaults

The panel's `FormDefaults` sets the defaults of every form in it. Text is trimmed and time pickers show seconds unless you change them. `halogen.NewFormDefaults()` with `WithoutTrim()`, `WithoutSeconds()` and `LiveValidation()` changes those defaults. A field's own setter wins, and a resource that two panels share takes each one's defaults.

::include[../../../go/examples/shop/docs/forms/field-basics/admin/panel.go#forms/field-basics/31]{meta='title="admin/panel.go"'}

## Testing

Submit an accepted value and a refused one, then read the record again to check what it stored. This test posts a product without its SKU as JSON, and asserts the `422` and the field's error with `AssertUnprocessable` and `AssertInvalid`:

::include[../../../go/examples/shop/docs/forms/field-basics/tests/products_test.go#forms/field-basics/32]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- Testing: [Test forms](../testing/forms.md)
