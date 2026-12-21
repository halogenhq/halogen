---
title: Field basics
description: Set labels, defaults, visibility and placement, collect extra input and add actions to a form.
type: reference
related:
  - forms/setters
  - forms/expressions
  - forms/validation
  - users-and-access/authorization
---

A field binds a control to a value and tells the panel how to present it and when to accept input.

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/1]{meta='title="src/admin/resources/products.rs" preview="A product form: Name with a blue Shown on the store hint, SKU AUD-1001 with helper text and an 8 / 32 count, Stock 25 units."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/1]{meta='title="admin/products.go"'}

## Common options

Use the [setter grammar](setters.md) to choose a fixed value, an operation, an expression or an ability. Each field exposes the settings it supports.

| Option | Rust | Go | Does |
|---|---|---|---|
| Label | `label`, `hidden_label`, `inline_label` | `Label`, `HiddenLabel`, `InlineLabel` | Replace the column label, keep it for assistive technology alone or place it beside the control. |
| Guidance | `placeholder`, `helper_text` | `Placeholder`, `HelperText` | Suggest an example while empty or show persistent help. |
| Hint | `hint`, `hint_color`, `hint_icon`, `hint_icon_tooltip` | `Hint`, `HintColor`, `HintIcon`, `HintIconTooltip` | Add text, color, an icon or a tooltip beside the label. |
| Extra content | `after_label`, `below_content` | `AfterLabel`, `BelowContent` | Place text, an icon or a count beside the label or below the input. |
| Required | `required`, `required_on`, `required_when` | `Required`, `RequiredOn`, `RequiredWhen` | Require a value always, for an operation or under a condition. |
| Mark | `without_required_mark` | `WithoutRequiredMark` | Hide the asterisk while keeping the rule. |
| Create value | `default`, `default_with` | `Default`, `DefaultFunc` | Supply a constant or compute a default for the user. Create also uses it for an omitted writable field. |
| Operations | `hidden_on`, `visible_on` | `HiddenOn`, `VisibleOn` | Exclude the field on named operations or show it only there. |
| Conditions | `hidden_when`, `visible_when`, `dehydrated_when_hidden` | `HiddenWhen`, `VisibleWhen`, `DehydratedWhenHidden` | Control visibility and whether an expression-hidden field still submits. |
| Disabled | `disabled`, `disabled_on`, `disabled_when` | `Disabled`, `DisabledOn`, `DisabledWhen` | Show the control but exclude it from writes. |
| Read only | `read_only` | `ReadOnly` | Display the value without accepting changes. |
| Access | `visible_for`, `editable_for` | `VisibleFor`, `EditableFor` | Require a policy ability to see or edit the value. |
| Focus | `autofocus` | `Autofocus` | Start the cursor here. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | Span grid columns or take the full row. |
| Placement | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | Set the starting column or visual order. Negative orders come first. |

Use :rust[`Text::markdown`]:go[`form.Markdown`] in help or hints. For extra content use :rust[`Slot::text`, `Slot::icon` or `Slot::character_count`]:go[`NewTextSlot`, `NewIconSlot` or `NewCharacterCountSlot`].

Keep a meaningful label even if a section supplies the visible heading. A placeholder disappears as the user types. Put instructions the user will still need in helper text.

<details>
<summary>Labels, alignment and help</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/2]{meta='title="src/admin/resources/orders.rs" preview="A text input labelled Order number in place of the column’s name, holding the order’s number 10263."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/3]{meta='preview="A Product name section containing Aria Wireless Headphones in an input without a visible field label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/4]{meta='title="src/admin/resources/customers.rs" preview="A Phone input with its label set to the left of the box, holding Ethan Carter’s number +1 415 555 0142."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/5]{meta='preview="An empty Phone input showing the placeholder +1 555 0100."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/6]{meta='title="src/admin/resources/products.rs" preview="A Stock input holding 25 with the helper text Reordered below 10 units under the box."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/6]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Hints, tooltips and character counts</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/7]{meta='title="src/admin/resources/orders.rs" preview="A Shipping country input holding United States, with the hint Where the parcel goes at the end of its label row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/7]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/8]{meta='title="src/admin/resources/orders.rs" preview="A Number input holding 10263, with a lock icon and the hint Set by the store at the end of its label row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/9]{meta='title="src/admin/resources/products.rs" preview="A Price input holding 249.00, with an amber Includes tax hint at the end of its label row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/9]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/10]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/10]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/11]{meta='preview="A Name input holding Aria Wireless Headphones with a gray globe icon and Public after its label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/11]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/12]{meta='title="src/admin/resources/products.rs" preview="A SKU input holding AUD-1001 with a character count of 8 / 32 under the box."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/12]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Requirements and Create defaults</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/13]{meta='title="src/admin/resources/customers.rs" preview="A Name input with a required asterisk after its label, holding Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/13]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/14]{meta='title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 on the order’s edit page, with no required mark on its label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/14]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/15]{meta='title="src/admin/resources/categories.rs" preview="A Name input holding Headphones, with no asterisk on its label although the category’s name is required."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/field-basics/15]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/17]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/17]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/18]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/18]{meta='title="admin/orders.go"'}

</details>

<details>
<summary>Operations, read-only values and focus</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/19]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/20]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/20]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/21]{meta='title="src/admin/resources/products.rs" preview="A disabled SKU input holding AUD-1001, on a clear surface with a dashed border."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/21]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/22]{meta='title="src/admin/resources/orders.rs" preview="A disabled Customer id select showing Ethan Carter on the order’s edit page."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/22]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/23]{meta='title="src/admin/resources/orders.rs" preview="A read-only Total input with a $ prefix holding 378.00, on a clear surface with a dashed border."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/23]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/24]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/24]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Grid placement</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/25]{meta='preview="Number 10263 and Total $378.00 share a row, with Notes spanning both columns below."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/25]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/26]{meta='preview="Number and Shipping country share a row above a Notes textarea spanning the full grid."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/26]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/27]{meta='preview="Number 10263 starts in column one and Total $378.00 in column three, with a gap between them."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/27]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/28]{meta='preview="Total $378.00 appears before Number 10263, followed by Shipping country on the next row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/28]{meta='title="admin/orders.go"'}

</details>

### Set defaults across the panel

Use :rust[`form_defaults` with `FormDefaults`]:go[`FormDefaults` with `halogen.NewFormDefaults()`] to change trimming, seconds or live validation. Set :rust[`without_trim`, `without_seconds` or `live_validation`]:go[`WithoutTrim`, `WithoutSeconds` or `LiveValidation`] there. A field can override the panel setting.

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/31]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/panel.go#forms/field-basics/31]{meta='title="admin/panel.go"'}

