---
title: Form actions
description: Change unsaved values through authorized server actions or browser actions placed beside fields and among form components.
type: reference
related:
  - forms/live-fields
  - forms/field-basics
  - actions/reference
  - testing/actions
prerequisites:
  - forms/form-state
filament: Action
---

Form actions change unsaved form values: a form action runs on the server, and a client action runs in the browser.

## Usage

Read the selected customer and fill the order's shipping country with a server action, a type that implements `action.Form[M, U]`:

::include[../../../go/examples/shop/admin/use_customer_country.go#forms/form-actions/1]{meta='title="admin/use_customer_country.go"'}

Attach it inside the input's box in the resource's form function, with `action.NewFormAction`:

::include[../../../go/examples/shop/admin/orders.go#forms/form-actions/2]{meta='title="admin/orders.go"'}

The map-pin trigger uses the action's label as its tooltip. The type's name gives the action's name by the naming rule, so `UseCustomerCountry` runs as `use-customer-country`. `Handle` returns a change to the form's state, and the user's save writes it.

**Binds to:** the form's model, whose fields' pointers the action reads and sets through `form.State`.

**Checked at boot:** the model and the user of the action's type. An `action.Form[M, U]` runs on the form of the model `M` alone, and its `U` is the panel's user. A mismatch of either fails the boot with every problem that the panel's `Register` found.

<details>
<summary>Boot error</summary>

`laravel.New` refuses Shop with the action beside the customers' country:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: country's suffix actions: action 1: the use-customer-country form action runs on the form of the model Order, not Customer
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Hint position](#positions) | `HintAction` | A form action or a client action | Places an action beside a field's hint. |
| [Input position](#positions) | `PrefixAction`, `SuffixAction` | A form action or a client action | Places an action inside a text input's box. |
| [Action row](#actions) | `form.NewActions` | Form actions and client actions | Places controls among the fields. |
| [Browser controls](#client-actions) | `action.NewSetClientAction`, `action.NewCopyClientAction` | Words or a catalog label, and field pointers | Adds an operation that runs in the browser. |
| [Placement](#actions) | `ColumnSpan`, `ColumnStart`, `ColumnOrder` | Fixed or responsive values | Places the row in its parent grid. |

[Field basics](field-basics.md) covers the field that holds an action, and [Action definitions and results](../../actions/reference.md) the trigger's own options, such as `Label`, `Icon`, `Color` and `Tooltip`.

## Server action contract [#formaction]

Implement the definition, the authorization and the handler of `action.Form[M, U]` on each server form action, and pass a value of the type to `action.NewFormAction`.

### Panel user [#type-user]

`U` names the user that `Authorize` and `Handle` receive. The panel's user type must match it, or the boot fails with `its form's use-customer-country action takes the user type models.Customer, but the panel's is models.User`.

### Trigger definition [#definition]

`Definition` receives and returns `*action.Definition[M, struct{}]`. A form action asks for a confirmation at most, with `RequiresConfirmation`, `ModalHeading` and `ModalDescription`. A `Schema`, a `FillFunc` or `RequiresVersion` fails the boot, since the action has no modal of its own, and so do `KeyBindings`. `VisibleFunc`, `DisabledFunc`, `ModalHeadingFunc` and `ModalDescriptionFunc` read a record, which a form action doesn't: show the action by its `Authorize` instead. `RateLimit` counts runs by user, and on the Edit page by record too.

### Authorization [#authorize]

`Authorize` receives the record on Edit, and `nil` on Create or a schema page. A denied control stays out of the page unless `AuthorizationTooltip` or `AuthorizationNotification` shows the reason, as a disabled trigger's tooltip or as a toast. A direct request still needs the page's save authorization, the policy's `Create` or its `Update` of the record, and the action's own grant.

### State changes [#handle]

`Handle` receives the form's state, the model's probe and the user. `state.Get(&o.CustomerID)` returns a field's value and whether the state holds one, and `state.Set(&o.ShippingCountry, country)` changes a field as if the user typed it. It returns an `*action.Result`: `action.Notify`, `action.Success` or `action.Danger` show a toast, `Redirect` leaves the page, and `action.None()` returns the change alone. An error fails the run and keeps the user's input. The page shows its message as a danger toast, and a server error as a generic one. A field's [live hook](live-fields.md) changes the state as the user types, where a form action waits for its button.

### Supported form contexts [#where-a-form-runs-its-actions]

A resource's Create and Edit pages run their form actions at `POST {panel}/{resource}/form-actions/{name}`, under the tenant's segment in a panel with tenants, and a nested resource's under its parent record's path. A schema page that submits runs them at `POST {panel}/{page}/form-actions/{name}`. Edit finds its record within the resource's scope. The state holds the fields that the user may see, and a change applies to the fields that they may change.

Every other form that holds a server form action fails the boot: an action's modal, a relation manager's form, a dashboard's filters, a query filter's form and a schema page without a submit, as in `the caption action's modal can't run the form actions guess: only a resource's create and edit forms and the form of a schema page that submits run them`. A field inside a repeater's items or a builder's blocks can't show a form action either. A repeater's `ExtraItemActions` take client actions over the item's values. A form that shows the same form action twice fails the boot with `its form has the use-customer-country form action twice: show it once`.

[`action.Form` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#Form)

## Positions [#positions]

Any field places an action beside its hint with `HintAction`. A `TextInput` also takes `PrefixAction` and `SuffixAction`, inside its box. Sections take `HeaderActions` and `FooterActions`, and callouts `FooterActions` and `ControlActions`. Hiding a field or a layout hides its actions too.

## Action rows [#actions]

`form.NewActions` starts a row of the actions it takes, which spans its grid. It takes form actions and client actions alike. `ColumnSpan`, `ColumnStart` and `ColumnOrder` place the row with fixed or responsive values.

::include[../../../go/examples/shop/docs/forms/form-actions/admin/forms.go#forms/form-actions/3]{meta='title="admin/orders.go"'}

[`form.NewActions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewActions)

## Client actions

A client action sends no request. The values it changes still pass the fields' access, validation and version checks when the form saves.

### Filling a value [#clientactionset]

`action.NewSetClientAction` sets a field from another field's value, as its `schema.DeriveTransform` turns it. The trigger is disabled when the user can't edit its destination, and View leaves it out.

::include[../../../go/examples/shop/docs/forms/form-actions/admin/forms.go#forms/form-actions/4]{meta='title="admin/products.go"'}

### Copying a value [#clientactioncopy]

`action.NewCopyClientAction` writes the field's current value to the clipboard and confirms with a toast.

::include[../../../go/examples/shop/docs/forms/form-actions/admin/forms.go#forms/form-actions/5]{meta='title="admin/products.go"'}

### Trigger presentation [#the-trigger]

The label gives the action's kebab-case name. `Label`, `Icon`, `Color`, `Tooltip`, `Button`, `Link` and `IconButton` set how the trigger shows. A trigger with an icon alone keeps its label for screen readers. A repeater's `ExtraItemActions` run on the current item's values.

[`action.ClientAction` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/action#ClientAction)

## Testing

`halogentest.ResourceAt` takes the resource's list URL, and `FormAction` runs an action of its Create form with the state that the browser would send. `Record(key)` runs it on the Edit form instead. Assert the change with `AssertSet`, which reads the answer, never a saved record. A refused run keeps its status on `Response`, which the framework's assertions read:

::include[../../../go/examples/shop/docs/forms/form-actions/tests/orders_test.go#forms/form-actions/6]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [React to input on the server](live-fields.md)
- Reference: [TextInput](text-input.md#suffix_action)
- How-to: [Write an action](../../actions/index.md#write-an-action)
- Testing: [Test actions](../testing/actions.md)
