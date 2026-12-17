---
title: ToggleButtons
description: Offer single or multiple choices as buttons with selected colors, icons and tooltips.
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

Use `form.NewToggleButtons` to let a user change a status in one click or choose several newsletters.

## Usage

Shop joins the product states into a single control. Color and icon identify the current state.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/1]{meta='title="admin/products.go"'}

**Binds to** scalar fields, slices and JSON lists, including nullable columns.

**Checked at boot:** one source of options, and a column that holds what the buttons choose. `Multiple` on the product status stops the boot with `the status toggle buttons choose several options, which needs a list column, such as a db.JSON[[]string]`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | [`Options`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Options), [`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.EnumOptions) | `...form.SelectOption`, or `...E` | Supply ordered choices. |
| [Boolean choices](#boolean) | [`Boolean`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Boolean) | None | Offer Yes and No. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Default) | A value of the column's type | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for the request. |
| [Multiple selection](#multiple) | [`Multiple`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Multiple) | None | Choose several values. |
| [Selected colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Colors) | `map[string]schema.Color` | Color selected buttons. |
| [Option icons](#icons) | [`Icons`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Icons) | `map[string]schema.Icon` | Identify choices by icon. |
| [Button descriptions](#tooltips) | [`Tooltips`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Tooltips) | `map[string]string` | Explain choices on hover and focus. |
| [Icon-only buttons](#hidden_button_labels) | [`HiddenButtonLabels`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.HiddenButtonLabels) | None | Show icons alone. |
| [Unavailable choices](#disabled_options_with) | [`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DisabledOptionsFunc) | `func(string) bool` | Disable a choice and refuse it. |
| [Joined buttons](#grouped) | [`Grouped`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Grouped) | None | Join adjacent buttons. |
| [Option columns](#columns) | [`Columns`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Columns), [`ResponsiveColumns`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.ResponsiveColumns) | `int`, or `schema.Responsive[int]` | Fit choices into columns. |
| [Column filling order](#grid_direction) | [`GridDirection`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.GridDirection) | `schema.GridDirection` | Set the reading order. |
| [Button size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Size) | `schema.ActionSize` | Choose a button size. |
| [Full-width choices](#full_width) | [`FullWidth`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.FullWidth) | None | Fill the field's width. |

[Field basics](field-basics.md) covers labels, access and placement, and [Validation rules](validation-rules.md) the messages of a refused choice.

## Options and values

Choose values that match the column or the items of its list. Each button sends its value when selected.

### Declared choices [#options-1]

`Options` takes `form.Option` pairs, whose label is words or a catalog's label, and `EnumOptions` values that implement `form.Labeled`. The boot refuses duplicate values and values that the column can't hold.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/3]{meta='title="admin/products.go"'}

### Boolean choices [#boolean]

`Boolean` offers the request's translated Yes and No for a `bool` column, with no options list.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/4]{meta='title="admin/products.go"'}

### Initial value [#default]

Shop selects `models.ProductStatusDraft` on Create, and the same value fills a writable field that a create leaves out. Edit uses the record's status.

### Initial value from the user [#default_with]

`DefaultFunc` reads the user from the context and returns an allowed value of the column's type. A field with both `Default` and `DefaultFunc` stops the boot.

### Multiple selection [#multiple]

`Multiple` binds to a list such as `*db.JSON[[]models.Newsletter]`. A customer can subscribe to both offers and stock alerts.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/5]{meta='title="admin/products.go"'}

## Look

Each map is keyed by the option's stored value, and a key that matches no option stops the boot.

### Selected colors [#colors]

`Colors` gives the product's statuses their semantic colors. A choice without an override uses the primary color.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/6]{meta='title="admin/products.go"'}

### Option icons [#icons]

`Icons` pairs a pencil with Draft and an archive box with Archived. Keep the labels when an icon alone could be read two ways.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/7]{meta='title="admin/products.go"'}

### Button descriptions [#tooltips]

`Tooltips` gives each button a short description, which a user reads without changing the selection.

### Icon-only buttons [#hidden_button_labels]

`HiddenButtonLabels` needs an icon and a tooltip for every option, and assistive technology still reads the labels. An incomplete map stops the boot with `the option "offers" of the newsletters toggle buttons hides its label, so it needs an icon and a tooltip: set both with Icons and Tooltips`.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/8]{meta='title="admin/products.go"'}

### Unavailable choices [#disabled_options_with]

Shop leaves Delivered to the carrier. Disabled choices stay visible and fail validation when a request submits them.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/9]{meta='title="admin/products.go"'}

## Layout

A joined group suits short choices that exclude each other, and a grid a longer list.

### Joined buttons [#grouped]

`Grouped` makes one segmented control of the three catalog states.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/10]{meta='title="admin/products.go"'}

### Option columns [#columns]

`Columns` allows at least 14rem per column. `ResponsiveColumns` sets explicit [container thresholds](../layouts/grid-and-flex.md#container-sizes).

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/11]{meta='title="admin/products.go"'}

### Column filling order [#grid_direction]

`schema.GridDirectionRow` fills a row before moving down. `schema.GridDirectionColumn` fills a column before moving across.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/12]{meta='title="admin/products.go"'}

### Button size [#size]

`Size` takes `schema.ActionSizeXS`, `schema.ActionSizeSM`, `schema.ActionSizeMD`, the default, or `schema.ActionSizeLG`. Large buttons suit a touch screen.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/13]{meta='title="admin/products.go"'}

### Full-width choices [#full_width]

`FullWidth` lets the buttons share the width of the form column.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/14]{meta='title="admin/products.go"'}

## Testing

Move an order into processing and check the record after the redirect. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/tests/orders_test.go#forms/toggle-buttons/15]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
