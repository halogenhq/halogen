---
title: Results & Undo
description: Tell your team what an action did, send them somewhere, give them a file or a key, or let them take it back.
---

## Introduction

When an action finishes, your handler returns a result. The simplest one is a message, such as "Order #10265 cancelled." It appears as a toast in the corner of the page.

:::rust
A toast may also have a body and a button. This one names the order, reminds your team to write to the customer and links to the customer's page:
:::

:::go
A toast may also have a body and a button. This one names the order, reminds your team to write to the customer and links to the customer's page:
:::

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/1]{meta='title="src/admin/actions/cancel_order.rs" preview="A toast saying Order #10265 cancelled, with the line Let the customer know why and an Open customer link."'}

::include[../../go/examples/shop/docs/actions/results/admin/cancel_order.go#actions/results/1]{meta='title="admin/cancel_order.go"'}

:rust[`success` takes a text or a [notification](../panels/notifications.md).]:go[`action.Success` takes a text. To send a [notification](../panels/notifications.md) with a body and buttons, use `action.Notify`.]:php[Return `ActionResult::success` with the text of a green toast. To add a body or choose the status, use `notify` with a `Notification`.]:rust[ The `persistent` call keeps the toast open until someone closes it.]:go[ The `Persistent` call keeps the toast open until someone closes it.]

## Choosing the message

Not every run ends well. You may choose the message that fits:

- :rust[`danger`]:go[`action.Danger`]:php[`danger`] says that the action couldn't do its job. If the action has a window, it stays open with what the user typed, so they can correct it and try again, or cancel.
- :rust[`notify`]:go[`action.Notify`]:php[`notify`] lets you choose the status yourself.
- :rust[`none`]:go[`action.None`]:php[`none`] says nothing.

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results-and-undo/outcomes]{meta='title="src/admin/actions/check_parcel.rs"'}

