---
title: Radio
description: Show every shipping method and let the user choose one.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Radio
---

Use `form.NewRadio` for a short list where the user needs to compare options without opening a menu.

## Usage

Shop shows delivery times below the names of the shipping methods.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/1]{meta='title="admin/orders.go"'}

**Binds to** one scalar value, including a nullable field. Use [CheckboxList](checkbox-list.md) for several values.

**Checked at boot** calling `Boolean` on `&o.Status` produces `the status radio chooses Yes or No, which needs a bool column and no options`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | [`Options`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Options) | `...schema.SelectOption` | List values and labels. |
| [Enum choices](#enum_options) | [`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.EnumOptions) | `...E` | Read labels from typed values. |
| [Boolean choices](#boolean) | [`Boolean`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Boolean) | none | Offer Yes and No. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Default) | `any` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DefaultFunc) | `func(context.Context) (models.ShippingMethod, error)` | Choose a value for this request. |
| [Option descriptions](#descriptions) | [`Descriptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Descriptions) | `map[string]string` | Explain each choice. |
| [Unavailable choices](#disabled_options_with) | [`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DisabledOptionsFunc) | `func(string) bool` | Keep an unavailable method visible. |
| [Choices in a row](#inline) | [`Inline`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Inline) | none | Place labels side by side. |
| [Option columns](#columns) | [`Columns`, `ResponsiveColumns`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Columns) | `int or schema.Responsive[int]` | Fit choices into columns. |
| [Column filling order](#grid_direction) | [`GridDirection`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.GridDirection) | `schema.GridDirection` | Set the reading order. |

See [Field basics](field-basics.md) for labels, access and placement.

## Options and values

Labels tell the user what to choose. The server checks the corresponding value against the available choices.

### Declared choices [#options-1]

Build the choices with `form.Option` in display order. Values must be distinct and fit the column. Repeating Express gives `the shipping_method field has two options with the value "express"`.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/3]{meta='title="admin/orders.go"'}

### Enum choices [#enum_options]

Pass the values in the order you want to show them. Each implements `form.Labeled`. The value `"express"` stays the same when its label changes.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/4]{meta='title="admin/orders.go"'}

### Boolean choices [#boolean]

For `bool` use the panel's localized answers. Leave out the options list.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/5]{meta='title="admin/orders.go"'}

### Initial value [#default]

`Default(models.ShippingMethodStandard)` selects Standard on Create and supplies it when a writable value is omitted. Edit uses the stored choice.

### Initial value from the user [#default_with]

Shop starts counter staff on Pickup and admins on Standard. Return the column's type from the callback.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/6]{meta='title="admin/orders.go"'}

## Describing and disabling options

Use the serialized value as the key for each description and as the argument to the availability check.

### Option descriptions [#descriptions]

Show the promise the carrier makes below the shipping method. A key that matches no option fails registration.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/7]{meta='title="admin/orders.go"'}

### Unavailable choices [#disabled_options_with]

While the counter is closed, return `true` for pickup. The server also rejects that value on a direct submission.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/8]{meta='title="admin/orders.go"'}

## Layout

Choose a row for short labels. Columns leave more room for descriptions.

### Choices in a row [#inline]

Short names fit in a row that wraps as the form narrows.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/9]{meta='title="admin/orders.go"'}

### Option columns [#columns]

Numeric counts allow at least 14rem per column. Use `ResponsiveColumns` to set explicit [container thresholds](../layouts/grid-and-flex.md#container-sizes).

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/10]{meta='title="admin/orders.go"'}

### Column filling order [#grid_direction]

`schema.GridDirectionRow` fills a row before moving down. `schema.GridDirectionColumn` fills a column before moving across.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/11]{meta='title="admin/orders.go"'}

## Testing

Try a shipping method the shop doesn't offer. After that fails, save Express and read the stored method.

::include[../../../go/examples/shop/docs/forms/radio/tests/orders_test.go#forms/radio/12]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Control who sees and changes a field](field-authorization.md)
- Testing: [Test forms](../testing/forms.md)
