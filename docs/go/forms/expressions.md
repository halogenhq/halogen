---
title: Show, hide and disable fields
description: Show, hide, require or disable controls with expressions evaluated over the same form values in the browser and on the server.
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

Show, hide, require or disable controls with expressions evaluated over the same form values in the browser and on the server.

Before you start, declare the referenced fields in the form. A decision that depends on the user belongs to a field's `VisibleFor` and `EditableFor` abilities, not to an expression over the form's values.

## Show a field while another holds a value

Use `VisibleWhen` with `form.Field(&o.Status)` to reveal a field when another value matches. Here Shipped reveals and requires the shipment date. The save reevaluates the expression and excludes a hidden field from rules and writes even if a direct request supplies it. `HiddenWhen` reverses which result hides the field. Setters ending in `When` take expressions; `Func` takes a server function and `On` takes operations.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/1]{meta='title="admin/orders.go"'}

## Write an expression

`form.Field` takes a pointer to a field of the probe that the form function receives and returns a `*form.FieldRef`, whose methods build a `*form.Expression`. Compare an enum with its constant, such as `models.OrderStatusShipped`, which the expression holds as the value the form submits. Blank values include `null`, blank text, empty lists and empty objects; `false` and `0` are filled. Ordered comparisons take a literal or another field; a missing value fails an ordered comparison. The panel refuses at boot an expression whose method can't read its column's type, such as `IsTrue` over text.

| Expression | Applicable value | Meaning |
|---|---|---|
| `Eq(value)`, `IsIn(values...)` | Any | Equality or membership; lists match any item |
| `Filled()`, `Blank()` | Any | Presence or absence of content |
| `IsTrue()` | `bool` | Boolean true |
| `Gt`, `Gte`, `Lt`, `Lte`, and `GtField`, `GteField`, `LtField`, `LteField` | Numbers and dates | Ordered comparison with a value or another field |
| `Contains(text)`, `StartsWith(text)` | Text | Case-sensitive text match |
| `CountGt(n)` | Lists | More than the supplied item count |

## Combine expressions

Compose predicates with the `And`, `Or` and `Not` methods. The featured toggle below appears for active products that still have stock. All referenced fields must belong to this form's expression context.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/2]{meta='title="admin/products.go"'}

## Require a field while an expression holds

`RequiredWhen` updates the visible requirement and adds the server requirement when its expression holds. `RequiredIf` takes a pointer to another field and a value for an equality-based requirement, beside `RequiredUnless`, `RequiredWith`, `RequiredWithout` and `RequiredIfAccepted`. Those accumulate onto the field's `RequiredWhen`, and any matching one makes a value required; `RequiredWhen` itself replaces the conditions set before it, so call it first.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/3]{meta='title="admin/orders.go"'}

## Disable a field while an expression holds

`DisabledWhen` leaves the control visible but excludes its value from submission, validation and writes. The stored value survives Edit. Disabling is distinct from requiring a value; a requirement does not authorize writing an excluded field.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/4]{meta='title="admin/orders.go"'}

## Show or hide a group of fields

Apply visibility to a Section, Grid, Flex, Group, Fieldset, FusedGroup, Tabs, tab or wizard step to govern its children together. On a layout, each `VisibleWhen` call adds an expression that must hold and each `HiddenWhen` call one that hides it. An empty hidden layout removes its space, and a wizard skips hidden steps. Declare the fields that control the layout outside it so they can remain available.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/5]{meta='title="admin/products.go"'}

## Keep a hidden field's value

`DehydratedWhenHidden()` lets an expression-hidden field submit, validate and write its value. Other expressions can still read that value. It does not override operation hiding, policy denial, disabling or read-only access. Use it only where the value remains meaningful when its control is hidden.

::include[../../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

## Show a field on some pages only

`HiddenOn(schema.OperationCreate)` omits a field from that operation; the operations are the constants of package `schema`. `VisibleOn` includes only the operations it names, and each call adds to the earlier ones. These restrictions operate independently of live-value expressions and are enforced by the write path.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/7]{meta='title="admin/orders.go"'}

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/8]{meta='title="admin/orders.go"'}

## Disable the whole form

The form's `DisabledWhen` evaluates the stored record to lock Edit. A locked form has no Save button or save shortcut, and writes none of its fields. Create has no stored record and stays enabled. Use the resource's `FormLockedFunc` when the decision needs the user or an explanatory reason.

::include[../../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

## How expressions run

The browser reacts during editing; the server resolves submitted values after Create defaults. Both evaluators pass the shared expression and field-state vectors. Hidden and disabled fields read as `null`, except expression-hidden values kept by `DehydratedWhenHidden`. Repeater and builder expressions read their own item. A visibility or disabling dependency cycle stops boot. Use a live field's `AfterStateUpdated` hook when a decision needs database data, and let the values it sets feed an expression.

## Troubleshooting

Compare the expression's inputs at the point the server evaluates them, including defaults and excluded fields.

### A field shows in the browser but its value isn't saved

Check operation restrictions, policy abilities, disabled state and the submitted enum value. A field the server excludes cannot be written by keeping it visible in the browser.

### The panel doesn't boot after adding an expression

Remove the cycle between fields that read one another to decide visibility or disabling. Each field state must settle without a dependency loop. `laravel.New` returns, for Shop's product form whose featured toggle shows while the stock is above 0 and whose stock hides while the product is featured:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the expressions that hide or disable featured, stock read one another in a cycle (featured → stock → featured), so the form could never settle which fields it submits: a field's VisibleWhen, HiddenWhen and DisabledWhen can't read the field itself, nor a field whose own expressions read it
```

## See also

- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
