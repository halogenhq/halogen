---
title: Form actions
description: Use form actions to change values before saving.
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

Place an action beside a field or group actions in a row with `FormActions`. Use `FormAction` for a server lookup. A `ClientAction` can work with values the browser already has.

## Usage

Implement `halogen::action::FormAction<Order>` for `UseCustomerCountry`. Its map-pin button looks up the selected customer. The handler sets the shipping country or returns `422` with **Choose the customer first.**

::include[../../../rust/examples/shop/docs/forms/src/form_actions.rs#forms/form-actions/1]{meta='title="src/admin/actions/use_customer_country.rs"'}

Import `UseCustomerCountry` from `crate::admin::actions`. Add this shipping input alongside the customer select in your order form. `suffix_action` places the button inside the input and uses the action label as its tooltip.

::include[../../../rust/examples/shop/docs/forms/src/form_actions.rs#forms/form-actions/2]{meta='title="src/admin/resources/orders.rs"'}

**Binds to:** the model or input type of the form. The user saves the resulting changes with the rest of the form.

**Compiles only on:** an action implementing `FormAction<M>` for the same `M` as `Form<M>`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Hint position](#positions) | `hint_action` | `FormAction` type | Show a button beside the hint. |
| [Input position](#positions) | `prefix_action`, `suffix_action` | `FormAction` type | Put the button inside a text input. |
| [Action row](#actions) | `FormActions::new().add` | `FormAction` type | Start a row of server actions. |
| [Browser controls](#client-actions) | `FormActions::add_client` | `ClientAction<M>` | Run a local operation. |
| [Placement](#actions) | `column_span`, `column_start`, `column_order` | Fixed or responsive values | Position the row in the grid. |

See [Field basics](field-basics.md) for the containing field and [Action definitions](../actions/reference.md) for trigger options.

## Server action contract [#formaction]

The action defines its user, button, access check and response to a press.

### Panel user [#type-user]

Set `type User` to the panel user passed to both callbacks. A mismatch stops boot.

### Trigger definition [#definition]

`definition` takes and returns `ActionDefinition<(), ()>`. Visibility and disabling callbacks receive `&()`. A confirmation can have a heading and description. Input schemas, fill callbacks, footer actions and key bindings panic during construction. Rate limits count runs per user and record.

### Authorization [#authorize]

`authorize` receives the record on Edit and `None` on Create or a schema page. The example delegates to `OrderPolicy::update` or `OrderPolicy::create` accordingly. A request needs both the page's save grant and the action's grant. Denied buttons stay hidden unless a tooltip or notification explains the denial.

### State changes [#handle]

`handle` takes mutable `FormState<Order>` and returns `laravel::Result<ActionResult>`. `ActionResult::none()` sends the changes alone. You can also send a notification or redirect. Client errors produce a danger toast. Validation failures show the first message and preserve input.

### Supported form contexts [#where-a-form-runs-its-actions]

Resource forms use `{panel}/{resource}/form-actions/{name}`. A [nested resource](../../resources/relation-managers.md#nested-resources) uses `{panel}/{parent}/{parent_key}/{resource}/form-actions/{name}` and checks the parent's `view` first. Edit resolves the record within scope. A schema page with `submit` uses `{panel}/{page}/form-actions/{name}`.

A hook can read visible fields and return changes to editable fields. Duplicate names and server actions in modals, relation managers, record pages or dashboard filters stop boot. Server actions inside items panic during construction. Use client actions there.

[`FormAction` API](https://docs.rs/halogen/latest/halogen/action/trait.FormAction.html)

## Positions [#positions]

Place a button by any field's hint or at either end of a text input. Sections take header and footer rows. Callouts take footer and control actions. Hiding the field or layout hides its buttons.

## Action rows [#actions]

Place `FormActions::new()` in the order form beside the fields for the number, customer and shipping country. The row spans the form. Give `add` a server action type and `add_client` a browser action to copy the order number.

::include[../../../rust/examples/shop/docs/forms/src/form_actions.rs#forms/form-actions/3]

Use a fixed or responsive column span, start or order to place the row.

[`FormActions` API](https://docs.rs/halogen/latest/halogen/form/struct.FormActions.html)

## Client actions

Client actions run without a request. Saving their changes still checks access, rules and the record version.

### Filling a value [#clientactionset]

Place this slug input beside `Product::name`. **Generate from name** runs `Derive::Slug` on demand. The button is disabled when the destination can't change and absent on View.

::include[../../../rust/examples/shop/docs/forms/src/form_actions.rs#forms/form-actions/4]{meta='preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."'}

### Copying a value [#clientactioncopy]

The SKU input supplies its own source. `ClientAction::copy` puts the current value on the clipboard and confirms success with a toast.

::include[../../../rust/examples/shop/docs/forms/src/form_actions.rs#forms/form-actions/5]{meta='preview="A SKU input holding AUD-1001 with a copy button inside the end of its box."'}

### Trigger presentation [#the-trigger]

The label determines the kebab-case name. Set `label`, `icon`, `color` or `tooltip` and choose `button`, `link` or `icon_button`. An icon button retains its accessible label. Repeater `extra_item_actions` use the current item's values.

[`ClientAction` API](https://docs.rs/halogen/latest/halogen/action/struct.ClientAction.html)

## Testing

This [action test](../testing/actions.md) creates a customer in Portugal. It calls `UseCustomerCountry` as staff and checks the returned country. A second call without a customer must fail with `422`.

::include[../../../rust/examples/shop/docs/forms/tests/samples/form_actions.rs#forms/form-actions/6]{meta='title="tests/orders.rs"'}

Use `record(key)` to test Edit. The assertion checks the response before any save.

## See also

- How-to: [React to input on the server](live-fields.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test actions](../testing/actions.md)
