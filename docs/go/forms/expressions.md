---
title: Show, hide and disable fields
description: Express form rules with field references.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Conditional fields
---

Use an expression when a field's visibility, availability or requirement depends on another value in the form. The browser and the server evaluate the same expression.

Before you start, declare the fields that the expression reads in the same form. A decision that depends on the user belongs to a field's `VisibleFor` and `EditableFor` [abilities](../../users-and-access/authorization.md#field-authorization), not to an expression over the form's values.

## Show a field while another holds a value

Use `VisibleWhen` with `form.Field(&o.Status)` to show a field when another value matches. Here **Shipped** shows and requires the shipment date. The save evaluates the expression again and leaves a hidden field out of the rules and the write, even when a direct request sends its value. `HiddenWhen` hides the field when its expression holds. Setters that end in `When` take expressions, `Func` a server function and `On` operations.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/1]{meta='title="admin/orders.go"'}

## Write an expression

`form.Field` takes a pointer to a field of the probe that the form function receives and returns a `*form.FieldRef`, whose methods build a `*form.Expression`. Compare an enum with its constant, such as `models.OrderStatusShipped`, which the expression holds as the value the form submits. Blank values include `null`, blank text, empty lists and empty objects, while `false` and `0` are filled. Ordered comparisons take a literal or another field, and a missing value fails them. The panel refuses at boot an expression whose method can't read its column's type, such as `IsTrue` over text.

| Expression | Applies to | Holds when |
|---|---|---|
| `Eq(value)`, `IsIn(values...)` | Any | The value equals one of them; a list matches by any item |
| `Filled()`, `Blank()` | Any | The value has content, or has none |
| `IsTrue()` | `bool` | The value is true |
| `GT`, `GTE`, `LT`, `LTE`, and `GTField`, `GTEField`, `LTField`, `LTEField` | Numbers and dates | The ordered comparison with a value or another field holds |
| `Contains(text)`, `StartsWith(text)` | Text | The text matches, case-sensitive |
| `CountGt(n)` | Lists | The list holds more than `n` items |

## Combine expressions

Compose expressions with their `And`, `Or` and `Not` methods. The featured toggle below shows for active products that still have stock. Every field that they read must belong to this form.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/2]{meta='title="admin/products.go"'}

## Require a field while an expression holds

`RequiredWhen` shows the required mark and adds the server's requirement while its expression holds. `RequiredIf` takes a pointer to another field and a value for an equality, beside `RequiredUnless`, `RequiredWith`, `RequiredWithout` and `RequiredIfAccepted`, which [Validation rules](validation-rules.md#requirements) lists. Those add to the field's `RequiredWhen`, and any match requires a value. `RequiredWhen` itself replaces the conditions set before it, so call it first.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/3]{meta='title="admin/orders.go"'}

## Disable a field while an expression holds

`DisabledWhen` keeps the control visible and leaves its value out of the submit, the validation and the write. The stored value survives Edit. A requirement doesn't authorize the write of a field that disabling leaves out.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/4]{meta='title="admin/orders.go"'}

## Show or hide a group of fields

Put visibility on a section, grid, flex, group, fieldset, fused group, tabs, a tab or a wizard step to govern its children together. On a layout, each `VisibleWhen` call adds an expression that must hold, and each `HiddenWhen` call one that hides it. An empty hidden layout takes no space, and a wizard skips hidden steps. Declare the fields that control the layout outside it, so they stay available.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/5]{meta='title="admin/products.go"'}

## Keep a hidden field's value

`DehydratedWhenHidden()` lets a field that an expression hides submit, validate and write its value. Other expressions still read that value. It overrides neither the pages that hide the field, a policy's denial, disabling nor read-only access. Use it where the value keeps its meaning while its control is hidden.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

## Show a field on some pages only

`HiddenOn(schema.OperationCreate)` leaves a field out of that operation, one of the constants of package `schema`. `VisibleOn` includes only the operations it names, and each call adds to the earlier ones. The write enforces these restrictions apart from any expression over the form's values.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/7]{meta='title="admin/orders.go"'}

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/8]{meta='title="admin/orders.go"'}

## Disable the whole form

The form's `DisabledWhen` evaluates the stored record to lock Edit. A locked form has no **Save** button or save shortcut, and writes none of its fields. Create has no stored record and stays enabled. Use the resource's `FormLockedFunc` when the decision needs the user or a reason that the page shows.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

## How expressions run

The browser reacts during editing, and the server resolves the submitted values after Create's defaults. Both evaluators pass the shared expression and field-state vectors. Hidden and disabled fields read as `null`, except the values that `DehydratedWhenHidden` keeps. A repeater's or a builder's expressions read their own item. A cycle of visibility or disabling stops the boot. When a decision needs the database, a [live field](live-fields.md)'s `AfterStateUpdated` hook sets the value that an expression reads.

## Troubleshooting

Compare the expression's inputs at the point where the server evaluates them, defaults and excluded fields included.

### A field shows in the browser but its value isn't saved

Check the operations the field is restricted to, its abilities, its disabled state and the submitted enum value. Keeping a field visible in the browser doesn't let the user write a field that the server leaves out.

### The panel doesn't boot after adding an expression

Remove the cycle between fields that read one another to decide visibility or disabling, so each field's state settles. For Shop's product form whose featured toggle shows while the stock is above 0, and whose stock hides while the product is featured, `laravel.New` returns:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the expressions that hide or disable featured, stock read one another in a cycle (featured → stock → featured), so the form could never settle which fields it submits: a field's VisibleWhen, HiddenWhen and DisabledWhen can't read the field itself, nor a field whose own expressions read it
```

## See also

- Reference: [Validation rules](validation-rules.md)
- How-to: [React to input on the server](live-fields.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
