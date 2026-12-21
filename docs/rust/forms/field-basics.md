---
title: Field basics
description: Shared field options define labels, initial values, editing access and placement around a typed control.
type: reference
related:
  - forms/form-state
  - forms/validation-rules
  - forms/form-actions
  - testing/forms
prerequisites:
  - forms/form-state
filament: Field
---

A field binds a control to a typed value. Its shared options tell the user what to enter, when they can change it and where it appears.

## Usage

`ProductResource::form` takes and returns `Form<Product>`. The name gets focus and a store hint. The SKU has an example, instructions and a character counter. Stock starts at zero and shows its unit.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/1]{meta='title="src/admin/resources/products.rs" preview="A product form: Name with a blue Shown on the store hint, SKU AUD-1001 with helper text and an 8 / 32 count, Stock 25 units."'}

**Binds to:** a model column or an input member accepted by the field constructor.

**Compiles only on:** the types that constructor supports. Shared options keep the same bounds in a resource, a simple-resource modal and a relation manager.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `label` | `impl Into<Label>` | Names the control. |
| [Accessible-only label](#hidden_label) | `hidden_label` | None | Keeps the accessible name alone. |
| [Label beside the input](#inline_label) | `inline_label` | None | Moves the label beside a wide input. |
| [Empty input hint](#placeholder) | `placeholder` | `impl Into<Label>` | Shows an example until entry starts. |
| [Supporting text](#helper_text) | `helper_text` | `impl Into<Text>` | Explains the value below the control. |
| [Label-row hint](#hint) | `hint` | `impl Into<Text>` | Adds a short label-row description. |
| [Hint icon](#hint_icon) | `hint_icon` | `Icon` | Shows an icon by the hint. |
| [Hint color](#hint_color) | `hint_color` | `Color` | Colors the hint and icon. |
| [Hint explanation](#hint_icon_tooltip) | `hint_icon_tooltip` | `impl Into<Label>` | Explains the icon on hover and focus. |
| [Content after the label](#after_label) | `after_label` | `Slot` | Adds content before the hint. |
| [Content below the input](#below_content) | `below_content` | `Slot` | Places content below the help. |
| [Required value](#required) | `required` | None | Requires Create and Edit input. |
| [Operation-specific requirement](#required_on) | `required_on` | `Operation` | Requires a value on one operation. |
| [Hidden required mark](#without_required_mark) | `without_required_mark` | None | Keeps the rule without the label mark. |
| [Initial value](#default) | `default` | a value compatible with the column | Starts Create with a fixed value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Calculates a value for the signed-in user. |
| [Excluded operation](#hidden_on) | `hidden_on` | `Operation` | Excludes one operation. |
| [Included operations](#visible_on) | `visible_on` | `Operation` | Includes specific operations. |
| [Disabled control](#disabled) | `disabled` | None | Prevents editing and writing. |
| [Operation-specific disabling](#disabled_on) | `disabled_on` | `Operation` | Disables the control on one operation. |
| [Read-only value](#read_only) | `read_only` | None | Displays a value without accepting edits. |
| [Initial focus](#autofocus) | `autofocus` | None | Takes the focus on open. |
| [Grid span](#column_span) | `column_span` | a number, or a `Responsive` value | Sets the field width in columns. |
| [Full grid row](#column_span_full) | `column_span_full` | None | Uses an entire row. |
| [Starting grid column](#column_start) | `column_start` | a number, or a `Responsive` value | Chooses the first occupied column. |
| [Visual grid order](#column_order) | `column_order` | a number, or a `Responsive` value | Changes visual placement. |
| [Server action beside the hint](#hint_action) | `hint_action` | an action type | Runs a server action. |
| [Browser action beside the hint](#hint_client_action) | `hint_client_action` | `ClientAction` | Runs a browser action. |

See [Validation rules](validation-rules.md) for constraints. Use [expressions](expressions.md) for conditions, [abilities](../../users-and-access/authorization.md#field-authorization) for access and [transformation hooks](transforming-values.md) or [live fields](live-fields.md) to change values.

## Label and help

Halogen turns the column name into a sentence-case label. Keep a label even when the input has a placeholder. Helper text and hints contribute to the accessible description.

Every text here takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog), which resolves in the request's locale. Helper text and hints also take `Text::markdown`, of words or a catalog key, which Halogen renders in the request's locale and sanitizes, a catalog's message as much as your own words.

### Field label [#label]

`TextInput::label` replaces **Number** with **Order number** in this order form.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/2]{meta='title="src/admin/resources/orders.rs" preview="A text input labelled Order number in place of the column’s name, holding the order’s number 10263."'}

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.label)

### Accessible-only label [#hidden_label]

The **Product name** section already identifies its only input. `hidden_label` removes the repeated visible label while retaining the control's accessible name.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/3]{meta='preview="A Product name section containing Aria Wireless Headphones in an input without a visible field label."'}

[`hidden_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_label)

### Label beside the input [#inline_label]

`inline_label` places the phone label beside the control when its container reaches 24 rem. In a narrower space it sits above the input.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/4]{meta='title="src/admin/resources/customers.rs" preview="A Phone input with its label set to the left of the box, holding Ethan Carter’s number +1 415 555 0142."'}

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.inline_label)

### Empty input hint [#placeholder]

`ContactInput` derives `halogen::Input` and declares an optional phone number. Its placeholder shows an example until the user types.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/5]{meta='preview="An empty Phone input showing the placeholder +1 555 0100."'}

[`placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.placeholder)

### Supporting text [#helper_text]

The stock input keeps the reorder threshold visible below the control.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/6]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 with the helper text Reordered below 10 units under the box."'}

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.helper_text)

### Label-row hint [#hint]

Put a short explanation at the end of the label row. The shipping country hint explains which address to use.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/7]{meta='title="src/admin/resources/orders.rs" preview="A Shipping country input holding United States, with the hint Where the parcel goes at the end of its label row."'}

[`hint` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint)

### Hint icon [#hint_icon]

Import `halogen::Icon` to add a lock beside **Set by the store**. The icon can also stand alone.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/8]{meta='title="src/admin/resources/orders.rs" preview="A Number input holding 10263, with a lock icon and the hint Set by the store at the end of its label row."'}

[`hint_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_icon)

### Hint color [#hint_color]

`Color::Warning` draws attention to the tax included in the price. The color applies to both hint and icon.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/9]{meta='title="src/admin/resources/products.rs" preview="A Price input holding 249.00, with an amber Includes tax hint at the end of its label row."'}

[`hint_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_color)

### Hint explanation [#hint_icon_tooltip]

Hovering over or focusing the lock explains when the store assigns the order number. The tooltip also supplies the icon's accessible description.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/10]{meta='title="src/admin/resources/orders.rs"'}

[`hint_icon_tooltip` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_icon_tooltip)

### Content after the label [#after_label]

Add a text or icon `Slot` between the label and hint. Here a gray globe and **Public** identify the name customers see. A character counter in this position panics during construction.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/11]{meta='preview="A Name input holding Aria Wireless Headphones with a gray globe icon and Public after its label."'}

[`after_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.after_label)

### Content below the input [#below_content]

Use `below_content` after any helper text. `Slot::character_count` compares the SKU length with 32 and turns red above the limit.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/12]{meta='title="src/admin/resources/products.rs" preview="A SKU input holding AUD-1001 with a character count of 8 / 32 under the box."'}

[`below_content` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.below_content)

## The required mark

The label shows an asterisk and assistive technology can announce the requirement. Expressions can change it as the user edits. The server checks the rule again on submit.

### Required value [#required]

`required` applies to the customer name on Create and Edit. Trimming leaves a whitespace-only name empty.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/13]{meta='title="src/admin/resources/customers.rs" preview="A Name input with a required asterisk after its label, holding Ethan Carter."'}

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required)

### Operation-specific requirement [#required_on]

Require the order number on Create. Disable it on Edit to preserve the assigned number.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/14]{meta='title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 on the order’s edit page, with no required mark on its label."'}

[`required_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required_on)

### Hidden required mark [#without_required_mark]

`without_required_mark` removes the mark from the visible and accessible label. The category name remains required on the control and on save.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/15]{meta='title="src/admin/resources/categories.rs" preview="A Name input holding Headphones, with no asterisk on its label although the category’s name is required."'}

[`without_required_mark` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_required_mark)

## Defaults

Create can start with field defaults or URL prefill. Edit reads the record. At boot, Halogen checks that Create can supply each column the model requires. Keys, timestamps, nullable columns and columns with model defaults need no extra coverage.

A requirement that can disappear behind a condition doesn't guarantee a value. For example, a missing SKU produces this diagnostic.

```text
a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

### Initial value [#default]

Import `HasOptions` for `ProductStatus::options`. `Select::default` selects Draft on Create and supplies it when the request omits the writable status.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/17]{meta='title="src/admin/resources/products.rs"'}

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### Initial value from the user [#default_with]

`DateTimePicker::default_with` takes a callback over the panel user. This one ignores the user and reads the clock for `Order::placed_at`. An incompatible return value causes a server error.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/18]{meta='title="src/admin/resources/orders.rs"'}

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Hide and disable

Operation-hidden, disabled and read-only fields skip validation and writes. Edit keeps the stored value. A field default can't fill an excluded column on Create. Use a model default, server assignment or resource hook. Protect private data with an ability.

### Excluded operation [#hidden_on]

`hidden_on` leaves the shipment date off Create. A submitted date can't restore it to that operation.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/19]{meta='title="src/admin/resources/orders.rs"'}

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_on)

### Included operations [#visible_on]

Repeat `visible_on` to list all allowed operations. This order number appears on Create and View alone.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/20]{meta='title="src/admin/resources/orders.rs"'}

[`visible_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.visible_on)

### Disabled control [#disabled]

`disabled` leaves the SKU visible but inactive. A default can still affect what Create displays.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/21]{meta='title="src/admin/resources/products.rs" preview="A disabled SKU input holding AUD-1001, on a clear surface with a dashed border."'}

[`disabled` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled)

### Operation-specific disabling [#disabled_on]

The customer select shows names through `Customer::name`. `disabled_on` prevents reassignment on Edit.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/22]{meta='title="src/admin/resources/orders.rs" preview="A disabled Customer id select showing Ethan Carter on the order’s edit page."'}

[`disabled_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled_on)

### Read-only value [#read_only]

`read_only` shows the dollar total and preserves it even if the request includes a different total.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/23]{meta='title="src/admin/resources/orders.rs" preview="A read-only Total input with a $ prefix holding 378.00, on a clear surface with a dashed border."'}

[`read_only` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.read_only)

## Focus

Choose the control the user needs first. A failed submission can move focus to a field with an error.

### Initial focus [#autofocus]

`autofocus` requests focus for the product name on open. The first visible field requesting focus receives it.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/24]{meta='title="src/admin/resources/products.rs"'}

[`autofocus` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autofocus)

## Place in the grid

Set the number of columns on the [parent layout](../layouts/compose.md). Fixed settings apply at every width. `Responsive` settings follow the container.

### Grid span [#column_span]

In a two-column order form, number and total each occupy one column. The three-row notes field spans both.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/25]{meta='preview="Number 10263 and Total $378.00 share a row, with Notes spanning both columns below."'}

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span)

### Full grid row [#column_span_full]

`column_span_full` puts notes below number and shipping country. Notes keep the entire row if the number of columns changes.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/26]{meta='preview="Number and Shipping country share a row above a Notes textarea spanning the full grid."'}

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span_full)

### Starting grid column [#column_start]

Columns start at one. This three-column form starts the total in column three, leaving a gap after the number. Shipping country fills the next row.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/27]{meta='preview="Number 10263 starts in column one and Total $378.00 in column three, with a gap between them."'}

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_start)

### Visual grid order [#column_order]

A negative order puts the total before unordered controls. A positive order would put it after them. Keyboard navigation and screen readers follow declaration order.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/28]{meta='preview="Total $378.00 appears before Number 10263, followed by Shipping country on the next row."'}

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_order)

## Actions beside a field

[Form actions](form-actions.md) work on unsaved values. Any field can put a button beside its hint. Text inputs also have prefix and suffix positions.

### Server action beside the hint [#hint_action]

`UseCustomerCountry` implements `FormAction<Order>`. Its `authorize` permits the action and `handle` looks up the customer in `FormState<Order>`. Add the shipping country input shown here alongside a customer select so the action has an ID to read.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/29]{meta='title="src/admin/resources/orders.rs"'}

[`hint_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_action)

### Browser action beside the hint [#hint_client_action]

Place the slug field alongside a product name input. `ClientAction::set` runs `Derive::Slug` on that name when the user presses **Generate from name**. The save still validates the generated value.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/30]{meta='title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."'}

[`hint_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_client_action)

## The panel's form defaults

`Panel::form_defaults` sets defaults during a request. Text usually trims and time controls show seconds. This `panel` function keeps `AdminPolicy::view_panel` as the access check and hides seconds across the panel.

::include[../../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/31]{meta='title="src/admin/mod.rs"'}

`without_trim` and `live_validation` change the other defaults. Explicit field settings win. Outside a request, forms use `FormDefaults::new()`.

## Testing

This [form test](../testing/forms.md) imports the registered `ProductResource`. An admin submits a name, slug, decimal price and category without a SKU. The JSON response must be `422` and include an error for `sku`.

::include[../../../rust/examples/shop/docs/forms/tests/samples/field_basics.rs#forms/field-basics/32]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Form actions](form-actions.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