::include[../../go/examples/shop/docs/actions/results/outcomes/outcomes.go#actions/results-and-undo/outcomes]{meta='title="admin/check_parcel.go"'}

::include[../../php/examples/shop/docs/app/Results/CheckParcel.php#actions/results-and-undo/outcomes]{meta='title="app/Admin/Actions/CheckParcel.php"'}

:::rust
If you return `none` from a page's `submit`, the page still says "Saved".
:::

:::go
A page's `SubmitFunc` returns a notification instead of a result. If you return `nil, nil` there, the page says "Saved".
:::

If you can't tell whether the work was done, such as when a payment provider doesn't answer, send a warning using :rust[`notify`]:go[`action.Notify`]:php[`notify`]. It closes the window, so nobody runs the action a second time by accident.

:::warning
A red toast doesn't undo what the handler already saved. :rust[To roll back, return an error and turn on `database_transactions` for the panel.]:go[To roll back, return an error and turn on `DatabaseTransactions` for the panel.]:php[To roll back, throw an exception.]
:::

### Reporting work that's half done

Suppose the card was charged, but the carrier couldn't print a label. Neither "done" nor "failed" is true. You may list what worked and what didn't using :rust[`partial`]:go[`action.Partial`]:php[`partial`]. Each step is :rust[a text, or an `ActionStep::new`]:go[an `action.NewStep`]:php[an `Action\Step`] with the text to show:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/ship_with_carrier.go#actions/results/4]{meta='title="admin/ship_with_carrier.go"'}

::include[../../php/examples/shop/docs/app/Results/ShipWithCarrier.php#actions/results/4]{meta='title="app/Admin/Actions/ShipWithCarrier.php"'}

The toast is a warning titled "Done in part". You may explain why a step failed using :rust[`reason`]:go[`Reason`]:php[`reason`]. Save enough on the order to print the label later without charging the card again.

If your own code receives a result, :rust[`is_partial`]:go[`IsPartial`]:php[`isPartial`] tells you whether some steps are missing.

## Opening a page afterwards

You may send the user to another page using :rust[`redirect`]:go[`Redirect`]:php[`redirect`]. For an address outside the panel, use :rust[`redirect_external`]:go[`RedirectExternal`]:php[`redirectExternal`]. To leave the panel open, add :rust[`open_in_new_tab`]:go[`OpenInNewTab`]:php[`openInNewTab`]:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results-and-undo/redirects]{meta='title="src/admin/actions/take_phone_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/outcomes/outcomes.go#actions/results-and-undo/redirects]{meta='title="admin/take_phone_order.go"'}

::include[../../php/examples/shop/docs/app/Results/BookPickup.php#actions/results-and-undo/redirects]{meta='title="app/Admin/Actions/BookPickup.php"'}

Build addresses inside the panel with [resource links](../resources/labels-and-urls.md#linking). An external address must be a safe one, such as `https`. Any other scheme answers `500`.

## Downloading a file

If the action makes a file, call :rust[`downloads`]:go[`Downloads`]:php[`downloads`] in its definition and return :rust[`download`]:go[`action.Download`]:php[`download`]. This one writes a packing slip:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/3]{meta='title="src/admin/actions/download_packing_slip.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/download_packing_slip.go#actions/results/3]{meta='title="admin/download_packing_slip.go"'}

::include[../../php/examples/shop/docs/app/Actions/DownloadPackingSlip.php#actions/results/3]{meta='title="app/Admin/Actions/DownloadPackingSlip.php"'}

The browser first gets a link that works once and only for five minutes. Your handler runs when the browser follows it, after another access check. No toast appears.

A PDF, an image or a ZIP file goes into the same response. If you make PDFs with a library, :rust[pass its bytes to `Download::new`]:go[write its bytes in the function that `action.Download` takes]:php[write its bytes in the function that `streamDownload` takes].

You may download from a record, a selection, and the header of a list, a page or a dashboard. It also works in a [relation manager](../resources/managing-relationships.md) and [on the queue](queued-actions.md#files), but not in the user menu or a form.

### Opening the file in the page [#opening-a-file]

Your team may only want to read a file, such as an invoice. Call :rust[`openable`]:go[`Openable`]:php[`openable`] in place of :rust[`downloads`]:go[`Downloads`]:php[`downloads`], and the file opens over the page:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/open-file]{meta='title="src/admin/actions/open_invoice.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/open_invoice.go#actions/results/open-file]{meta='title="admin/open_invoice.go"'}

::include[../../php/examples/shop/docs/app/Actions/OpenInvoice.php#actions/results/open-file]{meta='title="app/Admin/Actions/OpenInvoice.php"'}

It opens in the same viewer as the files of a record, where your team may also download it. The viewer shows [images, PDFs, audio and video](../infolists/file-entry.md#which-files-open). Any other type of file downloads instead.

### Where Halogen keeps the file [#kept-files]

Halogen keeps the file of an action that opens it, runs in a relation manager or runs on the queue. Your handler then runs once, as soon as someone presses the button or the job starts, and not when the browser follows a link.

The file goes on the panel's [private disk](../production/queues-and-files.md#files). Only the person who ran the action gets a link to it, which works for about half an hour. The file stays there for a week, or for [the time you choose](../production/queues-and-files.md#keeping-exports-longer).

If that disk is a bucket, allow it in your [content security policy](../production/security.md#allowing-the-files-of-a-disk), so that images, audio and video open over the page.

### One file for a selection

To put several records in one file, use :rust[a [`BulkCollectionAction`](bulk-actions.md#handling-the-selection-in-one-call)]:go[an [`action.BulkCollection`](bulk-actions.md#handling-the-selection-in-one-call)]:php[a [`BulkCollectionAction`](bulk-actions.md#handling-the-selection-in-one-call)]. This one lists what the warehouse needs to fetch for the selected orders:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/download-selection]{meta='title="src/admin/actions/download_picking_list.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/download_picking_list.go#actions/results/download-selection]{meta='title="admin/download_picking_list.go"'}

::include[../../php/examples/shop/docs/app/Actions/DownloadPickingList.php#actions/results/download-selection]{meta='title="app/Admin/Actions/DownloadPickingList.php"'}

The file leaves out the orders that this user may not take, and a toast says how many. If none are left, there's no file.

Halogen checks each order again when the browser follows the link. If one of them was deleted or refused since, there's no file, and the toast says which one.

When there's nothing to write, return a message as this handler does. The user sees it in place of an empty file.

### A file from a header

An action on [no record](index.md#running-an-action-without-a-record) downloads the same way. This one goes in the header of the product list:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/download-list]{meta='title="src/admin/actions/download_stock_list.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/download_stock_list.go#actions/results/download-list]{meta='title="admin/download_stock_list.go"'}

::include[../../php/examples/shop/docs/app/Actions/DownloadStockList.php#actions/results/download-list]{meta='title="app/Admin/Actions/DownloadStockList.php"'}

To download the rows of a list as your team filtered them, use an [export](../resources/exporting.md).

## Showing a value once [#revealing-values]

Some actions make a value that nobody should be able to read later, such as an API key or a private link. Call :rust[`reveals`]:go[`Reveals`]:php[`reveals`] in the definition and return :rust[`reveal`]:go[`action.Reveal`]:php[`reveal`] with a title and each value under its label:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results-and-undo/reveal]{meta='title="src/admin/actions/rotate_api_key.rs"'}

::include[../../go/examples/shop/docs/actions/results/admin/rotate_api_key.go#actions/results-and-undo/reveal]{meta='title="admin/rotate_api_key.go"'}

::include[../../php/examples/shop/docs/app/Results/RotateApiKey.php#actions/results-and-undo/reveal]{meta='title="app/Admin/Actions/RotateApiKey.php"'}

The values open in a dialog, each with a button that copies it. The dialog stays until the user presses **Done**, and no toast appears. Without a :rust[`description`]:go[`Description`]:php[`description`], it says "Copy this now: it won't be shown again".

Halogen sends the values with the next page and keeps them nowhere else. The [activity log](../resources/activity-log.md) only says that the action ran. In your own database, store a hash of a key and not the key itself.

:::warning
Never put such a value in a toast, in [data](#returning-data) or in a [reported change](#reporting-changes-outside-the-record). Halogen may store those or send them to a script.
:::

Only the panel's pages run such an action, because nothing else can show the dialog. The [HTTP API](../ai-and-api/http-api.md), the [MCP server](../ai-and-api/mcp-server.md) and the assistant refuse it before your handler runs.

It works on a record, in the header of a list or a page, and on a selection that is [handled in one call](bulk-actions.md#handling-the-selection-in-one-call). It can't make a file or run [on the queue](queued-actions.md), and the panel's test refuses one that does.

## Running an action from a toast

A toast may offer the next step. For example, once a payment arrives, your team may want to ship the order. :rust[Use `run` on the toast's button with the resource, the action and the order's number:]:go[Get the action's address from the resource's `RunURL` and pass it to the button's `RunURL`:]:php[Get the action's address from the resource's `runUrl` and pass it to the button's `runUrl`:]

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/2]{meta='title="src/payments.rs"'}

::include[../../go/examples/shop/docs/actions/results/payments/payments.go#actions/results/2]{meta='title="payments/payments.go"'}

::include[../../php/examples/shop/docs/app/Notifications/Messages.php#actions/results/2]

This works for actions without fields, which don't [require a version](#requiring-the-version-the-user-saw). Halogen checks access and the rate limit when someone presses the button, not when you send the toast. To close the toast at the same time, use :rust[`close`]:go[`Close`]:php[`close`].

## Returning data

If a script or an AI assistant runs your action, it may need more than a message. You may add values to the answer using :rust[`data`]:go[`Data`]:php[`data`]:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results-and-undo/data]{meta='title="src/admin/actions/book_pickup.rs"'}

::include[../../go/examples/shop/docs/actions/results/outcomes/outcomes.go#actions/results-and-undo/data]{meta='title="admin/book_pickup.go"'}

::include[../../php/examples/shop/docs/app/Results/Data/BookPickup.php#actions/results-and-undo/data]{meta='title="app/Admin/Actions/BookPickup.php"'}

The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) include these values in their answer. The panel never shows them. The values must be ones that can be written as JSON. Otherwise, the answer is `500`.

:::warning
Anyone who may run the action through the API can read these values, so leave out anything private.
:::

In your own code, read them back with :rust[`data_value`]:go[`DataValue`]:php[the result's `data` property].

### Reporting changes outside the record

Halogen compares the record before and after a run, so clients and the [activity log](../resources/activity-log.md) can see what changed. It can't see a change you make somewhere else, such as in a warehouse system. You may report that using :rust[`changed`]:go[`action.Changed`]:php[`changed`]:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results-and-undo/changes]{meta='title="src/admin/actions/move_product.rs"'}

::include[../../go/examples/shop/docs/actions/results/outcomes/outcomes.go#actions/results-and-undo/changes]{meta='title="admin/move_product.go"'}

::include[../../php/examples/shop/docs/app/Results/Data/MoveProduct.php#actions/results-and-undo/changes]{meta='title="app/Admin/Actions/MoveProduct.php"'}

Pass four values to :rust[`ActionChange::new`]:go[`action.NewChange`]:php[`ActionChange::make`]: a name for your code, a label for people, the value before and the value after. The values may be anything that can be written as JSON. To hide both values, add :rust[`secret`]:go[`Secret`]:php[`secret`] to the change.

This only works while an action runs on one record, and :rust[returns an error]:go[returns an error]:php[throws an exception] anywhere else.

## Showing the change right away [#optimistic]

By default, a row changes once the server answers. If you already know the outcome, you may show it at once using :rust[`optimistic`]:go[`Optimistic`]:php[`optimistic`].

Start with :rust[`RowPatch::new`]:go[`action.NewRowPatch`]:php[`RowPatch::make`] and call :rust[`set`]:go[`Set`]:php[`set`] for each column that changes. It takes the :rust[model's column]:go[field's pointer]:php[column] and the value to show, and the two types must match:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/mark_as_shipped.go#actions/results/optimistic-1]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/app/Admin/Actions/MarkAsShipped.php#actions/results/optimistic-1]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

The row says **Shipped** as soon as someone presses the button. The server's answer then replaces it. If the action fails, the row goes back to what it was.

This works in lists, relation managers and table widgets. The action can't have fields or run on the queue. In a record's header there's no row to change. A column that shows Markdown or HTML waits for the server's answer.

Halogen doesn't check whether someone edited the record first. If that matters, add [a version check](#requiring-the-version-the-user-saw).

### Changing several rows

A bulk action works the same way. Only selected rows on the current page change, and only those the action may run on:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-2]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/mark_selected_as_shipped.go#actions/results/optimistic-2]{meta='title="admin/mark_selected_as_shipped.go"'}

::include[../../php/examples/shop/app/Admin/Actions/MarkSelectedAsShipped.php#actions/results/optimistic-2]{meta='title="app/Admin/Actions/MarkSelectedAsShipped.php"'}

If the server skips an order, its row shows the stored value again.

### Reading the current value

A switch such as "featured" depends on what the row shows. You may build the change from the record using :rust[`optimistic_with`]:go[`OptimisticFunc`]:php[`optimisticUsing`]:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-3]{meta='title="src/admin/actions/toggle_featured.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/toggle_featured.go#actions/results/optimistic-3]{meta='title="admin/toggle_featured.go"'}

::include[../../php/examples/shop/docs/app/Results/ToggleFeatured.php#actions/results/optimistic-3]{meta='title="app/Admin/Actions/ToggleFeatured.php"'}

Halogen then also checks that nobody else changed the product in the meantime. If you call both methods, the last one counts.

### Requiring the version the user saw

Before a refund, the order should still be the one your team looked at. You may stop the action if someone changed it since using :rust[`requires_version`]:go[`RequiresVersion`]:php[`requiresVersion`]:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/optimistic-4]{meta='title="src/admin/actions/refund_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/optimistic/refund_order.go#actions/results/optimistic-4]{meta='title="admin/refund_order.go"'}

::include[../../php/examples/shop/docs/app/Pages/Version/RefundOrder.php#actions/results/optimistic-4]{meta='title="app/Admin/Actions/RefundOrder.php"'}

This example only shows the check. Its handler doesn't refund anything.

The user sees "The order has changed. Reload and try again." and may look again. A [bulk action](bulk-actions.md) skips orders that have changed and continues with the others.

The panel sends the version for you. A request from your own code must [send it too](../resources/editing-records.md#saving-from-your-own-code), or Halogen refuses it.

## Offering undo [#undo]

:rust[If your action changes fields that are on the resource's form, Halogen can put them back for you.]:go[If your action changes fields that are on the resource's form, Halogen can put them back for you.]:php[If your action changes columns of the record, Halogen can put them back for you.] Call :rust[`undoable`]:go[`Undoable`]:php[`undoable`] in the definition:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/undo-1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/actions/results/undo/ship.go#actions/results/undo-1]{meta='title="admin/ship.go"'}

::include[../../php/examples/shop/docs/app/Undo/MarkSelectedAsShipped.php#actions/results/undo-1]{meta='title="app/Admin/MarkSelectedAsShipped.php"'}

The toast then has an **Undo** button. :rust[For this action, the form needs both the status and the shipping time, or only one of them comes back.]:go[For this action, the form needs both the status and the shipping time, or only one of them comes back.]:php[Here it brings back both the status and the shipping time.]

Only the person who ran the action can undo it. The offer works once and lasts ten minutes, or until the toast closes. After that, the answer is `404`.

Before it restores anything, Halogen checks that the user may update the record:rust[, that the values are still valid]:go[, that the values are still valid] and that nobody changed the record since. In a selection, it restores the records it can and counts the others.

The records are restored in one transaction. If something unexpected fails, none of them change, and the user may try again within the same ten minutes. A [resource without a database table](../resources/custom-data-sources.md) saves each record on its own, so some may already be restored.

Hidden values, such as a password, can't come back. Halogen never keeps their old value.:php[ This covers the password fields of the form and what your model lists in `$hidden`. If the action changed nothing else, the toast has no **Undo** button.]

If you turn off version checks, undo may overwrite a change someone made after the action. You do this :rust[using `without_version_check`]:go[using `WithoutVersionCheck`]:php[by returning `false` from `hasVersionCheck`].

Undo works for actions on a record or a selection. It isn't offered for an action [on the queue](queued-actions.md), or in a relation manager whose resource is nested under a parent.

### Writing your own undo

Halogen only restores the record's own :rust[form fields]:go[form fields]:php[columns]. It can't take back an email, a file, a password or a change to another record.

If cancelling an order also puts its items back in stock, you may write a second action that does the opposite. Pass it to :rust[`undo`]:go[`Undo`]:php[`undo`] on the result:

::include[../../rust/examples/shop/docs/actions/src/results.rs#actions/results/undo-2]{meta='title="src/admin/actions/cancel_order.rs"'}

::include[../../go/examples/shop/docs/actions/results/undo/cancel.go#actions/results/undo-2]{meta='title="admin/cancel.go"'}

::include[../../php/examples/shop/docs/app/Undo/CancelOrder.php#actions/results/undo-2]{meta='title="app/Admin/CancelOrder.php"'}

::include[../../php/examples/shop/docs/app/Undo/ReopenOrder.php#actions/results/undo-2]{meta='title="app/Admin/ReopenOrder.php"'}

Add both actions to the resource, or to the relation manager whose rows offer the first. The second one must run on one record, without fields, a download or a [required version](#requiring-the-version-the-user-saw). Halogen checks its policy before showing the button and again when someone presses it.

If someone bought the items in the meantime, reopening stops with "There isn't enough stock to reopen this order." :rust[Turn on `database_transactions` so that the stock and the status change together.]:go[Turn on `DatabaseTransactions` so that the stock and the status change together.]:php[Each action runs in a transaction, so the stock and the status change together.]

If the action is also :rust[`undoable`]:go[`Undoable`]:php[`undoable`], the toast offers your own action. The automatic undo would only put the :rust[fields]:go[fields]:php[columns] back and leave the stock as it is.

### Restoring a deleted record

If your resource [keeps deleted records](../resources/deleting-records.md), the toast after a delete offers to restore the record to anyone who may. After a bulk delete, it restores the records together. You don't need to add anything for this. If you restore records with an action of your own, [turn the built-in restore off](../resources/deleting-records.md#using-your-own-restore) in the policy.

If your team should be able to restore a record later, list :rust[`RestoreAction`]:go[`action.NewRestoreAction`]:php[`RestoreAction`] too. See [Deleting and restoring](built-in-actions.md#deleting-and-restoring).

## Available methods

These methods build an action's result, its instant change and its undo.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Message | `success`, `danger` | `action.Success`, `action.Danger` | `success`, `danger` | Show a green or red toast. |
| Notification | `notify` | `action.Notify` | `notify` | Show a notification of your own. |
| No message | `none` | `action.None` | `none` | Finish without a toast. |
| Unfinished work | `partial`, `ActionStep::new`, `reason` | `action.Partial`, `action.NewStep`, `Reason` | `partial`, `Step::make`, `reason` | List the steps that worked and those that didn't. |
| Reading a result | `is_partial`, `data_value` | `IsPartial`, `DataValue` | `isPartial` | Check for missing steps or read the data. |
| Next page | `redirect`, `redirect_external` | `Redirect`, `RedirectExternal` | `redirect`, `redirectExternal` | Open a page in the panel or outside it. |
| Another tab | `open_in_new_tab` | `OpenInNewTab` | `openInNewTab` | Open that page in a tab of its own. |
| File | `downloads`, `download` | `Downloads`, `action.Download` | `downloads`, `download` | Send a file. |
| File in the page | `openable` | `Openable` | `openable` | Open the file over the page. |
| Values to copy | `reveals`, `reveal`, `RevealedValues::new`, `description`, `value` | `Reveals`, `action.Reveal`, `action.NewRevealedValues`, `Description`, `Value` | `reveals`, `reveal`, `RevealedValues::make`, `description`, `value` | Show values once, with a button that copies each. |
| Button in a toast | `NotificationAction::run`, `close` | `RunURL`, `Close` | `runUrl`, `close` | Run an action from a toast. |
| Data | `data` | `Data` | `data` | Add values for scripts and assistants. |
| Outside changes | `changed`, `ActionChange::new`, `secret` | `action.Changed`, `action.NewChange`, `Secret` | `changed`, `ActionChange::make`, `secret` | Report a change Halogen can't see. |
| Instant change | `optimistic`, `optimistic_with` | `Optimistic`, `OptimisticFunc` | `optimistic`, `optimisticUsing` | Change the row before the server answers. |
| Columns to change | `RowPatch::new`, `set` | `action.NewRowPatch`, `Set` | `RowPatch::make`, `set` | List the values the row shows. |
| Version check | `requires_version` | `RequiresVersion` | `requiresVersion` | Stop if the record changed since the user saw it. |
| Automatic undo | `undoable` | `Undoable` | `undoable` | Offer to restore the form's fields. |
| Your own undo | `undo` | `Undo` | `undo` | Offer an action that does the opposite. |
