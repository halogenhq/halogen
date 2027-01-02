# Results & Undo

Tell your team what an action did, send them somewhere, give them a file or a key, or let them take it back.

## Introduction

When an action finishes, your handler returns a result. The simplest one is a message, such as "Order #10265 cancelled." It appears as a toast in the corner of the page.

A toast may also have a body and a button. This one names the order, reminds your team to write to the customer and links to the customer's page:

```go title="admin/cancel_order.go" preview="A toast saying Order #10265 cancelled, with the line Let the customer know why and an Open customer link."
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// CancelOrder calls off an order and offers the customer's page, to tell
// them why. Customers is the panel's customers resource.
type CancelOrder struct {
	Customers *halogen.Resource[models.Customer, models.User]
}

func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.RequiresConfirmation()
}

func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.UpdateOrder(order)(ctx, user)
}

func (c CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, order, db.Values{"status": models.OrderStatusCancelled}); err != nil {
		return nil, err
	}
	customer, err := model.Query[models.Customer]().WhereEq("id", order.CustomerID).First(ctx)
	if err != nil {
		return nil, err
	}
	url, err := c.Customers.EditURL(ctx, &customer)
	if err != nil {
		return nil, err
	}

	return action.Notify(Cancelled(order.Number, url)), nil
}

// Cancelled is the toast, which stays until the user closes it.
func Cancelled(number, customerURL string) *halogen.Notification {
	return halogen.NewNotification("Order #" + number + " cancelled.").
		Status(schema.StatusSuccess).
		Body("Let the customer know why.").
		Persistent().
		Actions(halogen.NewNotificationAction("Open customer").URL(customerURL))
}

```

`action.Success` takes a text. To send a [notification](../panels/notifications.md) with a body and buttons, use `action.Notify`. The `Persistent` call keeps the toast open until someone closes it.

## Choosing the message

Not every run ends well. You may choose the message that fits:

- `action.Danger` says that the action couldn't do its job. If the action has a window, it stays open with what the user typed, so they can correct it and try again, or cancel.
- `action.Notify` lets you choose the status yourself.
- `action.None` says nothing.

```go title="admin/check_parcel.go"

// Handle says what stands between the order and its customer.
func (CheckParcel) Handle(_ context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	switch order.Status {
	case models.OrderStatusPending:
		return action.Danger("The payment hasn't cleared yet."), nil
	case models.OrderStatusShipped:
		return action.Notify(halogen.NewNotification("The parcel is already on its way.").
			Status(schema.StatusInfo)), nil
	}

	return action.None(), nil
}

```

A page's `SubmitFunc` returns a notification instead of a result. If you return `nil, nil` there, the page says "Saved".

If you can't tell whether the work was done, such as when a payment provider doesn't answer, send a warning using `action.Notify`. It closes the window, so nobody runs the action a second time by accident.

:::warning
A red toast doesn't undo what the handler already saved. To roll back, return an error and turn on `DatabaseTransactions` for the panel.
:::

### Reporting work that's half done

Suppose the card was charged, but the carrier couldn't print a label. Neither "done" nor "failed" is true. You may list what worked and what didn't using `action.Partial`. Each step is an `action.NewStep` with the text to show:

```go title="admin/ship_with_carrier.go"
import "halogenhq.dev/halogen/action"

// labelRefused reports a shipment whose card was charged but whose label
// the carrier didn't print.
func labelRefused() *action.Result {
	return action.Partial(
		[]*action.Step{action.NewStep("Charged the card")},
		[]*action.Step{action.NewStep("Printed the shipping label").Reason("The carrier's service is down")},
	)
}

```

The toast is a warning titled "Done in part". You may explain why a step failed using `Reason`. Save enough on the order to print the label later without charging the card again.

If your own code receives a result, `IsPartial` tells you whether some steps are missing.

## Opening a page afterwards

You may send the user to another page using `Redirect`. For an address outside the panel, use `RedirectExternal`. To leave the panel open, add `OpenInNewTab`:

```go title="admin/take_phone_order.go"

// OpenOrder opens the page of order in orders, the panel's orders resource.
func OpenOrder(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) (*action.Result, error) {
	edit, err := orders.EditURL(ctx, order)
	if err != nil {
		return nil, err
	}

	return action.Success("Order placed.").Redirect(edit), nil
}

// OpenCarrier opens the carrier's site in a tab of its own.
func OpenCarrier(order *models.Order) *action.Result {
	return action.Success("Pickup booked.").
		RedirectExternal("https://carrier.example/track/" + order.Number).
		OpenInNewTab()
}

```

