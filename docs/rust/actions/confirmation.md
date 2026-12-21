---
title: Confirm before running
description: Require action confirmation or recent identity verification, show record details, and explain policy denials at the trigger.
type: how-to
related:
  - actions/modals
  - users-and-access/profile
  - actions/reference
  - testing/actions
prerequisites:
  - actions
  - users-and-access/authorization
filament: Action
---

Give the user a chance to review a decision, or require proof of identity before the write. Keep the [action's authorization](write-an-action.md#what-a-run-checks) in place for both.

## Ask the user to confirm

Use `ActionDefinition::requires_confirmation` on an action without fields. In these cancellation examples, `authorize` allows the run and `handle` returns `ActionResult::none()`. Take the modal settings into your own authorized cancellation handler.

::include[../../../rust/examples/shop/docs/actions/src/confirmation.rs#actions/confirmation/1]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel order confirmation for order 10265 with a warning icon, a line on what cancelling does, and a red Cancel the order button beside Cancel."'}

The default medium-width dialog asks **Are you sure you would like to do this?** Use `modal_description` to explain the consequence and `modal_submit_action_label` to name the decision. A danger confirmation focuses the heading to guard against accidental submission with Enter. A form already gives the user a submit step.

## Show the record before the user confirms

For a decision that depends on the order, give `content` a read-only [infolist](../../infolists/index.md). This version displays the total in USD, destination country and notes above **Cancel the order**.

::include[../../../rust/examples/shop/docs/actions/src/confirmation.rs#actions/confirmation/2]{meta='title="src/admin/actions/cancel_order.rs"'}

Halogen checks access before it loads the order details. Modal content can't contain lazy infolist sections.

For a fixed question, set `modal_heading` to **Cancel this order?** and supply the explanation directly. This version needs no record data to draw the dialog.

::include[../../../rust/examples/shop/docs/actions/src/confirmation.rs#actions/confirmation/3]{meta='title="src/admin/actions/cancel_order.rs" preview="A Cancel this order confirmation with a warning icon, a cancellation description and a red Cancel the order button."'}

## Ask for the password first

Combine `requires_password_confirmation` with the decision prompt for `RefundOrder`. The action hides cancelled orders and checks that the user is an admin.

::include[../../../rust/examples/shop/docs/actions/src/confirmation.rs#actions/confirmation/4]{meta='title="src/admin/actions/refund_order.rs" preview="A Refund confirmation for order 10265 with a warning icon, the line The customer gets back what they paid, and a red Refund button."'}

The handler records a refund by replacing the notes and marking the order cancelled. It doesn't call a payment provider. Connect your payment workflow before you use that success message for an actual refund.

The server checks authorization before [identity confirmation](../../users-and-access/profile.md#password-confirmation). A browser without a recent confirmation goes through the panel's confirmation flow before rate limiting or validation. A queued run carries the completed check into its jobs. [MCP confirmation](../integrations/mcp-server.md#confirm-destructive-runs) covers runs from a client.

## Show what a denied user may not do

By default, a denied action disappears. Use `authorization_tooltip` to keep a disabled trigger and show the denial reason. `Restock` also disables archived products through a separate record check.

::include[../../../rust/examples/shop/docs/actions/src/confirmation.rs#actions/confirmation/5]{meta='title="src/admin/actions/restock.rs"'}

The example always returns `Access::allow()`, so the archived-product tooltip comes from `disabled_with` and `tooltip`. Return a denial from `authorize` to exercise the authorization tooltip. The example leaves the stock unchanged.

Use `authorization_notification` to show a denial in a toast when the user tries the action. Set `authorization_message` for policies that supply no reason. The server still refuses the run.

## See also

- How-to: [Ask for input in a modal](modals.md)
- How-to: [Limit how often an action runs](rate-limits.md)
- Reference: [Action definitions and results](reference.md)
- Testing: [Test actions](../testing/actions.md)
