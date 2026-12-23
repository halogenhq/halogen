---
title: Modals
description: Ask your team to confirm an action, fill in a few fields or enter a password before it runs.
type: how-to
related:
  - actions/index
  - actions/results-and-undo
  - forms/index
  - forms/validation
  - users/profile
filament: Action
api:
  rust: halogen::ActionDefinition
  go: halogenhq.dev/halogen/action.Definition
  php: Halogen\Action\Definition
---

## Introduction

By default, an action runs as soon as someone presses it. You may open a modal first, to ask a question or to collect some values.

For example, your warehouse team receives products all day. This action asks how many arrived and adds them to the stock:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/1]{meta='title="src/admin/actions/restock.rs" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/restock.go#actions/modals/1]{meta='title="admin/restock.go"'}

::include[../../php/examples/shop/docs/app/Modals/Restock.php#actions/modals/1]{meta='title="app/Admin/Actions/Restock.php"'}

::include[../../php/examples/shop/docs/app/Modals/RestockInput.php#actions/modals/1]{meta='title="app/Admin/Actions/RestockInput.php"'}

The modal opens because the action has a :rust[`schema`]:go[`Schema`]:php[`schema`]. If someone enters `0`, the modal stays open and shows the mistake beside the field.

## Asking for confirmation [#confirmation]

Use :rust[`requires_confirmation`]:go[`RequiresConfirmation`]:php[`requiresConfirmation`] to ask before an action runs. The modal shows the action's name and the record's title. Say what the action does with :rust[`modal_description`]:go[`ModalDescription`]:php[`modalDescription`], and name the button with :rust[`modal_submit_action_label`]:go[`ModalSubmitActionLabel`]:php[`modalSubmitActionLabel`]:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-1]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel the order button beside Cancel."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/cancel_order.go#actions/modals/confirmation-1]{meta='title="admin/cancel_order.go"'}

::include[../../php/examples/shop/docs/app/Modals/CancelOrder.php#actions/modals/confirmation-1]{meta='title="app/Admin/Actions/CancelOrder.php"'}

You don't need this method if the action has fields. Your team already has to submit those.

The [built-in actions](built-in-actions.md) that delete records for good ask on their own. If someone selects every record that a list matches, they also type how many there are before the button works.

### Changing the heading

By default, the heading is the action's label and the record's title. Use :rust[`modal_heading`]:go[`ModalHeading`]:php[`modalHeading`] to write your own:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-3]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel this order confirmation with a warning icon, a cancellation description and a red Cancel the order button."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/details.go#actions/modals/confirmation-3]{meta='title="admin/details.go"'}

::include[../../php/examples/shop/docs/app/Modals/Heading/CancelOrder.php#actions/modals/confirmation-3]{meta='title="app/Admin/Actions/CancelOrder.php"'}

### Showing the record

If your team should check the record before they decide, show it in the modal with :rust[`content`]:go[`Content`]:php[`content`]. It takes the same [entries](../infolists/entries.md) as a View page:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-2]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/details.go#actions/modals/confirmation-2]{meta='title="admin/details.go"'}

::include[../../php/examples/shop/docs/app/Modals/Content/CancelOrder.php#actions/modals/confirmation-2]{meta='title="app/Admin/Actions/CancelOrder.php"'}

The entries may only read the record's own columns. Relationships, counts and sums of related records and sections that load later don't work here. The action must run on one record.

### Marking an action as destructive

An AI assistant may run your actions through the [MCP server](../ai-and-api/mcp-server.md). Use :rust[`destructive`]:go[`Destructive`]:php[`destructive`] to tell it that this action can't easily be taken back:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/destructive]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/modals/appearance/cancel_order.go#actions/modals/destructive]{meta='title="admin/cancel_order.go"'}

::include[../../php/examples/shop/docs/app/Modals/Destructive/CancelOrder.php#actions/modals/destructive]{meta='title="app/Admin/Actions/CancelOrder.php"'}

This changes nothing in the panel.

## Collecting input

An action's fields are the ones you know from [forms](../forms/index.md). :rust[Write a struct for the values, derive `Input`, `Serialize` and `Deserialize` on it, and set it as the action's `Input`.]:go[Write a struct for the values, give each field a JSON name, and bind the fields to it in `Schema`.]:php[Write a readonly class that implements `Input`, with a constructor parameter for each value. The first argument of `schema`'s closure names its fields.] Your handler receives the values once they're valid.

You may use layouts, [conditions](../forms/conditional-fields.md) and [validation rules](../forms/validation.md) as in any form. Halogen can check a field while someone types without running the action.

A select may find its options [as someone searches](../forms/select.md#search-on-the-server) or [from another field](../forms/select.md#options-that-depend-on-another-field). The server checks every value again when the action runs, including whether the select really offered it.

A few things need a resource's own form:

- An input has no table, so :rust[`unique`]:go[`Unique`]:php[`unique`] can't know where to look. Name the column with :rust[`unique_in`]:go[`UniqueIn`]:php[`uniqueIn`] instead.
- [Form actions](../forms/form-actions.md) don't work in a modal.
- A select can't create or edit its options there, so leave out :rust[`create_option_form`]:go[`CreateOptionForm`]:php[`createOptionForm`], :rust[`edit_option_form`]:go[`EditOptionForm`]:php[`editOptionForm`] and :rust[`table_select`]:go[`TableSelect`]:php[`tableSelect`].

### Filling in the current values

Suppose an order went to the wrong customer. The modal should start with the customer it has. Use :rust[`fill_with`]:go[`FillFunc`]:php[`fillUsing`] to fill the fields from the record. :rust[Your function receives the record and the signed-in user]:go[Your function receives the context and the record]:php[Your function receives the record] and returns the whole input:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/2]{meta='title="src/admin/actions/change_customer.rs"'}

::include[../../go/examples/shop/docs/actions/modals/admin/change_customer.go#actions/modals/2]{meta='title="admin/change_customer.go"'}

::include[../../php/examples/shop/docs/app/Modals/ChangeCustomer.php#actions/modals/2]{meta='title="app/Admin/Actions/ChangeCustomer.php"'}

::include[../../php/examples/shop/docs/app/Modals/ChangeCustomerInput.php#actions/modals/2]{meta='title="app/Admin/Actions/ChangeCustomerInput.php"'}

This sample also reads the order in its heading and description, with :rust[`modal_heading_with`]:go[`ModalHeadingFunc`]:php[`modalHeadingUsing`] and :rust[`modal_description_with`]:go[`ModalDescriptionFunc`]:php[`modalDescriptionUsing`]. All three need an action that runs on one record.

### Choosing a related record

The sample above uses a [relationship select](../forms/relationship-select.md).:php[ It names the relationship on the order, which the closure of `schema` receives second. The input takes the order's foreign key.] It offers the customers that the customers resource shows this user, so you need a resource for that model. Narrow the list with :rust[`query_with`]:go[`QueryFunc`]:php[`queryUsing`]. Settings of the select on your order form don't apply here.

If there are only a few choices, you may list them yourself:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/3]{meta='title="src/admin/actions/change_customer.rs" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/fixed/change_customer.go#actions/modals/3]{meta='title="admin/change_customer.go"'}

::include[../../php/examples/shop/docs/app/Modals/Fixed/ChangeCustomer.php#actions/modals/3]{meta='title="app/Admin/Actions/ChangeCustomer.php"'}

Halogen accepts only the choices you list, so leave out any the user shouldn't pick.

### Uploading files

You may use a [file upload](../forms/file-upload.md) in a modal. This action adds up to eight photos to a product at a time:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/4]{meta='title="src/admin/actions/add_photos.rs" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/add_photos.go#actions/modals/4]{meta='title="admin/add_photos.go"'}

::include[../../php/examples/shop/docs/app/Modals/AddPhotosInput.php#actions/modals/4]{meta='title="app/Admin/Actions/AddPhotosInput.php"'}

::include[../../php/examples/shop/docs/app/Modals/AddPhotos.php#actions/modals/4]{meta='title="app/Admin/Actions/AddPhotos.php"'}

The limit counts one submission. If the product has a limit of its own, check it in your handler.

Uploads don't work in :rust[bulk actions, queued actions, relation managers or the user menu]:go[bulk actions, queued actions, relation managers or the user menu]:php[bulk actions, in actions that download a file, in relation managers or in the user menu].

### Splitting the fields into steps

If there are many fields, you may ask for them a few at a time. :rust[Use `steps` in place of `schema`:]:go[Return a `form.NewWizard` from `Schema`:]:php[Put a `Wizard` in `schema`:]

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/5]{meta='title="src/admin/actions/take_phone_order.rs" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Cancel and Next buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/take_phone_order.go#actions/modals/5]{meta='title="admin/take_phone_order.go"'}

::include[../../php/examples/shop/docs/app/Modals/PhoneOrderInput.php#actions/modals/5]{meta='title="app/Admin/Actions/PhoneOrderInput.php"'}

::include[../../php/examples/shop/docs/app/Modals/TakePhoneOrder.php#actions/modals/5]{meta='title="app/Admin/Actions/TakePhoneOrder.php"'}

**Next** checks the step and opens the one after it. From the second step on, **Back** returns to the one before. The handler runs once, after the last step. The server validates every step again before that.

This sample lets everyone place an order. In your own action, ask your policy whether the user may create one.

:::rust
An action has either `steps` or a `schema`. The panel won't start with both.
:::

## Customizing the modal

A modal opens as soon as someone presses the button. If its fields, heading or description come from the record, it shows gray placeholders until they arrive.

Use :rust[`modal_icon`]:go[`ModalIcon`]:php[`modalIcon`] to choose the icon beside the heading and :rust[`modal_icon_color`]:go[`ModalIconColor`]:php[`modalIconColor`] to color it. You may also set the width. This confirmation is small and centered, with a green parcel:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/appearance]{meta='title="src/admin/actions/mark_as_shipped.rs" preview="A small Is the parcel packed? confirmation with a green parcel icon."'}

::include[../../go/examples/shop/docs/actions/modals/appearance/mark_as_shipped.go#actions/modals/appearance]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/Modals/MarkAsShipped.php#actions/modals/appearance]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

By default, the icon has the action's color. A red action shows a warning icon, and any other action shows none.

A confirmation is medium wide, or `md`. A modal with fields, content or a [second button](#adding-another-button-to-the-modal) is wider, at `2xl`. A [side sheet](#sliding-in-from-the-side) is `md`, even with fields. Use :rust[`modal_width`]:go[`ModalWidth`]:php[`modalWidth`] to change any of them. A :rust[`Small`]:go[`WidthSM`]:php[`Width::Sm`] modal is centered.

### Sliding in from the side

A side sheet leaves part of the page in view. Use :rust[`slide_over`]:go[`SlideOver`]:php[`slideOver`] to open one. It comes from the end of the page:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/slide-over]{meta='title="src/admin/resources/products.rs" preview="A Restock sheet along the right side of the page with a Units received field, and Cancel and Add to stock buttons at its foot."'}

::include[../../go/examples/shop/docs/actions/modals/admin/placements.go#actions/modals/slide-over]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/modals/slide-over]{meta='title="app/Admin/ProductResource.php"'}

### Keeping a long form usable

When a form is taller than the modal, its fields scroll between the heading and the buttons. By default, a click outside closes the modal. You may prevent that using :rust[`without_closing_by_clicking_away`]:go[`WithoutClosingByClickingAway`]:php[`withoutClosingByClickingAway`]:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/long-form]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/actions/modals/admin/placements.go#actions/modals/long-form]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/modals/long-form]{meta='title="app/Admin/CustomerResource.php"'}

**Cancel**, the close button and `Escape` still close it.

Halogen asks before it closes a modal whose fields have changed. [Drafts & Autosave](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) shows how to turn the question off.

## Adding another button to the modal

Sometimes a form can end in two ways. Here your team may add the stock, or add it and put the product on sale. Use :rust[`extra_footer_action`]:go[`ExtraFooterAction`]:php[`extraFooterAction`] to show a second action beside the first:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/6]{meta='title="src/admin/actions/restock_and_activate.rs" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/footer/restock.go#actions/modals/6]{meta='title="admin/restock.go"'}

::include[../../php/examples/shop/docs/app/Modals/Footer/RestockAndActivate.php#actions/modals/6]{meta='title="app/Admin/Actions/RestockAndActivate.php"'}

::include[../../php/examples/shop/docs/app/Modals/Footer/Restock.php#actions/modals/6]{meta='title="app/Admin/Actions/Restock.php"'}

::include[../../php/examples/shop/docs/app/Modals/Footer/RestockInput.php#actions/modals/6]{meta='title="app/Admin/Actions/RestockInput.php"'}

Pressing it checks the first form, then passes its values to :rust[`fill`]:go[`Fill`]:php[`fillFrom`].:php[ The second action implements `FooterAction`.] :rust[The second action]:go[The second action]:php[It] opens with those values and has its own fields, policy and handler. Both modals close once it has run.:rust[ It may have a footer action of its own.]:go[ It may have a footer action of its own.]:php[ It can't have a footer action of its own.]

The second action doesn't need a place in the row. It runs at the address of the first one, as `restock.restock-and-activate`.

## Asking for a password

Before a refund, you may want to be sure who is at the keyboard. Use :rust[`requires_password_confirmation`]:go[`RequiresPasswordConfirmation`]:php[`requiresPasswordConfirmation`] to make users confirm their identity. They enter their [password](../users/profile.md#password-confirmation):rust[, or use their second factor if they have one]:go[, or use their second factor if they have one]:

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-4]{meta='title="src/admin/actions/refund_order.rs" preview="A Refund confirmation for order 10265 with a warning icon, the line The customer gets back what they paid, and a red Refund button."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/refund_order.go#actions/modals/confirmation-4]{meta='title="admin/refund_order.go"'}

::include[../../php/examples/shop/docs/app/Modals/RefundOrder.php#actions/modals/confirmation-4]{meta='title="app/Admin/Actions/RefundOrder.php"'}

This sample doesn't contact a payment provider. It cancels the order and replaces the order's notes with the refunded amount.

Once confirmed, Halogen doesn't ask again for three hours. You may change that with :rust[`password_confirmation`]:go[`PasswordConfirmation`]:php[`passwordConfirmation`] on the panel. After confirming, the user presses the action again.

Until then, a JSON request gets the answer `423`.:rust[ An MCP client gets `password_confirmation_required`.]:go[ An MCP client gets `password_confirmation_required`.]

## Available methods

An action also has the [methods for its button](index.md#available-methods).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Confirmation | `requires_confirmation` | `RequiresConfirmation` | `requiresConfirmation` | Ask before the action runs. |
| Password | `requires_password_confirmation` | `RequiresPasswordConfirmation` | `requiresPasswordConfirmation` | Ask users to confirm their identity. |
| Heading | `modal_heading`, `modal_heading_with` | `ModalHeading`, `ModalHeadingFunc` | `modalHeading`, `modalHeadingUsing` | Set the heading, or build it from the record. |
| Description | `modal_description`, `modal_description_with` | `ModalDescription`, `ModalDescriptionFunc` | `modalDescription`, `modalDescriptionUsing` | Set the text, or build it from the record. |
| Submit button | `modal_submit_action_label` | `ModalSubmitActionLabel` | `modalSubmitActionLabel` | Name the button that runs the action. |
| Fields | `schema` | `Schema` | `schema` | Add fields to the modal. |
| Steps | `steps` | `form.NewWizard` | `Wizard` | Split the fields into steps. |
| Starting values | `fill_with` | `FillFunc` | `fillUsing` | Fill the fields from the record. |
| Record details | `content` | `Content` | `content` | Show entries of the record. |
| Icon | `modal_icon`, `modal_icon_color` | `ModalIcon`, `ModalIconColor` | `modalIcon`, `modalIconColor` | Choose the icon and its color. |
| Width | `modal_width` | `ModalWidth` | `modalWidth` | Choose the width. |
| Side sheet | `slide_over` | `SlideOver` | `slideOver` | Open the modal from the side. |
| Clicks outside | `without_closing_by_clicking_away` | `WithoutClosingByClickingAway` | `withoutClosingByClickingAway` | Keep the modal open. |
| Second button | `extra_footer_action` | `ExtraFooterAction` | `extraFooterAction`, `FooterAction` | Offer another action in the footer. |
| MCP warning | `destructive` | `Destructive` | `destructive` | Tell an MCP client that the action is hard to take back. |
