---
title: Modals and confirmation
description: Collect typed input, show the record for review and require a decision or recent password confirmation before an action runs.
type: how-to
related:
  - actions
  - actions/placing-actions
  - forms/validation
  - users-and-access/password-confirmation
  - testing/actions
prerequisites:
  - actions
filament: Action
api:
  rust: halogen::action::ActionDefinition
  go: halogenhq.dev/halogen/action.Definition
---

Give **Restock** a quantity field so the warehouse team can add stock without opening the product editor.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/1]{meta='title="src/admin/actions/restock.rs" preview="A Restock modal over the page of Pulse Sport Earbuds, with a Units received field measured in units and Add to stock and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/restock.go#actions/modals/1]{meta='title="admin/restock.go"'}

:rust[Derive `Input`, `Serialize` and `Deserialize` on the input type. Bind fields to its typed columns.]:go[Give each input field a JSON name. Bind controls to pointers on the input probe.] The server checks access and validates the quantity before calling the handler. A value outside 1 through 10,000 leaves the modal open with a field error.

## Shape the modal

A plain confirmation or slide-over defaults to medium width. A dialog with fields defaults to `2xl`. Closing a changed form respects the panel's :rust[`unsaved_changes_alerts`]:go[`UnsavedChangesAlerts`].

| Option | Rust | Go | Does |
|---|---|---|---|
| Fields | `schema` | `Schema` | Binds controls to the action input. |
| Steps | `steps` | `form.NewWizard` | Splits one submission across screens. |
| Initial values | `fill_with` | `FillFunc` | Fills input from one record. |
| Record details | `content` | `Content` | Shows a read-only infolist. |
| Heading | `modal_heading`, `modal_heading_with` | `ModalHeading`, `ModalHeadingFunc` | Replaces the title with fixed or record-specific text. |
| Description | `modal_description`, `modal_description_with` | `ModalDescription`, `ModalDescriptionFunc` | Explains the decision. |
| Submit label | `modal_submit_action_label` | `ModalSubmitActionLabel` | Names the operation. |
| Icon | `modal_icon`, `modal_icon_color` | `ModalIcon`, `ModalIconColor` | Sets the symbol and color. |
| Layout | `modal_width`, `modal_alignment` | `ModalWidth`, `ModalAlignment` | Sizes the dialog and aligns its contents. |
| Sticky edges | `sticky_modal_header`, `sticky_modal_footer` | `StickyModalHeader`, `StickyModalFooter` | Keeps either edge visible while scrolling. |
| Outside clicks | `without_closing_by_clicking_away` | `WithoutClosingByClickingAway` | Ignores clicks outside. |
| Side sheet | `slide_over`, `slide_over_position` | `SlideOver`, `SlideOverPosition` | Opens from the chosen side. |
| Footer | `extra_footer_action` | `ExtraFooterAction` | Offers another record action. |
| Review | `requires_confirmation` | `RequiresConfirmation` | Asks before running without fields. |
| Identity | `requires_password_confirmation` | `RequiresPasswordConfirmation` | Requires a recent identity check. |
| Destructive work | `destructive` | `Destructive` | Marks the operation for [MCP clients](../rust/integrations/mcp-server.md#confirm-destructive-runs). |

### Choose fields [#know-what-a-modals-fields-can-do]

Use layouts, [expressions](../rust/forms/expressions.md), [live hooks](../rust/forms/live-fields.md) and selects. For [dependent or searched options](../rust/forms/dependent-options.md), use :rust[`options_with` or `search_results_with`]:go[`OptionsFunc` or `SearchResultsFunc`]. The action supplies the choices and checks the submitted value. Precognition validates fields without running the handler or spending an action attempt.

<details>
<summary>Fields that need a resource form</summary>

An input has no table for :rust[`unique`]:go[`Unique`]. Name the target column with :rust[`unique_in`]:go[`UniqueIn`]. Leave form actions and :rust[`create_option_form`, `edit_option_form` and `table_select`]:go[`CreateOptionForm`, `EditOptionForm` and `TableSelect`] on the resource form.

</details>

## Choose a related record

Start with the order's current customer. :rust[The fill callback receives the order and user.]:go[The fill function receives the request context and order.] :rust[`Select::relationship`]:go[`Relationship`] uses the customer resource's scope. Narrow it here with :rust[`query_with`]:go[`QueryFunc`]. The order form's select settings don't carry over.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/2]{meta='title="src/admin/actions/change_customer.rs"'}

::include[../../go/examples/shop/docs/actions/modals/admin/change_customer.go#actions/modals/2]{meta='title="admin/change_customer.go"'}

For a fixed list, use :rust[`options`]:go[`Options`] with IDs every authorized user may choose. The server validates against those options.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/3]{meta='title="src/admin/actions/change_customer.rs" preview="A Move order modal with an empty required Customer select and Change customer and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/fixed/change_customer.go#actions/modals/3]{meta='title="admin/change_customer.go"'}

## Upload files

**Add photos** appends up to eight images per submission. Check the combined count in the handler for a gallery limit. Bulk, queued, relation manager and user menu actions can't receive uploads.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/4]{meta='title="src/admin/actions/add_photos.rs" preview="An Add photos modal for Pulse Sport Earbuds with a drop zone that takes up to 8 files, and Add photos and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/add_photos.go#actions/modals/4]{meta='title="admin/add_photos.go"'}

## Split the input into steps

:rust[Use steps in place of a single schema.]:go[Return a wizard from the schema.] The server validates all steps together. Replace the example's unconditional authorization with your order creation check.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/5]{meta='title="src/admin/actions/take_phone_order.rs" preview="The first of two steps of a Take phone order modal for Poppy Turner, with Number and Total fields and Next and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/admin/take_phone_order.go#actions/modals/5]{meta='title="admin/take_phone_order.go"'}

## Offer another action in the footer

Register **Restock and activate** on :rust[the parent definition]:go[the parent record action]. After the parent input validates, :rust[`FooterAction::fill`]:go[`Footer.Fill`] copies the quantity. The second action runs as `restock.restock-and-activate` with its own authorization and validation.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/6]{meta='title="src/admin/actions/restock_and_activate.rs" preview="A Restock modal for Pulse Sport Earbuds with a required Units received field and Add to stock, Restock and activate and Cancel buttons."'}

::include[../../go/examples/shop/docs/actions/modals/footer/restock.go#actions/modals/6]{meta='title="admin/restock.go"'}

## Confirmation

Explain what cancellation means and name the decision on the submit button. A form with fields already has a submit step.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-1]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel the order button beside Cancel."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/cancel_order.go#actions/modals/confirmation-1]{meta='title="admin/cancel_order.go"'}

Show the total, destination and notes above the buttons when staff need to check the order. Use entries on the record itself, without relationships or lazy sections.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-2]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/details.go#actions/modals/confirmation-2]{meta='title="admin/details.go"'}

