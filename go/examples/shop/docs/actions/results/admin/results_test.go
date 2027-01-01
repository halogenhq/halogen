package admin

import (
	"context"
	"net/http"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	shop "shop/admin"
	"shop/database/factories"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// shipWithCarrier stands for the carrier's run that printed no label.
type shipWithCarrier struct{}

func (shipWithCarrier) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d
}

func (shipWithCarrier) Authorize(context.Context, *models.User, *models.Order) error { return nil }

func (shipWithCarrier) Handle(context.Context, *models.Order, *models.User, struct{}) (*action.Result, error) {
	return labelRefused(), nil
}

func TestTheResultsReachTheUser(t *testing.T) {
	customers := shop.Customers()
	// Shop's AI access opens its own actions, which these replace.
	orders := shop.Orders().RecordActions(
		action.NewRecordAction(CancelOrder{Customers: customers}),
		action.NewRecordAction(DownloadPackingSlip{}),
		action.NewRecordAction(OpenInvoice{}),
		action.NewRecordAction(shipWithCarrier{}),
	).ToolbarActions(action.NewBulkCollectionAction(DownloadPickingList{})).AI(func(*models.Order) *ai.Access { return ai.NewReadAccess() })
	products := shop.Products().IndexHeaderActions(action.NewResourceAction(DownloadStockList{}))
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := shop.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(shop.Notifications).
			Resources(orders, customers, shop.OrderItems(), products, shop.Categories(), shop.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	staff := client.Create(factories.User.State(factories.Staff))
	order := client.Create(factories.Order)
	record := "/admin/orders/" + order.Number
	browser := client.ActingAs(&staff).Client.From("/admin/orders")

	cancelled := halogentest.CallAction(browser, record, "cancel-order", nil)
	toasts := halogentest.Toasts(t, cancelled)
	if len(toasts) != 1 || toasts[0].Title != "Order #"+order.Number+" cancelled." {
		t.Fatalf("unexpected toasts %+v", toasts)
	}
	if buttons := toasts[0].Actions; len(buttons) != 1 || buttons[0].URL == nil || !strings.HasSuffix(*buttons[0].URL, "/admin/customers/"+strconv.FormatInt(order.CustomerID, 10)+"/edit") {
		t.Fatalf("the toast's buttons are %+v", buttons)
	}

	link := halogentest.CallAction(browser.WithoutRedirects(), record, "download-packing-slip", nil).
		AssertStatus(http.StatusFound).
		Header.Get("Location")
	slip := browser.Get(link).AssertOK().AssertDownload("packing-slip-" + order.Number + ".csv")
	rows := halogentest.ReadCSV(t, []byte(slip.Body))
	if len(rows) != 3 || rows[0][1] != order.Number || rows[2][1] != "SKU" {
		t.Fatalf("the packing slip is %q", rows)
	}
	browser.Get(link).AssertNotFound()

	link = halogentest.CallBulkAction(browser.WithoutRedirects(), "/admin/orders", "download-picking-list", []any{order.Number}, nil).
		AssertStatus(http.StatusFound).
		Header.Get("Location")
	browser.WithoutRedirects().Get(link).AssertRedirect("/admin/orders")

	item := client.Create(factories.OrderItem, func(i *models.OrderItem) { i.OrderID = order.ID })
	product := client.Find[models.Product](item.ProductID)
	link = halogentest.CallBulkAction(browser.WithoutRedirects(), "/admin/orders", "download-picking-list", []any{order.Number}, nil).
		AssertStatus(http.StatusFound).
		Header.Get("Location")
	rows = halogentest.ReadCSV(t, []byte(browser.Get(link).AssertOK().AssertDownload("picking-list.csv").Body))
	if len(rows) != 2 || rows[1][0] != order.Number || rows[1][1] != product.SKU {
		t.Fatalf("the picking list is %q", rows)
	}

	link = halogentest.CallAction(browser.From("/admin/products").WithoutRedirects(), "/admin/products", "download-stock-list", nil).
		AssertStatus(http.StatusFound).
		Header.Get("Location")
	rows = halogentest.ReadCSV(t, []byte(browser.Get(link).AssertOK().AssertDownload("stock-list.csv").Body))
	if !slices.ContainsFunc(rows, func(row []string) bool { return row[0] == product.SKU }) {
		t.Fatalf("the stock list is %q", rows)
	}

	if missing := halogentest.Toasts(t, halogentest.CallAction(browser, record, "open-invoice", nil)); len(missing) != 1 || missing[0].Title != "This order has no invoice yet." {
		t.Fatalf("the toasts of an order without an invoice are %+v", missing)
	}

	partial := halogentest.Toasts(t, halogentest.CallAction(browser, record, "ship-with-carrier", nil))
	if len(partial) != 1 || partial[0].Title != "Done in part" {
		t.Fatalf("unexpected partial toast %+v", partial)
	}
}