## Hidden [#hidden]

Use :rust[`Hidden::fill_on_create`]:go[`NewHidden` with `FillOnCreateFunc`] to assign the user who took an order. The server supplies the value on Create and preserves it on Edit.

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-1]{meta='title="admin/orders.go"'}

:::warning
An ordinary :rust[`Hidden::new`]:go[`form.NewHidden`] value travels through the browser. Users can change it. Use [field authorization](../users-and-access/authorization.md) to control access.
:::

<details>
<summary>Carry a value through the browser</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-3]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-3]{meta='title="admin/orders.go"'}

</details>

## Extra inputs [#extra-inputs]

For a decision that affects the save without belonging to the record, give the form a separate input type.

:::rust
Derive `halogen::Input` and declare `input = OrderInput` on the resource. Bind its fields alongside the model columns and take the input in a hook.
:::

:::go
Use `FormWithExtra` to receive the input probe alongside the model. Read `form.Extra[OrderInput](ctx)` inside a hook for this form.
:::

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/orders.go#forms/field-basics/extra-inputs-1]{meta='title="admin/orders.go"'}

To prefill an extra input on Edit, set it in :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]. For an omitted checkbox, give its input type a safe default. Use :rust[`before_create` or `before_save`]:go[`BeforeCreate` or `BeforeSave`] for decisions that should run before the write.

<details>
<summary>Ask for confirmation twice</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/customers.go#forms/field-basics/extra-inputs-2]{meta='title="admin/customers.go"'}

</details>

## Form actions [#form-actions]

Use a server action to look up a customer's country and fill it into the order. Authorize the action for the record or the Create page. The change remains in form state until the user saves.

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-1]{meta='title="src/admin/actions/use_customer_country.rs"'}

::include[../../go/examples/shop/admin/use_customer_country.go#forms/field-basics/form-actions-1]{meta='title="admin/use_customer_country.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/admin/orders.go#forms/field-basics/form-actions-2]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Trigger | `button`, `link`, `icon_button`, `tooltip` | `Button`, `Link`, `IconButton`, `Tooltip` | Show a button, link or icon and supply a tooltip. |
| Denial | `authorization_tooltip`, `authorization_notification` | `AuthorizationTooltip`, `AuthorizationNotification` | Explain a denied action by tooltip or notification. |
| Confirmation | `requires_confirmation`, `modal_heading`, `modal_description` | `RequiresConfirmation`, `ModalHeading`, `ModalDescription` | Ask before running and explain the result. |
| Throttle | `rate_limit` | `RateLimit` | Limit repeated runs. |
| Hint | `hint_action`, `hint_client_action` | `HintAction` | Place an action beside the label. |
| Affix | `prefix_action`, `suffix_action`, `prefix_client_action`, `suffix_client_action` | `PrefixAction`, `SuffixAction` | Place an action at either end of a supporting control. |
| Row | `FormActions::new`, `add`, `add_client` | `NewActions` | Group actions among the fields. |
| Local changes | `ClientAction::set`, `ClientAction::copy` | `NewSetClientAction`, `NewCopyClientAction` | Derive a value or copy it to the clipboard in the browser. |

Use :rust[`FormAction`]:go[`action.NewFormAction`] on a resource form or a schema page that submits. Set the trigger in :rust[`definition`]:go[`Definition`], check access in :rust[`authorize`]:go[`Authorize`] and change state in :rust[`handle`]:go[`Handle`]. The action can request confirmation. It can't collect another input form or register key bindings.

:::rust
Use `visible_with` and `disabled_with` for trigger state. These callbacks receive `&()`. Check record-specific access in `authorize`.
:::

:::go
Use `Authorize` for record-specific access. Form actions reject `VisibleFunc`, `DisabledFunc`, `ModalHeadingFunc` and `ModalDescriptionFunc` at boot. Give the confirmation a fixed heading and description.
:::

<details>
<summary>Hint actions, action rows and clipboard controls</summary>

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/29]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/29]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics.rs#forms/field-basics/30]{meta='title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/30]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-3]

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-3]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-4]{meta='preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-5]{meta='preview="A SKU input holding AUD-1001 with a copy button inside the end of its box."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-5]{meta='title="admin/products.go"'}

</details>
