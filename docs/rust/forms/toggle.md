---
title: Toggle
description: Edit a boolean with a switch, set its starting state and give each position a color and icon.
type: reference
related:
  - forms/checkbox
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Toggle
---

Use `Toggle` to switch a setting on or off. Shop uses **Featured** to decide which products appear on its home page.

## Usage

Place the switch after the [category tree](tree-selects.md) and explain where a featured product appears. On Edit, the switch shows the saved flag.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/1]{meta='title="src/admin/resources/products.rs" preview="The product form shows the Aria Wireless Headphones with Featured switched on."'}

**Binds to** a `bool` column or input member. The compiler requires `Boolean`. If the user also needs to leave the answer empty, use a [select](select.md).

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

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Initial value](#default) | [`default`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default) | `bool` | Choose the starting position on Create. |
| [Initial value from the user](#default_with) | [`default_with`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.default_with) | `Fn(&User) -> bool` | Choose the position for each user. |
| [Active icon](#on_icon) | [`on_icon`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_icon) | `Icon` | Show an icon when on. |
| [Inactive icon](#off_icon) | [`off_icon`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_icon) | `Icon` | Show an icon when off. |
| [Active color](#on_color) | [`on_color`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.on_color) | `Color` | Color the on state. |
| [Inactive color](#off_color) | [`off_color`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.off_color) | `Color` | Color the off state. |
| [Label above the switch](#without_inline) | [`without_inline`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.without_inline) | None | Stack the label and switch. |
| [Required agreement](#accepted) | [`accepted`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.accepted) | None | Require the on state. |
| [Required refusal](#declined) | [`declined`](https://docs.rs/halogen/latest/halogen/form/struct.Toggle.html#method.declined) | None | Require the off state. |

## Values

Create starts with `false` unless you provide a default. The server uses the default for an omitted writable field. An explicit `false` keeps the product off the home page.

### Initial value [#default]

Start **Featured** on when the team usually promotes products as it adds them. The preview uses the Create form, so the switch takes its value from `default(true)`.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/3]{meta='title="src/admin/resources/products.rs" preview="The Featured switch starts on when creating a product."'}

### Initial value from the user [#default_with]

To feature products by default only for admins, import `crate::models::User` and pass the signed-in user to the check. A default leaves the choice editable. Use [field access](../../users-and-access/authorization.md#field-authorization) to restrict changes.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/4]{meta='title="src/admin/resources/products.rs"'}

## Look

Icons, colors and label placement leave the submitted boolean unchanged.

### Active icon [#on_icon]

Import `halogen::Icon`. Use `Toggle::on_icon` to put a star in the thumb when a product is featured.

### Inactive icon [#off_icon]

Pair the star with `Icon::StarOff` so the thumb indicates the state even when you can't distinguish the colors.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/5]{meta='preview="Featured is on with a star inside the switch."'}

### Active color [#on_color]

The active switch uses `Color::Primary` unless you choose another `halogen::Color` with `on_color`.

### Inactive color [#off_color]

The inactive switch uses `Color::Gray`. This pair uses `Success` when on and `Danger` when off.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/6]{meta='preview="The Featured switch is on in green."'}

### Label above the switch [#without_inline]

Use `without_inline` to move the label from beside the switch to the line above it.

::include[../../../rust/examples/shop/docs/forms-fields/src/toggle.rs#forms/toggle/7]{meta='preview="A Featured label above a switch that is on."'}

## Rules

The server enforces the rule on direct submissions too. Setting both rules stops boot.

### Required agreement [#accepted]

`accepted` marks the switch as required. Saving succeeds only with `true` for this field.

### Required refusal [#declined]

`declined` rejects `true`. Use it when the switch must stay off to proceed.

## Testing

This [form test](../testing/forms.md) signs in an admin and updates the product by slug. After checking the redirect, it reloads the row by ID to verify the saved flag.

::include[../../../rust/examples/shop/docs/forms-fields/tests/samples/toggle.rs#forms/toggle/8]{meta='title="tests/products.rs"'}

## See also

- [Field basics](field-basics.md) covers labels and help text.
- [Form values and their lifecycle](form-state.md) explains initial values.
- [Validation rules](validation-rules.md) lists the messages for both rules.
- [Checkbox](checkbox.md) shows how to confirm an action.
