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

**Checked at boot:** one value and its options.

- A list column stops the boot with a problem that ends `holds a list: use a CheckboxList`.
- A radio needs `Options`, `EnumOptions` or `Boolean`.
- `Boolean` needs a `bool` column and no options. On `&o.Status` it stops the boot with `the status radio chooses Yes or No, which needs a bool column and no options`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `Options` | `...schema.SelectOption`, from `form.Option` | Offers the options in the order given. |
| [Enum choices](#enum_options) | `EnumOptions` | Values of a type with a `Label` method | Offers each value, labelled by its `Label` method. |
| [Boolean choices](#boolean) | `Boolean` | None | Offers **Yes** and **No** on a `bool` column. |
| [Initial value](#default) | `Default` | A value of the column's type | Starts the create page with that option chosen. |
| [Initial value from the user](#default_with) | `DefaultFunc` | `func(ctx context.Context) (V, error)` | Works the chosen option out for the request. |
| [Option descriptions](#descriptions) | `Descriptions` | `map[string]string` | Puts a line of text under the labels of those options. |
| [Unavailable choices](#disabled_options_with) | `DisabledOptionsFunc` | `func(value string) bool` | Shows matching options disabled and refuses them. |
| [Choices in a row](#inline) | `Inline` | None | Lays the options out side by side. |
| [Option columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Lays the options out in columns. |
| [Column filling order](#grid_direction) | `GridDirection` | `schema.GridDirection` | Fills the columns across or down. |

[Field basics](field-basics.md) covers the setters that every field shares, such as `Label`, `HelperText` and `Required`. [Validation rules](validation-rules.md#lists-and-choices) lists the messages of a refused choice.

## Options and values

`Options` and `EnumOptions` each add to the list of options. An option's label is what the user reads, and its value is the text that the column decodes. The server refuses a value outside the options.

### Declared choices [#options-1]

`Options` takes options from `form.Option(value, label)`, shown in the order given. To offer delivery alone, list Standard and Express with their prices.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/3]{meta='title="admin/orders.go"'}

Two options with one value stop the boot, as `the shipping_method field has two options with the value "express"` does, and so does a value that the column can't hold.

[`Radio.Options` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Options)

### Enum choices [#enum_options]

`EnumOptions` offers the values it takes, in their order, each labelled by its `Label` method, as `form.Labeled` describes. An option's value is the value's text, as `fmt.Sprint` writes it, such as `express`, which stays the same when its label changes.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/4]{meta='title="admin/orders.go"'}

[`Radio.EnumOptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.EnumOptions)

### Boolean choices [#boolean]

`Boolean` offers **Yes** and **No** on a `bool` column, read from the catalog's `values.true` and `values.false` in the request's locale. This gift wrap choice shows both in a row.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/5]{meta='title="admin/orders.go"'}

[`Radio.Boolean` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Boolean)

### Initial value [#default]

`Default` chooses an option on the create page, and a create that leaves the field out writes it. The edit page shows the stored choice. The [usage](#usage) sample starts at `models.ShippingMethodStandard`. A value that isn't of the column's type stops the boot.

[`Radio.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Default)

### Initial value from the user [#default_with]

`DefaultFunc` works the create page's choice out for each request, whose user `auth.User[models.User](ctx)` reads. An admin starts with Standard, and the staff who take orders at the counter start with Pickup. Its `V` must be the column's type, or the boot stops. A field takes a `Default` or a `DefaultFunc`, not both.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/6]{meta='title="admin/orders.go"'}

[`Radio.DefaultFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DefaultFunc)

## Describing and disabling options

A description helps the user choose. A disabled option stays in sight, and the server refuses it.

### Option descriptions [#descriptions]

`Descriptions` puts a line of text under the label of the option of each of its keys. Shop builds the map from each method's `Description`. A key that is no option's value stops the boot with `the shipping_method field's description for "drone" matches none of its options`.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/7]{meta='title="admin/orders.go"'}

[`Radio.Descriptions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Descriptions)

### Unavailable choices [#disabled_options_with]

`DisabledOptionsFunc` receives each option's value as text, `"true"` and `"false"` for a boolean radio, and disables the options it reports. This order field disables pickup while the counter is closed, and the server refuses that value too.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/8]{meta='title="admin/orders.go"'}

[`Radio.DisabledOptionsFunc` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.DisabledOptionsFunc)

## Layout

The options stack by default. A row suits short labels, and columns leave room for descriptions.

### Choices in a row [#inline]

`Inline` puts the shipping methods beside each other, and they wrap as the form narrows. A row ignores the columns.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/9]{meta='title="admin/orders.go"'}

[`Radio.Inline` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Inline)

### Option columns [#columns]

`Columns` lays the options out in as many of its columns as the container fits at 14rem each. `ResponsiveColumns` takes a `schema.Responsive[int]`, whose counts hold from each [container size](../layouts/grid-and-flex.md#container-sizes) up. The five order statuses below take two columns.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/10]{meta='title="admin/orders.go"'}

[`Radio.Columns` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.Columns)

### Column filling order [#grid_direction]

The options fill the columns across, row by row. `GridDirection` with `schema.GridDirectionColumn` fills the first column before the second.

::include[../../../go/examples/shop/docs/forms/radio/admin/orders.go#forms/radio/11]{meta='title="admin/orders.go"'}

[`Radio.GridDirection` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Radio.GridDirection)

## Testing

This test saves an order as a staff member with `"drone"`, a shipping method that the shop doesn't offer, and checks the `422` and the error on `shipping_method`. It then saves Express and reads the stored method. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/radio/tests/orders_test.go#forms/radio/12]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Reference: [CheckboxList](checkbox-list.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
