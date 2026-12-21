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

A customer who picks Canada can choose a province or territory. If they switch countries, the [select](select.md) loads its choices again and clears a region that doesn't belong.

## Load options from another field's value

Add both selects to the customers resource's form. `countries` supplies five fixed choices. On the region's select, pass `OptionsFunc` the function `regions` and a pointer to the field it depends on, `&c.Country`.

::include[../../../go/examples/shop/docs/forms/dependent-options/admin/customers.go#forms/dependent-options/1]{meta='title="admin/customers.go"'}

`regions` receives the parents' values as text, in the order of the pointers, and returns the options with an `error`. `named` uses each code as both value and label. Germany and Japan return no options, which leaves the optional region blank. An empty parent skips the function.

The function runs on the form of a resource or a relation manager.

## Query the database for the options

The function can load records. `Subcategories` takes a parent's key, filters on `parent_id`, sorts by name and returns each child's key and name.

::include[../../../go/examples/shop/docs/forms/dependent-options/admin/categories.go#forms/dependent-options/2]{meta='title="admin/categories.go"'}

Pass the request's `ctx` to the query, and apply your access restrictions in it. Halogen adds no resource's scope to a function you write. Use [`Select.Relationship`](select.md#options) when the choices should follow a related resource.

## Depend on several fields

Pass a pointer for each parent. Halogen calls the function once every parent has a value, and `parents` holds them in the same order.

Give the orders resource this form to let the country and the gift wrap decide how an order ships. A toggle reads as `true` or `false`.

::include[../../../go/examples/shop/docs/forms/dependent-options/admin/orders.go#forms/dependent-options/3]{meta='title="admin/orders.go"'}

`shippingMethods` offers **Express** to orders without gift wrap and **Pickup** to those that ship within the United States. Every order can ship **Standard**.

## What the server checks

On save, Halogen checks the selection against the options that it loads for the submitted parents. A parent that an edit leaves out keeps its stored value. When a parent changes, a choice that the user kept must fit too. A mismatch puts an error on the dependent field and stops the write.

Edit keeps an unchanged selection with unchanged parents, even when the source drops it. Inside a repeater or builder, each item supplies its own parents. In [an action's modal](../../actions/modals.md#know-what-a-modals-fields-can-do), the run makes the same check, and only a user who may run the action loads the options.

## Choose between a dependent select and a live field

Use `OptionsFunc` when only the choices change. A [live field](live-fields.md)'s `AfterStateUpdated` hook can set values or change several fields, and the choices it sets must still pass the declared source on save. For visibility alone, use an [expression](expressions.md).

## Troubleshooting

Check the values that go into the function and the options that come back.

### The select never offers anything

An empty string or a missing parent leaves the field without options. For an enum, check the serialized value: the function receives the text that the column stores, such as `express`.

### The option source prevents boot

Give the select one source. A second one, such as `Options` beside `OptionsFunc`, gives this error:

```text
the region select needs one source of options: Options, EnumOptions, OptionGroups, Boolean, Relationship, OptionsFunc or SearchResultsFunc
```

Pass at least one parent, or the boot reports:

```text
OptionsFunc names no field that the options depend on
```

`DisabledOptionsFunc` applies to fixed options alone, so return only the choices that the user may submit.

## See also

- Reference: [Select](select.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [React to input on the server](live-fields.md)
- Testing: [Test forms](../testing/forms.md)
