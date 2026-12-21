---
title: Make options follow other fields
description: Load select choices from other field values and validate the selected value against its parents.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Dependent select options
---

A customer who picks Canada can choose a province or territory. If they switch countries, the [select](select.md) reloads its choices and clears a region that doesn't belong.

## Load options from another field's value

Add both selects to `CustomerResource::form`. `COUNTRIES` supplies five fixed choices. Pass `Customer::country` and the async function `regions` to `Select::options_with` on `Customer::region`.

::include[../../../rust/examples/shop/docs/forms/src/dependent_options.rs#forms/dependent-options/1]{meta='title="src/admin/resources/customers.rs"'}

`regions` takes a `String` and returns value and label pairs in a `laravel::Result`. Each code serves as both. Germany and Japan return an empty list, which leaves the optional region blank. An empty parent skips the callback. For a nullable parent, the callback receives the inner value.

## Query the database for the options

A callback can load records. `subcategories` takes a parent ID, filters `Category::parent_id`, sorts by name and returns each child's ID and name.

::include[../../../rust/examples/shop/docs/forms/src/dependent_options.rs#forms/dependent-options/2]{meta='title="src/admin/resources/categories.rs"'}

Apply your access restrictions in that query. Halogen doesn't add a resource scope to a callback you write. Use a [relationship select](relationship-select.md) when the choices should follow a related resource.

## Depend on several fields

Pass up to four parent keys as a tuple. The async callback takes one tuple in the same order. Halogen calls it once every parent has a value.

`ShippingInput` declares three members. The `form` function adds the carrier select. Add controls for `country` and `region` to the same form so the user can supply both parents.

::include[../../../rust/examples/shop/docs/forms/src/dependent_options.rs#forms/dependent-options/3]{meta='title="src/admin/resources/customers.rs"'}

`carriers` offers **Express** alongside **Standard** for Ontario and Quebec in Canada. Other combinations get **Standard** alone.

## What the server checks

On save, Halogen checks the selection against options loaded for the submitted parents. An omitted Edit parent keeps its stored value. If a parent changes, even a retained choice must fit. A mismatch puts an error on the dependent field and stops the write.

Edit can keep an unchanged selection with unchanged parents even if the source drops it. Inside a repeater or builder, each item supplies its own parents. In [an action's modal](../../actions/modals.md#know-what-a-modals-fields-can-do), the run makes the same check, and only a user who may run the action loads the options.

## Choose between a dependent select and a live field

Use `options_with` when only the choices change. A [live hook](live-fields.md) can set values or adjust several fields, but its choices must still pass the declared source on save. For visibility alone, use an [expression](expressions.md).

## Troubleshooting

Check the values going into the callback and the pairs coming back.

### The select never offers anything

An empty string or a missing parent can leave the field without options. For an enum, check the serialized value. The callback receives the decoded enum.

### The option source prevents boot

Give the select one source. Remove `disabled_options_with` and any reference to the select as its own parent. Return only choices the user may submit.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
