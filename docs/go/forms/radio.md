---
title: Radio
description: Radio shows every option of a single choice as a radio button, with descriptions, disabled options and a row or columns layout.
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

`Radio` is a field that shows every option at once and lets the user choose one.

## Usage

`form.NewRadio` takes a pointer to a field of the probe that the resource's form function receives. In the orders resource, the shipping method starts at `models.ShippingMethodStandard` on the create page. `EnumOptions` lists the methods, and `Descriptions` puts each one's delivery time below its label.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/1]{meta='title="admin/orders.go"'}

**Binds to:** a field of text, a number, a type defined over one or a `bool`, or a pointer to one for a nullable column. For several values, use a [`CheckboxList`](checkbox-list.md).

**Checked at boot:** one value and a source of its options.

- A list field stops the boot with a problem that ends `holds a list: use a CheckboxList`.
- A radio needs `Options`, `EnumOptions` or `Boolean`.
- `Boolean` needs a `bool` field and no options. On `&o.Status` it stops the boot with `the status radio chooses Yes or No, which needs a bool column and no options`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `Options` | `form.SelectOption` values from `form.Option` | Adds options in the order given. |
| [Enum choices](#enum_options) | `EnumOptions` | Values of a type with a `Label` method | Adds each value, labelled by its `Label` method. |
| [Boolean choices](#boolean) | `Boolean` | Nothing | Offers **Yes** and **No** on a `bool` field. |
| [Default](#default) | `Default` | A value of the column | Starts the create page with that option chosen. |
| [Default for the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the chosen option out for the request. |
| [Option descriptions](#descriptions) | `Descriptions` | A map of words or catalog labels, by value | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Shows matching options disabled and refuses them. |
| [Choices in a row](#inline) | `Inline` | Nothing | Lays the options out side by side. |
| [Option columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or a `schema.Responsive[int]` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `GridDirection` | `schema.GridDirection` | Fills the columns across or down. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `Required`. [Validation rules](validation-rules.md#lists-and-choices) lists the messages of a refused choice.

## Options and values

A radio's options come from `Options` and `EnumOptions`, which each add to the list, or from `Boolean` alone. An option's label is what the user reads, words or a [catalog's label](../../panels/languages.md#label-your-own-fields-from-a-catalog) in the request's locale. Its value is the text that the column decodes. The server refuses a value outside the options.

A radio that names no source of options has no value that a save could choose, so the boot stops. An `EnumOptions` call with no values boots, and a save then chooses no value.

```text
the shipping_method radio names no source of options: call Options, EnumOptions or Boolean
```

### Declared choices [#options-1]

`Options` takes options from `form.Option(value, label)`, shown in the order given, after the options of an earlier call. To offer delivery alone, list Standard and Express with their prices.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/3]{meta='title="admin/orders.go"'}

Two options with one value stop the boot, as `the shipping_method field has two options with the value "express"` does, and so does a value that the column can't hold.

[`Radio.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Options)

### Enum choices [#enum_options]

`EnumOptions` adds the values that it takes, in their order, each labelled by its `Label` method, as `form.Labeled` describes. An option's value is the value's text, as `fmt.Sprint` writes it, such as `express`, which stays the same when its label changes.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/4]{meta='title="admin/orders.go"'}

[`Radio.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.EnumOptions)

### Boolean choices [#boolean]

`Boolean` offers **Yes** and **No** on a `bool` field, the catalog's `values.true` and `values.false` in the request's locale. This gift wrap choice shows both in a row.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/5]{meta='title="admin/orders.go"'}

[`Radio.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Boolean)

### Default [#default]

`Default` chooses an option on the create page, and a create that leaves the field out writes it. The edit page shows the stored choice. The [usage](#usage) sample starts at `models.ShippingMethodStandard`. A value that isn't of the column's type stops the boot, and so does one that the radio doesn't offer or that it disables.

[`Radio.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Default)

### Default for the user [#default_with]

`DefaultFunc` works the create page's choice out for each request, whose user `auth.User[models.User](ctx)` reads, and a create that leaves the field out writes it too. An admin starts with Standard, and the staff who take orders at the counter start with Pickup.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/6]{meta='title="admin/orders.go"'}

The callback's `V` must be a type that the column takes, or the boot stops. A create checks the value that it returns against the options. A field takes a `Default` or a `DefaultFunc`, not both.

[`Radio.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DefaultFunc)

## Describing and disabling options

A description helps the user choose. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`Descriptions` puts a line of text under the label of the option of each of its keys. Shop builds the map from each method's `Description`. A key that is no option's value stops the boot with `the shipping_method field's description for "drone" matches none of its options`.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/7]{meta='title="admin/orders.go"'}

[`Radio.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Descriptions)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` takes each option's value as text, `"true"` and `"false"` for a boolean radio, and disables the options that it reports. This order field disables pickup while the counter is closed, and the server refuses that value too.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/8]{meta='title="admin/orders.go"'}

[`Radio.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DisabledOptionsFunc)

## Layout

The options stack by default. A row suits short labels, and columns leave room for descriptions.

### Choices in a row [#inline]

`Inline` puts the shipping methods beside each other, and they wrap as the form narrows. A row ignores the columns.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/9]{meta='title="admin/orders.go"'}

[`Radio.Inline` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Inline)

### Option columns [#columns]

`Columns` lays the options out in as many of its columns as the container fits at 14rem each. `ResponsiveColumns` takes a `schema.Responsive[int]`, whose counts hold from each [container size](../layouts/grid-and-flex.md#container-sizes) up, and below the first, the options stack. The five order statuses take two columns here.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/10]{meta='title="admin/orders.go"'}

[`Radio.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection` with `schema.GridDirectionColumn` fills the first column before the second.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/11]{meta='title="admin/orders.go"'}

[`Radio.GridDirection` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.GridDirection)

## Testing

This [test](../testing/forms.md) runs on Shop's registered orders resource, whose form has the shipping methods. As one of the staff, it saves an order with `"drone"`, a method that the shop doesn't offer, and checks the `422` and the error on `shipping_method`. It then saves Express and reads the stored method.

::include[../../../go/examples/shop/docs/forms/radio/tests/orders_test.go#forms/radio/12]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Reference: [CheckboxList](checkbox-list.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