For the same question on every order, use a fixed heading. Register only one variant under `cancel-order`.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-3]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel this order confirmation with a warning icon, a cancellation description and a red Cancel the order button."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/details.go#actions/modals/confirmation-3]{meta='title="admin/details.go"'}

### Ask for the password first

Require [password confirmation](../rust/users-and-access/password-confirmation.md) before recording a refund. Confirmation lasts three hours unless you change the panel's :rust[`password_confirmation`]:go[`PasswordConfirmation`]. When confirmation is due, a JSON request receives `423`. The user submits again after confirming. An MCP client receives `password_confirmation_required`.

This handler records the refund in the notes and cancels the order. It doesn't contact a payment provider.

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-4]{meta='title="src/admin/actions/refund_order.rs" preview="A Refund confirmation for order 10265 with a warning icon, the line The customer gets back what they paid, and a red Refund button."'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/refund_order.go#actions/modals/confirmation-4]{meta='title="admin/refund_order.go"'}

### Explain a denial

By default, a denied trigger stays hidden. These options also apply to footer actions. The server checks access again on submission.

| Option | Rust | Go | Does |
|---|---|---|---|
| Visibility | `visible_with` | `VisibleFunc` | Shows the trigger when true. |
| Disabled state | `disabled_with` | `DisabledFunc` | Prevents a run when true. |
| Denial hint | `authorization_tooltip` | `AuthorizationTooltip` | Disables the trigger and explains why. |
| Denial toast | `authorization_notification` | `AuthorizationNotification` | Explains a denial when pressed. |
| Fallback | `authorization_message` | `AuthorizationMessage` | Supplies a reason when the policy gives none. |

::include[../../rust/examples/shop/docs/actions/src/modals.rs#actions/modals/confirmation-5]{meta='title="src/admin/actions/restock.rs"'}

::include[../../go/examples/shop/docs/actions/modals/confirmation/restock.go#actions/modals/confirmation-5]{meta='title="admin/restock.go"'}
