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

Use `form.NewRadio` for a short list where the user compares options without opening a menu.

## Usage

Shop shows delivery times below the names of the shipping methods.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/1]{meta='title="admin/orders.go"'}

**Binds to** one scalar value, including a nullable field. Use [CheckboxList](checkbox-list.md) for several values.

**Checked at boot:** one source of options, and a column that holds one value. `Boolean` on `&o.Status` stops the boot with `the status radio chooses Yes or No, which needs a bool column and no options`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | [`Options`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Options) | `...schema.SelectOption` | List values and labels. |
| [Enum choices](#enum_options) | [`EnumOptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.EnumOptions) | `...E` | Read labels from typed values. |
| [Boolean choices](#boolean) | [`Boolean`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Boolean) | None | Offer Yes and No. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Default) | A value of the column's type | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DefaultFunc) | `func(context.Context) (V, error)` | Choose a value for the request. |
| [Option descriptions](#descriptions) | [`Descriptions`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Descriptions) | `map[string]string` | Explain each choice. |
| [Unavailable choices](#disabled_options_with) | [`DisabledOptionsFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DisabledOptionsFunc) | `func(string) bool` | Keep an unavailable choice visible and refuse it. |
| [Choices in a row](#inline) | [`Inline`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Inline) | None | Place labels side by side. |
| [Option columns](#columns) | [`Columns`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Columns), [`ResponsiveColumns`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.ResponsiveColumns) | `int`, or `schema.Responsive[int]` | Fit choices into columns. |
| [Column filling order](#grid_direction) | [`GridDirection`](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.GridDirection) | `schema.GridDirection` | Set the reading order. |

[Field basics](field-basics.md) covers the group's label, access and placement, and [Validation rules](validation-rules.md) the messages of a refused choice.

## Options and values

Labels tell the user what to choose. The server checks the value behind each label against the available choices.

### Declared choices [#options-1]

`Options` takes choices built with `form.Option`, in display order. Values must be distinct and fit the column. Repeating Express stops the boot with `the shipping_method field has two options with the value "express"`.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/3]{meta='title="admin/orders.go"'}

### Enum choices [#enum_options]

`EnumOptions` takes the values in the order you want to show them, each a `form.Labeled`. The value `"express"` stays the same when its label changes.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/4]{meta='title="admin/orders.go"'}

### Boolean choices [#boolean]

`Boolean` offers the panel's localized Yes and No for a `bool` column, with no options list.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/5]{meta='title="admin/orders.go"'}

### Initial value [#default]

`Default(models.ShippingMethodStandard)` selects Standard on Create and supplies it when a create leaves a writable field out. Edit uses the stored choice.

### Initial value from the user [#default_with]

Shop starts counter staff on Pickup and admins on Standard. `DefaultFunc` returns the column's type, and a field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/6]{meta='title="admin/orders.go"'}

## Describing and disabling options

The value as text keys each description and is the argument of the availability check.

### Option descriptions [#descriptions]

Show the carrier's promise below each shipping method. A key that matches no option stops the boot.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/7]{meta='title="admin/orders.go"'}

### Unavailable choices [#disabled_options_with]

While the counter is closed, return `true` for pickup. The server also refuses that value on a direct submission.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/8]{meta='title="admin/orders.go"'}

## Layout

A row suits short labels. Columns leave more room for descriptions.

### Choices in a row [#inline]

`Inline` puts short names in a row that wraps as the form narrows.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/9]{meta='title="admin/orders.go"'}

### Option columns [#columns]

`Columns` allows at least 14rem per column. `ResponsiveColumns` sets explicit [container thresholds](../layouts/grid-and-flex.md#container-sizes).

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/10]{meta='title="admin/orders.go"'}

### Column filling order [#grid_direction]

`schema.GridDirectionRow` fills a row before moving down. `schema.GridDirectionColumn` fills a column before moving across.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/11]{meta='title="admin/orders.go"'}

## Testing

Try a shipping method that the shop doesn't offer. After that fails, save Express and read the stored method. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/radio/tests/orders_test.go#forms/radio/12]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
