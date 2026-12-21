---
title: "Content components"
description: Add notices, actions and read-only content to a form.
type: reference
related:
  - forms/form-actions
  - layouts/section-and-fieldset
  - forms/expressions
  - infolists
prerequisites:
  - forms
filament: Callout
---

Place a callout, reminder or image among the fields when users need context while editing. The content adds nothing to the submitted values.

## Usage

In `OrderResource::form`, show a warning when the user sets **Shipping country** to **United States**. Put a permanent reminder under **Total** with `prime::Text`. The order number serves as the record title and the searchable table column.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/1]{meta='title="src/admin/resources/orders.rs" preview="An order form with a shipping-address warning for United States deliveries and a muted reminder that the total includes shipping."'}

**Binds to:** No column. The [expression](../forms/expressions.md) reads `Order::shipping_country` from the form. Use an [entry](../../infolists/index.md) to show an attribute of the record.

**Compiles only on:** Components of the enclosing form's model. Its actions and expressions use that model too.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Heading](#new) | `Callout::new` | Text | Name the notice. |
| [Description](#description) | `description` | Text | Explain it. |
| [Status](#status) | `status` | `Status` | Supply status color and icon. |
| [Icon](#icon) | `icon` | `Icon` | Override the icon. |
| [Color](#color) | `color` | `Color` | Override the color. |
| [Footer controls](#footer_actions) | `footer_actions` | `FormActions<M>` | Place controls below. |
| [Heading controls](#control_actions) | `control_actions` | `FormActions<M>` | Place controls beside the heading. |
| [Empty content](#empty-state) | `EmptyState::new / description / icon` | Text and icon | Explain absent content. |
| [Text content](#primetext) | `prime::Text::new / color` | Text and color | Display fixed text. |
| [Icon content](#primeicon) | `prime::Icon::new / label / color` | Icon, label, color | Display a shape. |
| [Image content](#primeimage) | `prime::Image::new / decorative / width / height` | URL, alternative, pixels | Display an image. |
| [List content](#primeunorderedlist) | `prime::UnorderedList::new` | Strings | Display ordered input as bullets. |
| [Placement and visibility](#placement) | `column_span / column_span_full / column_start / column_order / hidden_on / visible_when / hidden_when` | Responsive values, operation, expression | Place or hide content. |

Use the [field placement options](../forms/field-basics.md) to line content up with inputs. A server action on a callout still checks its own authorization.

## Callouts [#callout]

The following `form` functions each return a `Form<Order>` with a single notice. Put that notice alongside the order fields it describes.

### Heading [#new]

Use `Callout::new` to state the task. The heading can stand alone when the next step is clear.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/2]{meta='preview="A callout headed Check the shipping address."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.new).

### Description [#description]

Use `Callout::description` for instructions. The **Gift order** notice tells the packer which detail to omit.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/3]{meta='preview="A Gift order callout with a reminder to leave the price off the packing slip."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.description).

### Status [#status]

`Callout::status` supplies a color, an icon and a status for assistive technology. Import `halogen::Status` and choose `Info`, `Success`, `Warning` or `Danger`. The address check uses `Warning`.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/4]{meta='preview="An amber warning callout headed Check the shipping address."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.status).

### Icon [#icon]

Pass `halogen::Icon::Gift` to `Callout::icon` to put a gift beside the heading. An explicit icon overrides the status icon.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/5]{meta='preview="A Gift order callout with a gift icon before its heading."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.icon).

### Color [#color]

`Callout::color` overrides the status color. This form uses `Color::Success` for a green notice. Without a color or status the notice is gray.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/6]{meta='preview="A green Gift order callout."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.color).

### Footer controls [#footer_actions]

`Callout::footer_actions` puts the **Copy number** button below the notice. `ClientAction::copy` reads the field's value in the browser. Include the `Order::number` input from the [order form](#usage) when you use this action.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/7]{meta='preview="A Gift order callout with a Copy number button below its heading."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.footer_actions).

### Heading controls [#control_actions]

Pass the same `FormActions<Order>` to `Callout::control_actions` to put **Copy number** at the end of the heading row.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/8]{meta='preview="A Gift order callout with a Copy number button at the end of the heading row."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.control_actions).

## Empty content [#empty-state]

The `CustomerAddressInput` struct holds an optional JSON list of addresses. The repeater builds a `Form<Address>` for each item. Outside the repeater, `EmptyState` reads the list on the parent form.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/9]{meta='preview="An empty Addresses repeater with an Add to Addresses button above a No address yet panel with a map pin icon."'}

While the list is blank, the map pin and **No address yet** explain what to add. Adding the first address hides the message.

[EmptyState API](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html).

## Display content

The `halogen::form::prime` module provides content you can place directly in `components` or a layout's `schema`.

### Text content [#primetext]

`prime::Text` uses muted text by default. This order form uses `Color::Info` to draw attention to the refund policy.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/10]{meta='preview="A line of blue text saying refunds go back to the card the customer paid with."'}

[API](https://docs.rs/halogen/latest/halogen/form/prime/struct.Text.html#method.color).

### Icon content [#primeicon]

Add this item to the components tuple. `prime::Icon::label` gives the lock a tooltip and an accessible name. Omit the label for a decorative icon. Use `color` to change its color.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/11]

### Image content [#primeimage]

Pass the URL and alternative text to `prime::Image::new`. For a decorative image, `prime::Image::decorative` takes the URL and sets an empty alternative. `width` and `height` take CSS pixels. The image origin must be allowed by your content security policy.

### List content [#primeunorderedlist]

Add `prime::UnorderedList` to the same tuple for packing instructions. The bullets follow the order of the strings in the array.

::include[../../../rust/examples/shop/docs/layouts/src/content.rs#layouts/content/12]{meta='preview="A bulleted list of two packing steps: check every item against the packing slip, then seal the parcel and print the label."'}

[Display content API](https://docs.rs/halogen/latest/halogen/form/prime/index.html).

## Placement and visibility [#placement]

Use `column_span`, `column_start` and `column_order` to position content in its parent grid. Hide it for an operation with `hidden_on` or follow form values with `visible_when` and `hidden_when`. A notice about who can delete orders leaves enforcement to the policy.

## Testing

Create a staff member and an order. Shop routes orders by number, so `an_order_form_opens` passes `&order.number` to `edit` and checks that the request succeeds.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/content.rs#layouts/content/13]{meta='title="tests/orders.rs"'}

To test the warning in the browser, change the country and check when the heading appears. The notice adds no field to assert on save.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
