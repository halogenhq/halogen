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

Use `form.NewToggleButtons` to let a user change status in one click or choose several newsletters.

## Usage

Shop joins the product states into a single control. Color and icon identify the current state.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/1]{meta='title="admin/products.go"'}

**Binds to** scalar fields, slices and JSON lists, including nullable columns.

**Checked at boot** using `Multiple` on the product status gives `the status toggle buttons choose several options, which needs a list column, such as a db.JSON[[]string]`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | [`Options`, `EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Options) | `...schema.SelectOption or ...E` | Supply ordered choices. |
| [Boolean choices](#boolean) | [`Boolean`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Boolean) | none | Offer Yes and No. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Default) | `any` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for this request. |
| [Multiple selection](#multiple) | [`Multiple`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Multiple) | none | Choose several values. |
| [Selected colors](#colors) | [`Colors`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Colors) | `map[string]schema.Color` | Style selected buttons. |
| [Option icons](#icons) | [`Icons`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Icons) | `map[string]schema.Icon` | Identify choices visually. |
| [Button descriptions](#tooltips) | [`Tooltips`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Tooltips) | `map[string]string` | Explain choices on hover and focus. |
| [Icon-only buttons](#hidden_button_labels) | [`HiddenButtonLabels`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.HiddenButtonLabels) | none | Show icons alone. |
| [Unavailable choices](#disabled_options_with) | [`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.DisabledOptionsFunc) | `func(string) bool` | Prevent a choice. |
| [Joined buttons](#grouped) | [`Grouped`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Grouped) | none | Join adjacent buttons. |
| [Option columns](#columns) | [`Columns`, `ResponsiveColumns`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Columns) | `int or schema.Responsive[int]` | Fit choices into columns. |
| [Column filling order](#grid_direction) | [`GridDirection`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.GridDirection) | `schema.GridDirection` | Set the reading order. |
| [Button size](#size) | [`Size`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.Size) | `schema.ActionSize` | Choose a button size. |
| [Full-width choices](#full_width) | [`FullWidth`](https://pkg.go.dev/halogenhq.dev/halogen/form#ToggleButtons.FullWidth) | none | Fill the available width. |

See [Field basics](field-basics.md) for labels, access and placement.

## Options and values

Choose values that match the column or the items in its list. Each button sends its value when selected.

### Declared choices [#options-1]

Use `Options` with `form.Option` pairs or `EnumOptions` with values that implement `form.Labeled`. The panel checks for duplicate values and values the column can't hold.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/3]{meta='title="admin/products.go"'}

### Boolean choices [#boolean]

A boolean column uses the request's translated labels. Leave off the explicit options.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/4]{meta='title="admin/products.go"'}

### Initial value [#default]

Shop selects `models.ProductStatusDraft` on Create. The same value fills an omitted writable field. Edit uses the record's status.

### Initial value from the user [#default_with]

Read the user from the context and return an allowed value of the column's type. Use one default per field.

### Multiple selection [#multiple]

Bind to a list such as `*db.JSON[[]models.Newsletter]`. A customer can subscribe to both offers and stock alerts.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/5]{meta='title="admin/products.go"'}

## Look

Key each map by the option's stored value. Unknown keys stop registration.

### Selected colors [#colors]

Use the product's semantic status colors. Choices without an override use the primary color.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/6]{meta='title="admin/products.go"'}

### Option icons [#icons]

Pair a pencil with Draft and an archive box with Archived. Keep the labels when the meaning could be ambiguous.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/7]{meta='title="admin/products.go"'}

### Button descriptions [#tooltips]

Give each button a short description. A user can read it without changing the selection.

### Icon-only buttons [#hidden_button_labels]

Provide both maps for every option. Labels remain available to assistive technology. An incomplete map can stop boot with `the option "offers" of the newsletters toggle buttons hides its label, so it needs an icon and a tooltip: set both with Icons and Tooltips`.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/8]{meta='title="admin/products.go"'}

### Unavailable choices [#disabled_options_with]

Shop leaves Delivered to the carrier. Disabled choices stay visible and fail validation if submitted.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/9]{meta='title="admin/products.go"'}

## Layout

Use a joined group for short, mutually exclusive choices and a grid for a longer list.

### Joined buttons [#grouped]

Use one segmented control for the three catalog states.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/10]{meta='title="admin/products.go"'}

### Option columns [#columns]

Numeric counts allow at least 14rem per column. Use `ResponsiveColumns` to set explicit [container thresholds](../layouts/grid-and-flex.md#container-sizes).

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/11]{meta='title="admin/products.go"'}

### Column filling order [#grid_direction]

`schema.GridDirectionRow` fills a row before moving down. `schema.GridDirectionColumn` fills a column before moving across.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/12]{meta='title="admin/products.go"'}

### Button size [#size]

Choose `schema.ActionSizeXS`, `schema.ActionSizeSM`, `schema.ActionSizeMD` (the default) or `schema.ActionSizeLG`. Use large buttons for a touch screen.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/13]{meta='title="admin/products.go"'}

### Full-width choices [#full_width]

Let the buttons share the space in the form column.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/admin/products.go#forms/toggle-buttons/14]{meta='title="admin/products.go"'}

## Testing

Move an order into processing and check the record after the redirect.

::include[../../../go/examples/shop/docs/forms/toggle-buttons/tests/orders_test.go#forms/toggle-buttons/15]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
- Testing: [Test forms](../testing/forms.md)
