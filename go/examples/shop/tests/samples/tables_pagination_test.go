package samples

import (
	"net/url"
	"reflect"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/admin"
	"shop/database/factories"
	pagination "shop/docs/tables/search/pagination/admin"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestPastAndFutureOrderPages(t *testing.T) {
	for name, build := range map[string]func(*models.Order) *table.Table{"history": pagination.OrderHistory, "feed": pagination.OrderFeed} {
		t.Run(name, func(t *testing.T) {
			client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
				panel := admin.ForProducts(halogen.NewPanel("admin", policies.ViewPanel)).Renderer(react.New()).DatabaseNotifications(admin.Notifications).
					Resources(admin.Orders().Table(build), admin.Customers().Table(pagination.CustomersTable), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
				options.Packages = []laravel.Package{panel}
			}))
			staff := client.Create(factories.User.State(factories.Staff))
			browser := client.ActingAs(&staff)
			read := func(cursor string) schema.CursorPaginator {
				return browser.Get("/admin/orders?cursor=" + url.QueryEscape(cursor)).AssertOK().Prop[schema.CursorPaginator]("records")
			}
			first := read("")
			if first.NextCursor == nil || first.PrevCursor != nil {
				t.Fatal("expected only a next cursor")
			}
			second := read(*first.NextCursor)
			if second.PrevCursor == nil || !reflect.DeepEqual(first.Data, read(*second.PrevCursor).Data) {
				t.Fatal("did not return to the first orders")
			}
		})
	}
}

func TestThePagesBoot(t *testing.T) {
	for name, build := range map[string]func(*models.Order) *table.Table{
		"sizes":             pagination.OrdersTable,
		"all":               pagination.AllOrders,
		"both ends":         pagination.BothEnds,
		"simple":            pagination.SimpleOrders,
		"selection limit":   pagination.SmallBatches,
		"current page only": pagination.PageByPage,
		"lazy":              pagination.LateOrders,
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, admin.Orders().Table(build))
		})
	}
}
