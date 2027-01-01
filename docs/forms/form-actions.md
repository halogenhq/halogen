---
title: Form Actions
description: Put a button beside a field or between fields to copy a value, fill an input or look up a record.
---

## Introduction

A form action is a button that works with the values in a form before anyone saves it. For example, you may put a button at the end of a product code that copies it to the clipboard.

Use :rust[`ClientAction::copy`]:go[`action.NewCopyClientAction`]:php[`ClientAction::copy`] to choose the value to copy, and :rust[`suffix_client_action`]:go[`SuffixAction`]:php[`suffixAction`] to place the button:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-5]{meta='title="src/admin/resources/products.rs" preview="A copy button at the end of the input holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/resource.go#forms/field-basics/form-actions-5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/FormActions/ProductResource.php#forms/field-basics/form-actions-5]{meta='title="app/Admin/ProductResource.php"'}

This action runs in the browser, without a request. If you need to look something up, [run the action on the server](#running-an-action-on-the-server).

## Filling a field from another field

Suppose your team should be able to fill in a product's slug from its name with one click. Pass the label, the field to fill, the field to read and the change to make to :rust[`ClientAction::set`]:go[`action.NewSetClientAction`]:php[`ClientAction::set`].

The :rust[`link`]:go[`Link`]:php[`link`] method shows the action as a text link, and :rust[`hint_client_action`]:go[`HintAction`]:php[`hintAction`] places it at the other end of the label's row:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-4]{meta='title="src/admin/resources/products.rs" preview="A Generate from name link beside the Slug label above aria-headphones, with Aria Wireless Headphones in the Name input."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-4]{meta='title="app/Admin/ProductResource.php"'}

Your team may still edit the slug afterwards. Halogen checks it when the form is saved. To fill in the slug as someone types the name, use a [derived value](text-input.md#filling-one-field-from-another) instead.

### Placing an action inside the input

To show the same action at the end of the input, give it an icon using :rust[`icon`]:go[`Icon`]:php[`icon`] and pass it to :rust[`suffix_client_action`]:go[`SuffixAction`]:php[`suffixAction`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/23]{meta='title="src/admin/resources/products.rs" preview="A Name input holding Aria Wireless Headphones and a wand button at the end of the Slug input."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/generate_slug.go#forms/text-input/23]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/text-input/23]{meta='title="app/Admin/ProductResource.php"'}

To put an action before the value, use :rust[`prefix_client_action`]:go[`PrefixAction`]:php[`prefixAction`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/30]{meta='title="src/admin/resources/products.rs" preview="A Copy SKU button before the product code AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/30]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/30]{meta='title="app/Admin/ProductResource.php"'}

## Running an action on the server

Suppose your team chooses a customer while taking an order. You may give them a button that looks up the customer and fills in the shipping country.

:rust[Implement `FormAction` for the model that the form edits.]:go[Implement `action.Form` for the model that the form edits.]:php[Extend `FormAction`, with the model that the form edits in its `@extends` line.] The action has three parts:

- :rust[`definition`]:go[`Definition`]:php[`definition`] describes the button. Set its name using :rust[`label`]:go[`Label`]:php[`label`] and its icon using :rust[`icon`]:go[`Icon`]:php[`icon`]. The :rust[`icon_button`]:go[`IconButton`]:php[`iconButton`] method shows the icon alone.
- :rust[`authorize` decides who may run the action. It receives the record on the edit page and `None` on the create page.]:go[`Authorize` decides who may run the action. It receives the record on the edit page and `nil` on the create page.]:php[`ability` is optional. By default, anyone who may save the form may run the action. To ask the policy too, return the name of one of its abilities, as the [next example](#asking-for-confirmation) does.]
- :rust[`handle`]:go[`Handle`]:php[`handle`] does the work. Read a field using :rust[`get`]:go[`Get`]:php[`get`] and change one using :rust[`set`]:go[`Set`]:php[`set`].

:rust[The `Input` of an action that asks for nothing is `()`.]:go[The last type of an action that asks for nothing is `struct{}`.]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-1]{meta='title="src/admin/actions/use_customer_country.rs"'}

::include[../../go/examples/shop/admin/use_customer_country.go#forms/field-basics/form-actions-1]{meta='title="admin/use_customer_country.go"'}

::include[../../php/examples/shop/docs/app/Forms/UseCustomerCountry.php#forms/field-basics/form-actions-1]{meta='title="app/Admin/Actions/UseCustomerCountry.php"'}

If nobody chose a customer yet, the action asks your team to do so first. Otherwise the country appears in the form straight away. The order itself only changes when someone saves the form.

You may run server actions on the create and edit pages of a resource, and on a [page of your own](../panels/custom-pages.md) that submits a form.

### Adding the action to a field

:rust[Pass the type of the action to `suffix_action` to put its button at the end of an input:]:go[Wrap the action in `action.NewFormAction` and pass it to `SuffixAction` to put its button at the end of an input:]:php[Pass the class of the action to `suffixAction` to put its button at the end of an input:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-2]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button at the end of an empty Shipping country input."'}

::include[../../go/examples/shop/admin/orders.go#forms/field-basics/form-actions-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-2]{meta='title="app/Admin/OrderResource.php"'}

To put the button in the label's row instead, use :rust[`hint_action`]:go[`HintAction`]:php[`hintAction`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/29]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter in the Customer select and a map pin button beside the Shipping country label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/29]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/29]{meta='title="app/Admin/OrderResource.php"'}

Place each action once in a form. Halogen finds an action by its name, so the panel doesn't start if two of them have the same one.

## Asking for input

Some actions need an answer first. For example, your team may write a product code as a department and a number, which the shop puts together. Give the action fields using :rust[`schema`]:go[`Schema`]:php[`schema`], as you would for a [record action](../actions/modals.md#collecting-input). A click opens them in a modal:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/input]{meta='title="src/admin/actions/compose_sku.rs" preview="A Compose the SKU dialog over the form, with a Department and a Number input and a Fill in the SKU button."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/compose_sku.go#forms/form-actions/input]{meta='title="admin/compose_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/ComposeSku.php#forms/form-actions/input]{meta='title="app/Admin/Actions/ComposeSku.php"'}

::include[../../php/examples/shop/docs/app/Forms/ComposeSkuInput.php#forms/form-actions/input]{meta='title="app/Admin/Actions/ComposeSkuInput.php"'}

:rust[The struct is the action's `Input`, and `handle` receives it as the last argument.]:go[The struct is the action's last type, and `Handle` receives it as the last argument.]:php[The class is the second type in the action's `@extends` line, and `handle` receives it as the last argument.] The server checks the values against the rules of the fields first. If one is wrong, its message shows in the modal. To refuse a value from :rust[`handle`]:go[`Handle`]:php[`handle`], :rust[return an `InvalidInput`]:go[return a `web.InputError`]:php[throw a `ValidationException`] with a message for its field. Once the action has run, the modal closes and the form shows what changed.

The fields work in the browser alone. You may use layouts, [conditions](conditional-fields.md) and [validation rules](validation.md), and a select with options that you list. The panel doesn't start if a field needs more:

- A select that finds its options in the database or in another field, and an icon picker.
- A file upload, a rich editor, and a Markdown editor whose toolbar attaches files.
- A field with :rust[`after_state_updated`]:go[`AfterStateUpdated`]:php[`afterStateUpdated`], or a wizard step with :rust[`after_validation`]:go[`AfterValidation`]:php[`afterValidation`].
- A field or a layout that a policy shows, using :rust[`visible_for` or `editable_for`]:go[`VisibleFor` or `EditableFor`]:php[`visibleFor` or `editableFor`].

## Asking for confirmation

You may ask your team to confirm an action using :rust[`requires_confirmation`]:go[`RequiresConfirmation`]:php[`requiresConfirmation`]. To explain what will happen, use :rust[`modal_heading`]:go[`ModalHeading`]:php[`modalHeading`] and :rust[`modal_description`]:go[`ModalDescription`]:php[`modalDescription`].

In this example, the shop asks before it puts a product code in capitals. The :rust[`button`]:go[`Button`]:php[`button`] method shows the action as a button, :rust[`tooltip`]:go[`Tooltip`]:php[`tooltip`] explains it, and :rust[`prefix_action`]:go[`PrefixAction`]:php[`prefixAction`] places it before the code:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/mod.rs#forms/text-input/22]{meta='title="src/admin/actions/normalize_sku.rs" preview="A confirmation asking Capitalize the SKU? above the product code aud-1001."'}

::include[../../go/examples/shop/docs/forms/text-input/admin/normalize_sku.go#forms/text-input/22]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/NormalizeSku.php#forms/text-input/22]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/text-input/22]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`rate_limit`]:go[`RateLimit`]:php[`rateLimit`] method limits how often a user may run the action. Here they may run it 30 times an hour.

To make sure of who is at the keyboard, use :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`]:php[`requiresPasswordConfirmation`]. If the user hasn't [confirmed their password](../users/profile.md#password-confirmation) recently, a dialog over the form asks for it first:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/password]{meta='title="src/admin/actions/normalize_sku.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/password]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/Password/NormalizeSku.php#forms/form-actions/password]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

A form action can't open in a slide-over, have a second action in its modal's footer or a keyboard shortcut, run on a queue, change a table row early or ask for a record's version. For any of these, use a [record action](../actions/modals.md).

## Explaining why an action is unavailable

By default, Halogen hides an action that the user may not run. You may keep the button in view and say why it's refused:

- :rust[`authorization_tooltip`]:go[`AuthorizationTooltip`]:php[`authorizationTooltip`] shows the reason in a tooltip, as in the example that asks for confirmation.
- :rust[`authorization_notification`]:go[`AuthorizationNotification`]:php[`authorizationNotification`] shows it when someone clicks the button.

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/availability]{meta='title="src/admin/actions/normalize_sku.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/availability]{meta='title="admin/normalize_sku.go"'}

::include[../../php/examples/shop/docs/app/Forms/Availability/NormalizeSku.php#forms/form-actions/availability]{meta='title="app/Admin/Actions/NormalizeSku.php"'}

The reason is the message of your policy's denial. If the policy only answers no, set a message using :rust[`authorization_message`]:go[`AuthorizationMessage`]:php[`authorizationMessage`]. Without either, the button stays hidden.

:::rust
You may also show or disable the button with a function of your own, using `visible_with` and `disabled_with`. These functions receive `&()`, not the record, so check the record in `authorize`.
:::

:::go
Check the record in `Authorize`. A form action can't use `VisibleFunc`, `DisabledFunc`, `ModalHeadingFunc` or `ModalDescriptionFunc`, and the panel doesn't start if it does.
:::

:::php
Check the record in the policy's method. The create page has no record, so an action whose method takes one is hidden there. A form action can't use `visibleUsing`, `disabledUsing`, `modalHeadingUsing` or `modalDescriptionUsing`, and the panel doesn't start if it does.
:::

## Placing actions in a row

If an action belongs to several fields, you may give it a row of its own. :rust[Start with `FormActions::new`. Use `add` for a server action and `add_client` for one that runs in the browser:]:go[Pass both kinds of action to `form.NewActions`, in the order they should appear:]:php[Pass both kinds of action to `Halogen\Form\Actions::make`, in the order they should appear:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/field-basics/form-actions-3]{meta='title="src/admin/resources/orders.rs" preview="Number, Customer and Shipping country above a row with the map pin button and a Copy order number button."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/field-basics/form-actions-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/field-basics/form-actions-3]{meta='title="app/Admin/OrderResource.php"'}

By default, the row spans every column of the form. You may change its place using :rust[`column_span`, `column_start` and `column_order`]:go[`ColumnSpan`, `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder`]:php[`columnSpan`, `columnStart` and `columnOrder`], as you would [on a field](fields.md#arranging-fields-in-columns). Here a copy button sits in the second column, beside the order number:

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/columns]{meta='title="src/admin/resources/orders.rs" preview="The Number input holding 10263 with Copy order number in the second column."'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/columns]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/form-actions/columns]{meta='title="app/Admin/OrderResource.php"'}

### Showing the row when it's useful

The country button can't do anything until your team chooses a customer. :rust[Put the row in a [group](layout.md#grouping-fields) and give the group a [condition](conditional-fields.md) using `visible_when`:]:go[Give the row a [condition](conditional-fields.md) using `VisibleWhen` to show it only then:]:php[Give the row a [condition](conditional-fields.md) using `visibleWhen` to show it only then:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/form_actions.rs#forms/form-actions/visibility]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/form-actions/admin/forms.go#forms/form-actions/visibility]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/form-actions.php#forms/form-actions/visibility]{meta='title="app/Admin/OrderResource.php"'}

To hide the row while a condition holds, use :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`]. To leave it out of a page, use :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`].

## Available methods

For the other methods of a button, see [actions](../actions/index.md).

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
| Availability | `visible_with`, `disabled_with` | | | Show or disable the button with a function. |
| Denial | `authorization_tooltip`, `authorization_notification` | `AuthorizationTooltip`, `AuthorizationNotification` | `authorizationTooltip`, `authorizationNotification` | Explain a denial in a tooltip or notification. |
| Denial message | `authorization_message` | `AuthorizationMessage` | `authorizationMessage` | Explain a denial that has no message. |
| Input | `schema`, `Input` | `Schema` | `schema`, `Input` | Ask for values in a modal. |
| Confirmation | `requires_confirmation`, `modal_heading`, `modal_description` | `RequiresConfirmation`, `ModalHeading`, `ModalDescription` | `requiresConfirmation`, `modalHeading`, `modalDescription` | Ask before making a change. |
| Identity | `requires_password_confirmation` | `RequiresPasswordConfirmation` | `requiresPasswordConfirmation` | Ask who is running the action. |
| Frequency | `rate_limit` | `RateLimit` | `rateLimit` | Limit repeated runs. |
| Row | `FormActions::new`, `add`, `add_client` | `NewActions` | `Actions::make` | Group actions between fields. |
| Row visibility | `hidden_on`, `visible_when`, `hidden_when` on a group | `HiddenOn`, `VisibleWhen`, `HiddenWhen` | `hiddenOn`, `visibleWhen`, `hiddenWhen` | Hide the row on a page or under a condition. |
| Grid | `column_span`, `column_start`, `column_order` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Place the row in a grid. |
