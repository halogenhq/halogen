---
title: ToggleButtons
description: Offer one or several choices as buttons, with colors for the chosen ones, icons, tooltips and a joined or grid layout.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: ToggleButtons
---

`form.NewToggleButtons` shows each choice of a field as a button, and marks the chosen ones.

## Usage

The products resource ends its form with the product's status as joined buttons, which start on Draft. `EnumOptions` takes the statuses, and two maps give each its color and icon.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/1]{meta='title="admin/products.go"'}

**Binds to:** a column of one value, a slice or a JSON list, nullable or not.

**Checked at boot:** a source of options, and a column that holds what the buttons choose. `Multiple` on the product's status stops the boot with `the status toggle buttons choose several options, which needs a list column, such as a db.JSON[[]string]`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | [`Options`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Options), [`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.EnumOptions) | `...form.SelectOption`, or `...E` | Adds choices, in order. |
| [Boolean choices](#boolean) | [`Boolean`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Boolean) | Nothing | Offers Yes and No. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Default) | A value of the column | Starts a create on a choice. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DefaultFunc) | `func(ctx context.Context) (V, error)` | Starts a create on the request's choice. |
| [Multiple selection](#multiple) | [`Multiple`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Multiple) | Nothing | States that the user chooses several. |
| [Selected colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Colors) | `map[string]schema.Color` | Colors the chosen buttons. |
| [Option icons](#icons) | [`Icons`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Icons) | `map[string]schema.Icon` | Marks each choice with an icon. |
| [Button descriptions](#tooltips) | [`Tooltips`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Tooltips) | `map[string]string` | Explains a choice on hover and focus. |
| [Icon-only buttons](#hidden_button_labels) | [`HiddenButtonLabels`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.HiddenButtonLabels) | Nothing | Shows the icons alone. |
| [Unavailable choices](#disabled_options_with) | [`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DisabledOptionsFunc) | `func(value string) bool` | Shows some choices and refuses them. |
| [Joined buttons](#grouped) | [`Grouped`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Grouped) | Nothing | Joins the buttons into one control. |
| [Option columns](#columns) | [`Columns`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Columns), [`ResponsiveColumns`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.ResponsiveColumns) | `int`, or `schema.Responsive[int]` | Lays the choices out in columns. |
| [Column filling order](#grid_direction) | [`GridDirection`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.GridDirection) | `schema.GridDirection` | Fills the columns across or down. |
| [Button size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Size) | `schema.ActionSize` | Sizes the buttons. |
| [Full-width choices](#full_width) | [`FullWidth`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.FullWidth) | Nothing | Stretches the buttons across the field. |

[Field basics](field-basics.md) covers the label, access and placement that every field shares, and [Validation rules](validation-rules.md) the message of a refused choice.

## Options and values

The buttons' choices come from `Options` and `EnumOptions`, each call adding to the list, or from `Boolean` alone. Each value fits the column's type, or its items' type on a list column, and each button sends its value when chosen. The server accepts only the values of the options, less the disabled ones.

Buttons that name no source of options stop the boot with `the status toggle buttons name no source of options: call Options, EnumOptions or Boolean`.

### Declared choices [#options-1]

`Options` takes `form.Option(value, label)` choices, whose label is words or a catalog's label. `EnumOptions` takes values of a type that implements `form.Labeled`, each labelled by its `Label` method. Both add after the options of an earlier call. Here each order status gets a button, in order.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/3]{meta='title="admin/products.go"'}

A value that two options share and a value that the column can't hold, such as text on a number column, each stop the boot.

### Boolean choices [#boolean]

`Boolean` offers `true` and `false` on a `bool` or `*bool` field, labelled from the catalog's `values.true` and `values.false`, **Yes** and **No** in English. It takes no options, and the boot refuses it beside `Options` or on a field of another type. For other labels, pass `Options(form.Option("true", "Open"), form.Option("false", "Closed"))`.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/4]{meta='title="admin/products.go"'}

### Initial value [#default]

`Default` starts the Create page on a choice, `models.ProductStatusDraft` in the product's form, and a create writes it when the request leaves the field out. On a list column it takes a list. The Edit page shows the record's value. A default that the column can't take stops the boot, and so does one that no button holds or whose button is disabled.

### Initial value from the user [#default_with]

`DefaultFunc` returns the value for the request on `ctx`, such as one that the user's settings give, which a create also writes when the request leaves the field out. A create checks the value against the options. The boot checks that its type is one that the column takes, and refuses a field with both `Default` and `DefaultFunc`.

### Multiple selection [#multiple]

On a list column, such as `*db.JSON[[]models.Newsletter]`, the buttons choose several values, here each subscription with its icon. Toggle buttons on a list column always choose several. `Multiple` states it where the form is read, and the boot refuses it on a column of one value.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/5]{meta='title="admin/products.go"'}

## Look

`Colors`, `Icons` and `Tooltips` are maps keyed by the options' values, and each call replaces its map. A key that no option holds stops the boot, as `the status field's icon for "retired" matches none of its options`.

### Selected colors [#colors]

`Colors` colors each chosen button by its status: gray for Draft, success for Active and warning for Archived. A choice without a color of its own is primary.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/6]{meta='title="admin/products.go"'}

### Option icons [#icons]

`Icons` gives each status its icon: a pencil, a circle with a check and an archive box.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/7]{meta='title="admin/products.go"'}

### Button descriptions [#tooltips]

`Tooltips` explains each button on hover and on keyboard focus, without changing the choice. A tooltip is words, which no catalog translates. Write text that tells the choices apart without their color.

### Icon-only buttons [#hidden_button_labels]

`HiddenButtonLabels` shows each button's icon alone, which its tooltip explains, and a screen reader still reads its label. Here `models.NewsletterDescriptions` gives the tooltips. An option without an icon or a tooltip stops the boot with `the option "offers" of the newsletters toggle buttons hides its label, so it needs an icon and a tooltip: set both with Icons and Tooltips`.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/8]{meta='title="admin/products.go"'}

### Unavailable choices [#disabled_options_with]

The carrier's tracking marks an order delivered, so **Delivered** stays in sight and no one on the team can press it. The function receives each option's value as text, and the server refuses a request that sends a disabled value.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/9]{meta='title="admin/products.go"'}

## Layout

The buttons sit in a row that wraps, unless these options join them or lay them out in a grid.

### Joined buttons [#grouped]

`Grouped` joins the product's statuses into one segmented control. It suits a few short choices.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/10]{meta='title="admin/products.go"'}

### Option columns [#columns]

The order's statuses sit in up to two columns. `Columns` shows as many of them as the container fits at 14rem each, and `ResponsiveColumns` sets the count for each [container size](../layouts/grid-and-flex.md#container-sizes).

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/11]{meta='title="admin/products.go"'}

### Column filling order [#grid_direction]

The columns fill across, row by row, unless `schema.GridDirectionColumn` fills each column down first.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/12]{meta='title="admin/products.go"'}

### Button size [#size]

The buttons are `schema.ActionSizeMD`, as a form's other controls are, and `schema.ActionSizeXS`, `schema.ActionSizeSM` or `schema.ActionSizeLG` change them. This product field has large buttons across the whole field, which suit a touch screen.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/13]{meta='title="admin/products.go"'}

### Full-width choices [#full_width]

`FullWidth` stretches the product's statuses across the field, at their own size.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/14]{meta='title="admin/products.go"'}

## Testing

This [test](../testing/forms.md) submits the status `processing` as a member of staff, checks the redirect to the Edit page, and reads the order again to see its status.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/tests/orders_test.go#forms/toggle-buttons/15]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
