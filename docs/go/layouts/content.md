---
title: "Content components"
description: Add notices, actions and read-only content to a form.
type: reference
related:
  - forms/form-actions
  - layouts/compose
  - forms/expressions
  - infolists
prerequisites:
  - forms
filament: Callout
---

Place a callout, a reminder or an image among the fields when the team needs context while editing. Content adds nothing to the values that the form submits.

## Usage

Shop's order form warns about a delivery to the United States: the callout shows while **Shipping country** holds **United States**. `form.NewText` puts a lasting reminder under **Total**:

::include[../../../go/examples/shop/docs/layouts/content/admin/orders.go#layouts/content/1]{meta='title="admin/orders.go"'}

**Binds to:** no column. The [expression](../forms/expressions.md) reads the order's shipping country from the form's values. Use an [entry](../../infolists/index.md) to show an attribute of the record.

**Checked at boot:** each expression and each action's field, which must point to a field of the probe that the form function receives, as the form's fields do.

<details>
<summary>An action over another model's field</summary>

`laravel.New` returns, for Shop's orders with a callout whose **Copy email** action copies a customer's `Email`, a field that no order has:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its form: the form's component 1: the "Gift order" callout's footer actions: action 1: the copy-email action's field: a field of type string isn't a column of Order: pass a pointer to one of its columns' fields, such as &p.Name
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Heading](#new) | `form.NewCallout` | words or a catalog's label | Names the notice. |
| [Description](#description) | `Description` | words or a catalog's label | Explains it. |
| [Status](#status) | `Status` | `schema.Status` | Gives it a status's color and icon. |
| [Icon](#icon) | `Icon` | `schema.Icon` | Replaces the icon. |
| [Color](#color) | `Color` | `schema.Color` | Replaces the color. |
| [Footer controls](#footer_actions) | `FooterActions` | `form.Action` values | Places controls below the text. |
| [Heading controls](#control_actions) | `ControlActions` | `form.Action` values | Places controls beside the heading. |
| [Empty content](#empty-state) | `form.NewEmptyState`, `Description`, `Icon` | words and an icon | Explains what has nothing to show yet. |
| [Text content](#primetext) | `form.NewText`, `Color` | text and a color | Shows a line of text. |
| [Icon content](#primeicon) | `form.NewIcon`, `Label`, `Color` | an icon, words and a color | Shows an icon. |
| [Image content](#primeimage) | `form.NewImage`, `form.NewDecorativeImage`, `Width`, `Height` | a URL, its description and pixels | Shows an image. |
| [List content](#primeunorderedlist) | `form.NewUnorderedList` | strings | Shows a bulleted list. |
| [Placement and visibility](#placement) | `ColumnSpan`, `ColumnSpanFull`, `ResponsiveColumnSpan`, `ColumnStart`, `ColumnOrder`, `HiddenOn`, `VisibleWhen`, `HiddenWhen` | numbers, responsive values, operations and expressions | Places or hides the content. |

The [field placement options](../forms/field-basics.md) line content up with the inputs. A server action in a callout still checks its own authorization.

## Callouts [#callout]

Each of the following functions returns an order's form with a single notice. Put the notice beside the order's fields that it describes.

### Heading [#new]

`form.NewCallout` states the task. The heading stands alone when the next step is clear:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/2]{meta='title="admin/orders.go"'}

[`form.NewCallout` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewCallout)

### Description [#description]

`Description` holds the instructions. The **Gift order** notice tells the packer what to leave out:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/3]{meta='title="admin/orders.go"'}

[`Callout.Description` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.Description)

### Status [#status]

`Status` gives the notice a color, an icon and a status that screen readers announce before the heading. Choose `schema.StatusInfo`, `schema.StatusSuccess`, `schema.StatusWarning` or `schema.StatusDanger`. The address check is a warning:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/4]{meta='title="admin/orders.go"'}

[`Callout.Status` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.Status)

### Icon [#icon]

`Icon` puts `schema.IconGift` beside the heading. An icon that you set replaces the status's:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/5]{meta='title="admin/orders.go"'}

[`Callout.Icon` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.Icon)

### Color [#color]

`Color` replaces the status's color. This notice is green, in `schema.ColorSuccess`. A notice with neither a color nor a status is gray:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/6]{meta='title="admin/orders.go"'}

[`Callout.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.Color)

### Footer controls [#footer_actions]

`FooterActions` puts a **Copy number** button below the notice. `action.NewCopyClientAction` copies the field's value in the browser, so the form needs the order number's input, as the [order form](#usage) has:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/7]{meta='title="admin/orders.go"'}

[`Callout.FooterActions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.FooterActions)

### Heading controls [#control_actions]

`ControlActions` takes the same actions and puts **Copy number** at the end of the heading's row:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/8]{meta='title="admin/orders.go"'}

[`Callout.ControlActions` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Callout.ControlActions)

## Empty content [#empty-state]

A customer keeps their addresses as a JSON list of `models.Address`, which the repeater edits with a form for each item. Outside the repeater, the `EmptyState` reads the list from the customer's form:

::include[../../../go/examples/shop/docs/layouts/content/admin/customers.go#layouts/content/9]{meta='title="admin/customers.go"'}

While the list is empty, the map pin and **No address yet** explain what to add. Adding the first address hides the message.

[`form.NewEmptyState` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewEmptyState)

## Display content

These components go in `form.New`, or in a layout's `Schema`, beside the fields.

### Text content [#primetext]

`form.NewText` shows its text in the muted color unless `Color` sets one. This order form draws attention to the refund policy in `schema.ColorInfo`:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/10]{meta='title="admin/orders.go"'}

[`Text.Color` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#Text.Color)

### Icon content [#primeicon]

Add this icon to the form's components. `Label` gives the lock a tooltip and a name for assistive technology. Leave the label out for a decorative icon, and set `Color` to change its color:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/11]{meta='title="admin/orders.go"'}

### Image content [#primeimage]

`form.NewImage` takes the image's URL and the text that describes it. `form.NewDecorativeImage` takes the URL alone, so that assistive technology passes over the image. `Width` and `Height` take CSS pixels, and a negative size fails the boot. Without them, the image fills its column and keeps its proportions. The image's origin must be one that your content security policy allows.

### List content [#primeunorderedlist]

`form.NewUnorderedList` lists the packing steps. The bullets follow the order of its strings:

::include[../../../go/examples/shop/docs/layouts/content/admin/callouts.go#layouts/content/12]{meta='title="admin/orders.go"'}

[`form.NewUnorderedList` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#NewUnorderedList)

## Placement and visibility [#placement]

`ColumnSpan`, `ColumnStart` and `ColumnOrder` position content in its parent's grid. `HiddenOn` hides it on an operation's page, and `VisibleWhen` and `HiddenWhen` follow the form's values. A notice about who deletes orders leaves the enforcement to the policy.

## Testing

Create a staff member and an order. Shop's orders are routed by number, so the test opens the Edit page at the order's number and checks that the request succeeds:

::include[../../../go/examples/shop/docs/layouts/content/tests/orders_test.go#layouts/content/13]{meta='title="tests/orders_test.go"'}

To test the warning, change the country in a browser test and check when the heading shows. A notice adds no field to assert on save.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
