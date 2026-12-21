---
title: Transform values on the way in and out
description: Transform form values at the stage where display, validation or persistence needs the transformed result.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: State casting and mutation
---

Choose the point in the [value lifecycle](form-state.md) where a change belongs. A customer email should be lowercase when the uniqueness check runs. A parcel weight should appear in kilograms even if you store grams.

## Fill a field from others

Use `TextInput::derive_from` to suggest a slug as the user enters a product name. `ProductResource` imports `Derive` from `halogen::form`. It checks the resulting slug for presence, length and uniqueness.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/1]{meta='title="src/admin/resources/products.rs"'}

`Derive::Slug` lowercases text and joins word runs with dashes. It keeps letters, marks and digits across scripts, so `Café Crème` gives `café-crème`. Text inputs and textareas also support `Copy`, `Lowercase`, `Uppercase` and `Trim`. These run in the browser.

For several sources, use `derive_from_template`. The `Form<ListingInput>` below adds the destination. Include inputs for `brand` and `name` alongside it. Their tuple order puts the brand first.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/2]{meta='title="src/admin/resources/products.rs"'}

Supply one `{}` per source. Escape literal braces with `{{` and `}}`. A count mismatch stops boot.

## Clean text before it's checked

Text inputs, textareas and tags trim by default. Halogen removes listed characters first. On `Customer::phone`, parentheses, dashes and spaces disappear before the 32-character check.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/3]{meta='title="src/admin/resources/customers.rs"'}

A field can override the panel's trim setting. Passwords retain spaces.

## Change the value before it's checked

`TextInput::dehydrate_state_with` takes and returns `halogen::json::Value`. This email callback lowercases a string before the uniqueness check. Other JSON values pass through for the field to check.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/4]{meta='title="src/admin/resources/customers.rs"'}

## Change the value before it's written

For a change that should follow validation, use `mutate_dehydrated_state_with`. This customer form checks the name's length before it joins words with a single space.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/5]{meta='title="src/admin/resources/customers.rs"'}

The callback receives a decoded `String`. Its result goes to the model setter, or to resource hooks for an extra input. Keep changes that could invalidate a rule before validation.

## Change the value a page shows

Use `after_state_hydrated` for a typed conversion during fill. This product form uppercases the SKU on load. The hook also runs on Create defaults.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/6]{meta='title="src/admin/resources/products.rs"'}

On Edit and View, `format_state_with` receives JSON after hydration. It skips Create defaults. When the control uses different units, pair formatting with a reverse conversion.

`ParcelInput` declares an `f64` weight. The formatter divides grams by 1,000 for the **kg** input. The dehydration callback multiplies by 1,000 before validation.

::include[../../../rust/examples/shop/docs/forms/src/transforming_values.rs#forms/transforming-values/7]{meta='title="src/admin/resources/products.rs"'}

## The order of the steps

On load, typed hydration runs before JSON formatting. On submit, Halogen strips characters, trims and runs JSON callbacks before checking the input. Typed mutation comes last. Callbacks at the same stage run in declaration order.

## Change several values at once

Use [resource hooks](../../resources/lifecycle-hooks.md) when the conversion needs the record or several fields. Prepare values in `mutate_before_fill`. Change typed write data in `mutate_before_create` or `mutate_before_save`. For a server assignment based on the creating user, use [Hidden](hidden.md).

## Troubleshooting

Trace the value through the callbacks in order. Check the type at the stage where the result first differs.

### The panel doesn't boot after adding a hook

Match the typed callback to the decoded field type, including `Option<T>` for a nullable column. A stored value that fails typed hydration causes a server error on load.

### The derived field stops following

Editing the destination stops automatic updates. Edit also preserves an existing value that differs from the derived result. Offer a [regenerate action](form-actions.md#clientactionset) to let the user replace it.

### A derived slug fails its format rule

An ASCII pattern rejects accented slugs. Match Unicode letters, marks and digits as in the [product rules](validation.md#add-rules-to-a-field).

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