Build addresses inside the panel with [resource links](../resources/labels-and-urls.md#linking). An external address must be a safe one, such as `https`. Any other scheme answers `500`.

## Downloading a file

If the action makes a file, call `Downloads` in its definition and return `action.Download`. This one writes a packing slip:

```go title="admin/download_packing_slip.go"
import (
	"context"
	"fmt"
	"io"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// DownloadPackingSlip hands the warehouse the order's packing slip, as CSV.
type DownloadPackingSlip struct{}

func (DownloadPackingSlip) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Packing slip").Icon(schema.IconDownload).Downloads()
}

func (DownloadPackingSlip) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (DownloadPackingSlip) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).With("product").Get(ctx)
	if err != nil {
		return nil, err
	}
	name := "packing-slip-" + order.Number + ".csv"

	return action.Download(name, func(w io.Writer) error {
		if _, err := fmt.Fprintf(w, "Order,%s\nShip to,%s\n\nQuantity,SKU\n", order.Number, order.ShippingCountry); err != nil {
			return err
		}
		for _, item := range items {
			sku := ""
			if item.Product != nil {
				sku = item.Product.SKU
			}
			if _, err := fmt.Fprintf(w, "%d,%s\n", item.Quantity, sku); err != nil {
				return err
			}
		}
		return nil
	}), nil
}

```

The browser first gets a link that works once and only for five minutes. Your handler runs when the browser follows it, after another access check. No toast appears.

A PDF, an image or a ZIP file goes into the same response. If you make PDFs with a library, write its bytes in the function that `action.Download` takes.

You may download from a record, a selection, and the header of a list, a page or a dashboard. It also works in a [relation manager](../resources/managing-relationships.md) and [on the queue](queued-actions.md#files), but not in the user menu or a form.

### Opening the file in the page

Your team may only want to read a file, such as an invoice. Call `Openable` in place of `Downloads`, and the file opens over the page:

```go title="admin/open_invoice.go"
import (
	"context"
	"io"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OpenInvoice shows the order's invoice, which the accounts keep as a PDF.
type OpenInvoice struct{}

func (OpenInvoice) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Invoice").Icon(schema.IconFileText).Openable()
}

func (OpenInvoice) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (OpenInvoice) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	disk, path := storage.Use("local"), "invoices/"+order.Number+".pdf"
	if missing, err := disk.Missing(ctx, path); err != nil {
		return nil, err
	} else if missing {
		return action.Danger("This order has no invoice yet."), nil
	}
	invoice, err := disk.Get(ctx, path)
	if err != nil {
		return nil, err
	}

	return action.Download("invoice-"+order.Number+".pdf", func(w io.Writer) error {
		_, err := w.Write(invoice)
		return err
	}), nil
}

```

It opens in the same viewer as the files of a record, where your team may also download it. The viewer shows [images, PDFs, audio and video](../infolists/file-entry.md#which-files-open). Any other type of file downloads instead.

### Where Halogen keeps the file

Halogen keeps the file of an action that opens it, runs in a relation manager or runs on the queue. Your handler then runs once, as soon as someone presses the button or the job starts, and not when the browser follows a link.

The file goes on the panel's [private disk](../production/queues-and-files.md#files). Only the person who ran the action gets a link to it, which works for about half an hour. The file stays there for a week, or for [the time you choose](../production/queues-and-files.md#keeping-exports-longer).

If that disk is a bucket, allow it in your [content security policy](../production/security.md#allowing-the-files-of-a-disk), so that images, audio and video open over the page.

### One file for a selection

To put several records in one file, use an [`action.BulkCollection`](bulk-actions.md#handling-the-selection-in-one-call). This one lists what the warehouse needs to fetch for the selected orders:

```go title="admin/download_picking_list.go"
import (
	"context"
	"encoding/csv"
	"io"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// DownloadPickingList lists what to fetch for the selected orders, as CSV.
type DownloadPickingList struct{}

func (DownloadPickingList) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Picking list").Icon(schema.IconDownload).Downloads()
}

func (DownloadPickingList) Authorize(context.Context, *models.User, *models.Order) error {
	return nil
}

func (DownloadPickingList) Handle(ctx context.Context, orders []*models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	rows := [][]string{{"Order", "SKU", "Quantity"}}
	for _, order := range orders {
		items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).With("product").Get(ctx)
		if err != nil {
			return nil, err
		}
		for _, item := range items {
			if item.Product != nil {
				rows = append(rows, []string{order.Number, item.Product.SKU, strconv.Itoa(int(item.Quantity))})
			}
		}
	}
	if len(rows) == 1 {
		return action.Danger("These orders have no items."), nil
	}

	return action.Download("picking-list.csv", func(w io.Writer) error {
		return csv.NewWriter(w).WriteAll(rows)
	}), nil
}

```

The file leaves out the orders that this user may not take, and a toast says how many. If none are left, there's no file.

Halogen checks each order again when the browser follows the link. If one of them was deleted or refused since, there's no file, and the toast says which one.

When there's nothing to write, return a message as this handler does. The user sees it in place of an empty file.

### A file from a header

An action on [no record](index.md#running-an-action-without-a-record) downloads the same way. This one goes in the header of the product list:

```go title="admin/download_stock_list.go"
import (
	"context"
	"encoding/csv"
	"io"
	"strconv"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// DownloadStockList downloads how many of each product are left, as CSV.
type DownloadStockList struct{}

func (DownloadStockList) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Stock list").Icon(schema.IconDownload).Downloads()
}

func (DownloadStockList) Authorize(context.Context, *models.User) error {
	return nil
}

func (DownloadStockList) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	products, err := model.Query[models.Product]().OrderBy("sku").Get(ctx)
	if err != nil {
		return nil, err
	}

	return action.Download("stock-list.csv", func(w io.Writer) error {
		rows := [][]string{{"SKU", "Stock"}}
		for _, product := range products {
			rows = append(rows, []string{product.SKU, strconv.Itoa(int(product.Stock))})
		}
		return csv.NewWriter(w).WriteAll(rows)
	}), nil
}

```

To download the rows of a list as your team filtered them, use an [export](../resources/exporting.md).

## Showing a value once

Some actions make a value that nobody should be able to read later, such as an API key or a private link. Call `Reveals` in the definition and return `action.Reveal` with a title and each value under its label:

```go title="admin/rotate_api_key.go"
import (
	"context"
	"fmt"

	"go.laravel.com/str"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// RotateAPIKey replaces the key that a customer orders with.
type RotateAPIKey struct{}

func (RotateAPIKey) Definition(d *action.Definition[models.Customer, struct{}]) *action.Definition[models.Customer, struct{}] {
	return d.Label("Rotate API key").RequiresConfirmation().Reveals()
}

func (RotateAPIKey) Authorize(ctx context.Context, user *models.User, customer *models.Customer) error {
	return policies.UpdateCustomer(customer)(ctx, user)
}

func (RotateAPIKey) Handle(ctx context.Context, customer *models.Customer, _ *models.User, _ struct{}) (*action.Result, error) {
	id, secret, err := rotateKey(ctx, customer)
	if err != nil {
		return nil, err
	}

	return action.Reveal(action.NewRevealedValues("API key rotated").
		Description("Copy the key now. The old one stopped working.").
		Value("Key ID", id).
		Value("API key", secret)), nil
}

```

The values open in a dialog, each with a button that copies it. The dialog stays until the user presses **Done**, and no toast appears. Without a `Description`, it says "Copy this now: it won't be shown again".

Halogen sends the values with the next page and keeps them nowhere else. The [activity log](../resources/activity-log.md) only says that the action ran. In your own database, store a hash of a key and not the key itself.

:::warning
Never put such a value in a toast, in [data](#returning-data) or in a [reported change](#reporting-changes-outside-the-record). Halogen may store those or send them to a script.
:::

Only the panel's pages run such an action, because nothing else can show the dialog. The [HTTP API](../ai-and-api/http-api.md), the [MCP server](../ai-and-api/mcp-server.md) and the assistant refuse it before your handler runs.

It works on a record, in the header of a list or a page, and on a selection that is [handled in one call](bulk-actions.md#handling-the-selection-in-one-call). It can't make a file or run [on the queue](queued-actions.md), and the panel's test refuses one that does.

## Running an action from a toast

A toast may offer the next step. For example, once a payment arrives, your team may want to ship the order. Get the action's address from the resource's `RunURL` and pass it to the button's `RunURL`:

```go title="payments/payments.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/admin"
	"shop/models"
)

// PaymentCleared tells the user that order is paid, with a button that
// ships it from orders, the panel's orders resource.
func PaymentCleared(ctx context.Context, orders *halogen.Resource[models.Order, models.User], order *models.Order) error {
	ship, err := orders.RunURL[admin.MarkAsShipped](ctx, order)
	if err != nil {
		return err
	}

	return halogen.NewNotification("Order #" + order.Number + " is paid").
		Status(schema.StatusSuccess).
		Actions(halogen.NewNotificationAction("Mark as shipped").Button().RunURL(ship).Close()).
		Send(ctx)
}

```

This works for actions without fields, which don't [require a version](#requiring-the-version-the-user-saw). Halogen checks access and the rate limit when someone presses the button, not when you send the toast. To close the toast at the same time, use `Close`.

## Returning data

If a script or an AI assistant runs your action, it may need more than a message. You may add values to the answer using `Data`:

```go title="admin/book_pickup.go"

// Pickup is what the carrier answered.
type Pickup struct {
	Reference string `json:"reference"`
}

// Booked carries the pickup's reference beside the toast.
func Booked(reference string) *action.Result {
	return action.Success("Pickup booked.").Data(Pickup{Reference: reference})
}

```

The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) include these values in their answer. The panel never shows them. The values must be ones that can be written as JSON. Otherwise, the answer is `500`.

:::warning
Anyone who may run the action through the API can read these values, so leave out anything private.
:::

In your own code, read them back with `DataValue`.

### Reporting changes outside the record

Halogen compares the record before and after a run, so clients and the [activity log](../resources/activity-log.md) can see what changed. It can't see a change you make somewhere else, such as in a warehouse system. You may report that using `action.Changed`:

```go title="admin/move_product.go"

// MoveTo moves product to shelf and reports where it stood.
func MoveTo(ctx context.Context, product *models.Product, shelf string) (*action.Result, error) {
	before, err := moveStock(ctx, product, shelf)
	if err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("shelf", "Shelf", before, shelf)); err != nil {
		return nil, err
	}

	return action.Success("Product moved."), nil
}

```

Pass four values to `action.NewChange`: a name for your code, a label for people, the value before and the value after. The values may be anything that can be written as JSON. To hide both values, add `Secret` to the change.

This only works while an action runs on one record, and returns an error anywhere else.

## Showing the change right away

By default, a row changes once the server answers. If you already know the outcome, you may show it at once using `Optimistic`.

Start with `action.NewRowPatch` and call `Set` for each column that changes. It takes the field's pointer and the value to show, and the two types must match:

```go title="admin/mark_as_shipped.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkAsShipped hands an open order to the carrier, and shows it as shipped
// in its row while the request runs.
type MarkAsShipped struct{}

func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck).Optimistic(func(o *models.Order) *action.RowPatch {
		return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
	})
}

func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	shipped := db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}
	if err := model.Update(ctx, order, shipped); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

```

The row says **Shipped** as soon as someone presses the button. The server's answer then replaces it. If the action fails, the row goes back to what it was.

This works in lists, relation managers and table widgets. The action can't have fields or run on the queue. In a record's header there's no row to change. A column that shows Markdown or HTML waits for the server's answer.

Halogen doesn't check whether someone edited the record first. If that matters, add [a version check](#requiring-the-version-the-user-saw).

### Changing several rows

A bulk action works the same way. Only selected rows on the current page change, and only those the action may run on:

```go title="admin/mark_selected_as_shipped.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkSelectedAsShipped hands every selected order that is still open to
// the carrier, and shows them as shipped while the run writes them.
type MarkSelectedAsShipped struct{}

func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").
		Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(func(o *models.Order) *action.RowPatch {
			return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
		})
}

func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return model.Update(ctx, order, db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()})
}

```

If the server skips an order, its row shows the stored value again.

### Reading the current value

A switch such as "featured" depends on what the row shows. You may build the change from the record using `OptimisticFunc`:

```go title="admin/toggle_featured.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ToggleFeatured puts a product on the home page, or takes it off, and
// shows its new flag in its row at once.
type ToggleFeatured struct{}

func (ToggleFeatured) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.Icon(schema.IconStar).OptimisticFunc(func(product *models.Product) *action.RowPatch {
		return action.NewRowPatch().Set(&product.Featured, !product.Featured)
	})
}

func (ToggleFeatured) Authorize(ctx context.Context, user *models.User, product *models.Product) error {
	return policies.UpdateProduct(product)(ctx, user)
}

func (ToggleFeatured) Handle(ctx context.Context, product *models.Product, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := model.Update(ctx, product, db.Values{"featured": !product.Featured}); err != nil {
		return nil, err
	}

	return action.None(), nil
}

```

Halogen then also checks that nobody else changed the product in the meantime. If you call both methods, the last one counts.

### Requiring the version the user saw

Before a refund, the order should still be the one your team looked at. You may stop the action if someone changed it since using `RequiresVersion`:

```go title="admin/refund_order.go"
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// RefundOrder refuses an order that changed since the user reviewed it.
type RefundOrder struct{}

func (RefundOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Refund").
		Icon(schema.IconUndo2).
		Color(schema.ColorDanger).
		RequiresConfirmation().
		RequiresVersion()
}

```

This example only shows the check. Its handler doesn't refund anything.

The user sees "The order has changed. Reload and try again." and may look again. A [bulk action](bulk-actions.md) skips orders that have changed and continues with the others.

The panel sends the version for you. A request from your own code must [send it too](../resources/editing-records.md#saving-from-your-own-code), or Halogen refuses it.

## Offering undo

If your action changes fields that are on the resource's form, Halogen can put them back for you. Call `Undoable` in the definition:

```go title="admin/ship.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkSelectedAsShipped marks each open order in the selection as shipped.
type MarkSelectedAsShipped struct{}

// Definition updates the rows immediately and offers Undo after the run.
func (MarkSelectedAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Mark as shipped").Icon(schema.IconTruck).
		DeselectRecordsAfterCompletion().
		Optimistic(func(o *models.Order) *action.RowPatch {
			return action.NewRowPatch().Set(&o.Status, models.OrderStatusShipped)
		}).
		Undoable()
}

// Authorize checks each order before shipping it.
func (MarkSelectedAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle records when the order left the warehouse.
func (MarkSelectedAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) error {
	return model.Update(ctx, order, db.Values{
		"status":     models.OrderStatusShipped,
		"shipped_at": date.Now(ctx).UTC(),
	})
}

```

The toast then has an **Undo** button. For this action, the form needs both the status and the shipping time, or only one of them comes back.

Only the person who ran the action can undo it. The offer works once and lasts ten minutes, or until the toast closes. After that, the answer is `404`.

Before it restores anything, Halogen checks that the user may update the record, that the values are still valid and that nobody changed the record since. In a selection, it restores the records it can and counts the others.

The records are restored in one transaction. If something unexpected fails, none of them change, and the user may try again within the same ten minutes. A [resource without a database table](../resources/custom-data-sources.md) saves each record on its own, so some may already be restored.

Hidden values, such as a password, can't come back. Halogen never keeps their old value.

If you turn off version checks, undo may overwrite a change someone made after the action. You do this using `WithoutVersionCheck`.

Undo works for actions on a record or a selection. It isn't offered for an action [on the queue](queued-actions.md), or in a relation manager whose resource is nested under a parent.

### Writing your own undo

Halogen only restores the record's own form fields. It can't take back an email, a file, a password or a change to another record.

If cancelling an order also puts its items back in stock, you may write a second action that does the opposite. Pass it to `Undo` on the result:

```go title="admin/cancel.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"

	"shop/models"
	"shop/policies"
)

// CancelOrder releases the stock reserved for a pending order.
type CancelOrder struct{}

// Definition offers cancellation on pending orders.
func (CancelOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.VisibleFunc(func(o *models.Order) bool { return o.Status == models.OrderStatusPending })
}

// Authorize limits cancellation to pending orders the user may edit.
func (CancelOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order.Status != models.OrderStatusPending {
		return auth.Deny("Only a pending order can be cancelled.")
	}
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle returns the items and offers to reopen the order.
func (CancelOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := changeOrder(ctx, order, models.OrderStatusCancelled); err != nil {
		return nil, err
	}
	return action.Success("Order cancelled.").Undo[ReopenOrder](), nil
}

// ReopenOrder reserves the stock again.
type ReopenOrder struct{}

// Definition offers Reopen on cancelled orders.
func (ReopenOrder) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Label("Reopen").VisibleFunc(func(o *models.Order) bool {
		return o.Status == models.OrderStatusCancelled
	})
}

// Authorize checks the order again when the user chooses Reopen.
func (ReopenOrder) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	if order.Status != models.OrderStatusCancelled {
		return auth.Deny("Only a cancelled order can be reopened.")
	}
	return policies.UpdateOrder(order)(ctx, user)
}

// Handle puts the order back in the pending queue.
func (ReopenOrder) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := changeOrder(ctx, order, models.OrderStatusPending); err != nil {
		return nil, err
	}
	return action.Success("Order reopened."), nil
}

func changeOrder(ctx context.Context, order *models.Order, status models.OrderStatus) error {
	current, err := model.Query[models.Order]().WhereEq("id", order.ID).LockForUpdate().First(ctx)
	if err != nil {
		return err
	}
	if current.Status != order.Status {
		return auth.Deny("The order changed. Check its status.")
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).OrderBy("product_id").Get(ctx)
	if err != nil {
		return err
	}
	for _, item := range items {
		product, err := model.Query[models.Product]().WhereEq("id", item.ProductID).LockForUpdate().First(ctx)
		if err != nil {
			return err
		}
		units := int(item.Quantity)
		if status == models.OrderStatusPending {
			units = -units
		}
		if product.Stock+units < 0 {
			return auth.Deny("There isn't enough stock to reopen this order.")
		}
		if err := model.Update(ctx, &product, db.Values{"stock": product.Stock + units}); err != nil {
			return err
		}
	}
	return model.Update(ctx, order, db.Values{"status": status})
}

```

Add both actions to the resource, or to the relation manager whose rows offer the first. The second one must run on one record, without fields, a download or a [required version](#requiring-the-version-the-user-saw). Halogen checks its policy before showing the button and again when someone presses it.

If someone bought the items in the meantime, reopening stops with "There isn't enough stock to reopen this order." Turn on `DatabaseTransactions` so that the stock and the status change together.

If the action is also `Undoable`, the toast offers your own action. The automatic undo would only put the fields back and leave the stock as it is.

### Restoring a deleted record

If your resource [keeps deleted records](../resources/deleting-records.md), the toast after a delete offers to restore the record to anyone who may. After a bulk delete, it restores the records together. You don't need to add anything for this.

If your team should be able to restore a record later, list `action.NewRestoreAction` too. See [Deleting and restoring](built-in-actions.md#deleting-and-restoring).

## Available methods

These methods build an action's result, its instant change and its undo.

| Option | Method | Does |
|---|---|---|
| Message | `action.Success`, `action.Danger` | Show a green or red toast. |
| Notification | `action.Notify` | Show a notification of your own. |
| No message | `action.None` | Finish without a toast. |
| Unfinished work | `action.Partial`, `action.NewStep`, `Reason` | List the steps that worked and those that didn't. |
| Reading a result | `IsPartial`, `DataValue` | Check for missing steps or read the data. |
| Next page | `Redirect`, `RedirectExternal` | Open a page in the panel or outside it. |
| Another tab | `OpenInNewTab` | Open that page in a tab of its own. |
| File | `Downloads`, `action.Download` | Send a file. |
| File in the page | `Openable` | Open the file over the page. |
| Values to copy | `Reveals`, `action.Reveal`, `action.NewRevealedValues`, `Description`, `Value` | Show values once, with a button that copies each. |
| Button in a toast | `RunURL`, `Close` | Run an action from a toast. |
| Data | `Data` | Add values for scripts and assistants. |
| Outside changes | `action.Changed`, `action.NewChange`, `Secret` | Report a change Halogen can't see. |
| Instant change | `Optimistic`, `OptimisticFunc` | Change the row before the server answers. |
| Columns to change | `action.NewRowPatch`, `Set` | List the values the row shows. |
| Version check | `RequiresVersion` | Stop if the record changed since the user saw it. |
| Automatic undo | `Undoable` | Offer to restore the form's fields. |
| Your own undo | `Undo` | Offer an action that does the opposite. |
