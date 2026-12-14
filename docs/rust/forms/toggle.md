---
title: Toggle
description: Toggle writes a boolean through an on/off switch.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Toggle
---

`Toggle` lets the user switch a boolean value on or off.

## Usage

`ProductResource` places the switch after the category tree. Its helper text tells users that featured products appear on the store's home page.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form with its name, slug, SKU, price and category, and the Featured toggle switched on under its helper text."'}

**Binds to:** a `bool` value.

**Compiles only on:** columns implementing `Boolean`. For a choice that also allows an empty value, consider a [select](select.md).

<details>
<summary>Compiler rejection</summary>

```text
error[E0277]: a boolean component can't show a column of type `String`
   --> src/admin/resources/products.rs:6:21
    |
  6 |         Toggle::new(Product::name),
    |         ----------- ^^^^^^^^^^^^^ this column isn't `bool`
    |         |
    |         required by a bound introduced by this call
    |
    = help: the trait `halogen::Boolean` is not implemented for `String`
    = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Initial value](#default) | `default` | `bool` | Set the starting position. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Choose a position for this user. |
| [Active icon](#on_icon) | `on_icon` | `Icon` | Draw the on icon. |
| [Inactive icon](#off_icon) | `off_icon` | `Icon` | Draw the off icon. |
| [Active color](#on_color) | `on_color` | `Color` | Colour the on state. |
| [Inactive color](#off_color) | `off_color` | `Color` | Colour the off state. |
| [Label above the switch](#without_inline) | `without_inline` | None | Stack the label and switch. |
| [Required agreement](#accepted) | `accepted` | None | Require on. |
| [Required refusal](#declined) | `declined` | None | Require off. |

[Field basics](field-basics.md) covers shared options. [Validation rules](validation-rules.md) lists the errors.

## Values

Create starts off and writes `false` for an omitted writable switch unless you supply a default. Edit reads the stored flag.

### Initial value [#default]

Replace the featured toggle with this declaration to start every product on the home page.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/3]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default)

### Initial value from the user [#default_with]

Import `User` from `crate::models`. This callback starts the switch on for admins only.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/4]{meta='title="src/admin/resources/products.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default_with)

## Look

Set the two appearances independently. The form still submits a boolean.

### Active icon [#on_icon]

`Toggle::on_icon` draws an icon inside the active switch. Import `Icon` from `halogen`.

[`on_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon)

### Inactive icon [#off_icon]

Pair `Icon::Star` with `Icon::StarOff` so the symbol changes when the user turns **Featured** off.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/5]{meta='preview="A Featured toggle switched on with a star icon in its thumb, for the Aria Wireless Headphones."'}

[`off_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_icon)

### Active color [#on_color]

`on_color` replaces the active switch's `Color::Primary`. Import `halogen::Color` for the colour choices.

[`on_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color)

### Inactive color [#off_color]

The inactive colour defaults to `Color::Gray`. This pair uses success for on and danger for off.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/6]{meta='preview="A Featured toggle switched on in green, for the Aria Wireless Headphones."'}

[`off_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_color)

### Label above the switch [#without_inline]

By default the label sits beside the switch. This `Form<Product>` puts it above **Featured**.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/7]{meta='preview="A Featured label above a switch that is on."'}

[`without_inline` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.without_inline)

## Rules

Choose one rule. Applying both stops boot.

### Required agreement [#accepted]

`accepted` marks the field required and accepts only `true` on save.

[`accepted` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted)

### Required refusal [#declined]

`declined` requires `false`, including on a direct submission.

[`declined` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined)

## Testing

The [test](../testing/forms.md) updates a product by slug as an admin. After the redirect, it reloads by ID and checks that `featured` is true.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/toggle.rs#forms/toggle/8]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
