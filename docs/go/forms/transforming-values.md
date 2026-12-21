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

Transform form values at the stage where display, validation or persistence needs the transformed result.

Before you start, read [Form values and their lifecycle](form-state.md), and decide whether your [rules](validation-rules.md) should check the original value or the transformed one.

## Fill a field from others

Use `DeriveFrom` on a text input or a textarea to follow another text field of the form. `schema.DeriveTransformSlug`, `DeriveTransformCopy`, `DeriveTransformLowercase`, `DeriveTransformUppercase` and `DeriveTransformTrim` run in the browser, with no request. An edit of the field by hand stops it following, and a stored value that differs from the derivation starts in that state. `DeriveFromTemplate` takes one field for each `{}` of its template, and `{{` or `}}` write a literal brace. A template whose `{}` don't match its fields stops the boot.

Slug derivation keeps lowercase letters, marks and digits of every script, and joins runs of words with dashes. It doesn't transliterate accents: Café Crème gives `café-crème`. Your pattern must accept what the derivation writes. A client action from `action.NewSetClientAction` lets the user derive a field again once they've edited it.

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/products.go#forms/transforming-values/1]{meta='title="admin/products.go"'}

A template combines several fields, here of an input struct that an action's modal writes:

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/listing.go#forms/transforming-values/2]{meta='title="admin/listing.go"'}

## Clean text before it's checked

Text inputs, textareas and tags inputs trim their text on the server by default. `StripCharacters` runs before trimming. The phone below loses its punctuation before its validation sees the value. `Trim` and `WithoutTrim` override the panel's `FormDefaults` for one field, while a password always keeps its spaces.

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/customers.go#forms/transforming-values/3]{meta='title="admin/customers.go"'}

## Change the value before it's checked

Use `DehydrateStateFunc` to change the submitted value before validation. The function takes and returns an `any`, the value as the request's JSON decodes it, because the input hasn't passed its rules: text is a `string`, a number a `float64`. Lowercasing before a unique check makes that check see lowercase text.

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/customers.go#forms/transforming-values/4]{meta='title="admin/customers.go"'}

## Change the value before it's written

Use `MutateDehydratedStateFunc` after validation to change the valid value as a value of the column's type. A nullable column's hook takes the pointer type, such as `func(*string) *string`, and a hook of another type than the column's stops the boot. The form writes the result to the column. Don't use a change after validation to get around the constraint that a rule enforces.

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/customers.go#forms/transforming-values/5]{meta='title="admin/customers.go"'}

## Change the value a page shows

`AfterStateHydrated` changes a loaded value, and a create page's default, as a value of the column's type. `FormatStateFunc` then changes its JSON value on the edit and View pages, and leaves the create page's defaults alone. Pair a format with a `DehydrateStateFunc` when the page shows another unit or shape than storage. A stored value that the typed hook can't decode fails the page with a server error.

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/sku.go#forms/transforming-values/6]{meta='title="admin/sku.go"'}

A parcel's weight reads in kilograms while its input holds grams, which the rules check and the modal's handler receives:

::include[../../../go/examples/shop/docs/forms/transforming-values/admin/parcel.go#forms/transforming-values/7]{meta='title="admin/parcel.go"'}

## The order of the steps

On load, typed hydration comes before JSON formatting. On submit, character removal comes first, then trimming, JSON dehydration and validation, and typed mutation follows validation. Repeated calls of a hook run in the order you declare them. [Form values and their lifecycle](form-state.md) places those stages in the whole resource write. An action's modal takes the same steps on its input before its handler runs.

## Change several values at once

Use the resource's [lifecycle hooks](../../resources/lifecycle-hooks.md) when a change needs several fields or the record. `MutateBeforeFill` prepares the values that the edit page loads, and `MutateBeforeCreate` and `MutateBeforeSave` change the values that a write takes, through `FormData`'s `Get` and `Set`. A value set from the creating user alone belongs in [Hidden](hidden.md)'s `FillOnCreateFunc`.

## Troubleshooting

Check the column's type and the stage where a transformation runs before you change its rules.

### The panel doesn't boot after adding a hook

A typed hook takes the column's exact type: `int` for an `int` field, and the pointer type, such as `*string`, for a nullable one. `laravel.New` names the field and both types:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 2: the stock field's AfterStateHydrated takes the type string, which isn't its column's type, int
```

### The derived field stops following

An edit by hand stops the derivation. A stored value that differs from what the source derives stays independent too. Offer a client action that derives it again when users need to opt back in.

### A derived slug fails its format rule

A pattern of ASCII letters alone refuses accented and non-Latin slugs. Use the Unicode classes of letters, marks and digits, such as `^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$`.

## See also

- Explanation: [Form values and their lifecycle](form-state.md)
- Reference: [Validation rules](validation-rules.md)
- How-to: [Run code around a write](../../resources/lifecycle-hooks.md)
- Testing: [Test forms](../testing/forms.md)
