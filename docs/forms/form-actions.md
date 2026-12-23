---
title: Form Actions
description: Put a button beside a field or between fields to copy a value, fill an input or look up a record.
type: reference
related:
  - forms/fields
  - forms/conditional-fields
  - actions/index
  - actions/modals
api:
  rust: halogen::action::FormAction
  go: halogenhq.dev/halogen/action.FormAction
---

## Introduction

A form action lets your team do something with the values in a form before saving it. For example, you may put a button at the end of a product code to copy it to the clipboard.

Use :rust[`ClientAction::copy`]:go[`action.NewCopyClientAction`]:php[`ClientAction::copy`] to choose the value to copy and :rust[`suffix_client_action`]:go[`SuffixAction`]:php[`suffixAction`] to place the button:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-5]{meta='title="src/admin/resources/products.rs" preview="A copy button at the end of the input holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-5]{meta='title="app/Admin/ProductResource.php"'}

The browser can copy the code without asking the server. If you need to look up a record, you may [run the action on the server](#running-an-action-on-the-server).

## Filling a field from another field

Suppose you want to fill a product's slug only when someone clicks “Generate from name”. The form already has a Name input to read from.

Pass the label, the field to fill, the field to read and the transformation to :rust[`ClientAction::set`]:go[`action.NewSetClientAction`]:php[`ClientAction::set`]. Use :rust[`link`]:go[`Link`]:php[`link`] to show a text link and :rust[`hint_client_action`]:go[`HintAction`]:php[`hintAction`] to place it beside the label:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-4]{meta='title="src/admin/resources/products.rs" preview="A Generate from name link beside the Slug label above aria-headphones, with Aria Wireless Headphones in the Name input."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-4]{meta='title="app/Admin/ProductResource.php"'}

Your team may still edit the slug after generating it. Halogen checks the value when the form is saved.

If you want the slug to follow the name as someone types, use a [derived value](text-input.md#filling-one-field-from-another).

### Placing an action inside the input

To show the same action at the end of a text input, give it an icon using :rust[`icon`]:go[`Icon`]:php[`icon`] and pass it to :rust[`suffix_client_action`]:go[`SuffixAction`]:php[`suffixAction`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/23]{meta='title="src/admin/resources/products.rs" preview="A Name input holding Aria Wireless Headphones and a wand button at the end of the Slug input."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/generate_slug.go#forms/text-input/23]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/text-input/23]{meta='title="app/Admin/ProductResource.php"'}

To put a copy button before the product code, use :rust[`prefix_client_action`]:go[`PrefixAction`]:php[`prefixAction`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/30]{meta='title="src/admin/resources/products.rs" preview="A Copy SKU button before the product code AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/30]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/30]{meta='title="app/Admin/ProductResource.php"'}

## Running an action on the server

Suppose your team chooses a customer while taking an order. You may give them a button that looks up the customer and fills the shipping country.

Use a server action on a resource's create or edit form, or on a schema page that submits a form. :rust[Implement `FormAction` for the model the form edits.]:go[Implement `action.Form` for the model the form edits.]:php[Extend `FormAction` and name the model that the form edits in `$model`.]

In :rust[`definition`]:go[`Definition`]:php[`definition`], use :rust[`label`]:go[`Label`]:php[`label`] to name the action and :rust[`icon`]:go[`Icon`]:php[`icon`] to choose its icon. Use :rust[`icon_button`]:go[`IconButton`]:php[`iconButton`] to show the icon alone. :rust[Halogen calls `authorize` with the record on the edit page and `None` on the create page.]:go[Halogen calls `Authorize` with the record on the edit page and `nil` on the create page.]:php[Anyone who may save the form may run the action. To ask the policy too, return the name of an ability from `ability`, as the [next example](#asking-for-confirmation) does.]

In :rust[`handle`]:go[`Handle`]:php[`handle`], use :rust[`get`]:go[`Get`]:php[`get`] to read the selected customer ID from the form and :rust[`set`]:go[`Set`]:php[`set`] to fill the shipping country:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-1]{meta='title="src/admin/actions/use_customer_country.rs"'}

::include[../../go/examples/shop/admin/use_customer_country.go#forms/field-basics/form-actions-1]{meta='title="admin/use_customer_country.go"'}

::include[../../php/examples/shop/docs/app/Forms/UseCustomerCountry.php#forms/field-basics/form-actions-1]{meta='title="app/Admin/Actions/UseCustomerCountry.php"'}

If there's no customer to look up, the action asks your team to choose one first. Otherwise, the country appears in the form straight away. The order changes in the database only when someone saves it.

### Adding the action to a field

Add a [customer picker](relationship-select.md) to the order form first. :rust[Pass the action type to `suffix_action` to put the button at the end of the shipping country input:]:go[Wrap the action in `action.NewFormAction` and pass it to `SuffixAction` on the shipping country input:]:php[Pass the action's class to `suffixAction` to put the button at the end of the shipping country input:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-2]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button at the end of an empty Shipping country input."'}

::include[../../go/examples/shop/admin/orders.go#forms/field-basics/form-actions-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-2]{meta='title="app/Admin/OrderResource.php"'}

If you prefer the button beside the field's label, use :rust[`hint_action`]:go[`HintAction`]:php[`hintAction`] instead:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/29]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button beside the Shipping country label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/29]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/29]{meta='title="app/Admin/OrderResource.php"'}

Choose one place for each action. Halogen uses the action's name to find it when someone clicks the button.

## Asking for confirmation

Use :rust[`requires_confirmation`]:go[`RequiresConfirmation`]:php[`requiresConfirmation`] if you'd like your team to confirm a change. You may explain what will happen using :rust[`modal_heading`]:go[`ModalHeading`]:php[`modalHeading`] and :rust[`modal_description`]:go[`ModalDescription`]:php[`modalDescription`].

For example, the shop asks for confirmation before converting a product code to uppercase. Use :rust[`button`]:go[`Button`]:php[`button`] to show the action as a button and :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`] to explain it. The :rust[`prefix_action`]:go[`PrefixAction`]:php[`prefixAction`] method places the button before the code:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/22]{meta='title="src/admin/actions/normalize_sku.rs" preview="A confirmation asking Capitalize the SKU? above the product code aud-1001."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/normalize_sku.go#forms/text-input/22]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/NormalizeSku.php#forms/text-input/22]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/text-input/22]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`rate_limit`]:go[`RateLimit`]:php[`rateLimit`] call limits how often the action may run. Here the limit is 30 times an hour.

To check who is running the action, use :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`]:php[`requiresPasswordConfirmation`]. If the user hasn't [confirmed their identity](../users/profile.md#password-confirmation) recently, Halogen asks them to do that first:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/password]{meta='title="src/admin/actions/normalize_sku.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/password]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/Password/NormalizeSku.php#forms/form-actions/password]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

A form action may ask for confirmation, but it can't open a second form or register keyboard shortcuts. It also can't run on a queue, update a table row early or require a record version. For any of these, use a [record action](../actions/modals.md).

## Explaining why an action is unavailable

By default, Halogen hides an action the user may not run. The :rust[`authorization_tooltip`]:go[`AuthorizationTooltip`]:php[`authorizationTooltip`] call above keeps the button visible and shows the reason for the denial in a tooltip. Give the denial a message, or set one with :rust[`authorization_message`]:go[`AuthorizationMessage`]:php[`authorizationMessage`] for a policy that only answers no. Without either, the button stays hidden.

:::rust
To control when the button appears or is disabled, use `visible_with` and `disabled_with`. Both functions receive `&()`. Check access to the record in `authorize`.
:::

:::go
Check access to the record in `Authorize`. Halogen rejects `VisibleFunc`, `DisabledFunc`, `ModalHeadingFunc` and `ModalDescriptionFunc` on a form action when the panel starts. Use a fixed heading and description.
:::

:::php
Check access to the record in the policy's method. On the create page there's no record, so an action whose method takes one is hidden there. Halogen rejects `visibleUsing`, `disabledUsing`, `modalHeadingUsing` and `modalDescriptionUsing` on a form action when the panel starts. Use a fixed heading and description.
:::

If you'd prefer to show the message when someone clicks the button, use :rust[`authorization_notification`]:go[`AuthorizationNotification`]:php[`authorizationNotification`] in your definition:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/availability]{meta='title="src/admin/actions/normalize_sku.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/availability]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/Availability/NormalizeSku.php#forms/form-actions/availability]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

## Placing actions in a row

If an action belongs to several fields, you may give it a row of its own. :rust[Start with `FormActions::new`. Use `add` for a server action and `add_client` for one the browser runs.]:go[Pass both kinds of action to `form.NewActions` in the order you want them to appear.]:php[Pass both kinds of action to `Halogen\Form\Actions::make` in the order you want them to appear.]

For example, you may put these actions below the order number, customer and shipping country:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-3]{meta='title="src/admin/resources/orders.rs" preview="Number, Customer and Shipping country above a row with the map pin button and a Copy order number button."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-3]{meta='title="app/Admin/OrderResource.php"'}

In a form, the row spans all columns by default. You may use :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`] to choose its width, :rust[`column_start`]:go[`ColumnStart`]:php[`columnStart`] to choose the first column and :rust[`column_order`]:go[`ColumnOrder`]:php[`columnOrder`] to move it. For example, you may place a copy button in the second column beside the order number:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/columns]{meta='title="src/admin/resources/orders.rs" preview="The Number input holding 10263 with Copy order number in the second column."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/columns]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/form-actions/columns]{meta='title="app/Admin/OrderResource.php"'}

:::go
You may also use `ResponsiveColumnSpan` or `ColumnSpanFull` as you would [on a field](fields.md#arranging-fields-in-columns).
:::

:::php
You may also pass an array of widths to `columnSpan`, or use `columnSpanFull`, as you would [on a field](fields.md#arranging-fields-in-columns).
:::

### Showing the row when it's useful

The country button can't do anything until your team chooses a customer. :rust[Put the row in a [group](layout.md) and give the group a [condition](conditional-fields.md) using `visible_when`:]:go[Give the row a [condition](conditional-fields.md) using `VisibleWhen` to show it only then:]:php[Give the row a [condition](conditional-fields.md) using `visibleWhen` to show it only then:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/visibility]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/visibility]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/form-actions/visibility]{meta='title="app/Admin/OrderResource.php"'}

To hide the row while a condition holds, use :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`]. To leave it off particular pages, use :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`].

## Available methods

See [actions](../actions/index.md) for the methods that customize a trigger and [conditional fields](conditional-fields.md) for the other changes you may make to form state.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Server action | `FormAction` | `NewFormAction` | `FormAction` | Run an action on the current form values. |
| Definition | `definition`, `authorize`, `handle` | `Definition`, `Authorize`, `Handle` | `definition`, `ability`, `handle` | Describe the action, check access and run it. |
| Values | `get`, `set` | `Get`, `Set` | `get`, `set` | Read and update the form. |
| Browser action | `ClientAction::copy`, `ClientAction::set` | `NewCopyClientAction`, `NewSetClientAction` | `ClientAction::copy`, `ClientAction::set` | Copy a value or fill a field without a request. |
| Label row | `hint_action`, `hint_client_action` | `HintAction` | `hintAction` | Place an action beside the hint. |
| Start of input | `prefix_action`, `prefix_client_action` | `PrefixAction` | `prefixAction` | Place an action before the value. |
| End of input | `suffix_action`, `suffix_client_action` | `SuffixAction` | `suffixAction` | Place an action after the value. |
| Trigger | `label`, `icon`, `button`, `link`, `icon_button`, `tooltip` | `Label`, `Icon`, `Button`, `Link`, `IconButton`, `Tooltip` | `label`, `icon`, `button`, `link`, `iconButton`, `tooltip` | Choose how the action appears. |
| Availability | `visible_with`, `disabled_with` | Use `Authorize` for access. | Use `ability` for access. | Show or disable the trigger in Rust. |
| Denial | `authorization_tooltip`, `authorization_notification` | `AuthorizationTooltip`, `AuthorizationNotification` | `authorizationTooltip`, `authorizationNotification` | Explain a denial in a tooltip or notification. |
| Denial message | `authorization_message` | `AuthorizationMessage` | `authorizationMessage` | Explain a denial that has no message. |
| Confirmation | `requires_confirmation`, `modal_heading`, `modal_description` | `RequiresConfirmation`, `ModalHeading`, `ModalDescription` | `requiresConfirmation`, `modalHeading`, `modalDescription` | Ask before making a change. |
| Identity | `requires_password_confirmation` | `RequiresPasswordConfirmation` | `requiresPasswordConfirmation` | Ask who is running the action. |
| Frequency | `rate_limit` | `RateLimit` | `rateLimit` | Limit repeated runs. |
| Row | `FormActions::new`, `add`, `add_client` | `NewActions` | `Actions::make` | Group actions between fields. |
| Row visibility | `hidden_on`, `visible_when`, `hidden_when` on a group | `HiddenOn`, `VisibleWhen`, `HiddenWhen` | `hiddenOn`, `visibleWhen`, `hiddenWhen` | Hide the row on a page or under a condition. |
| Grid | `column_span`, `column_start`, `column_order` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Place the row in a grid. |
