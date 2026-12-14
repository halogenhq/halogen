// Package widget runs the widgets of the Go edition's page "Write a widget".
package widget

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	shop "shop/admin"
	shopwidgets "shop/admin/widgets"
	"shop/database/factories"
	dashboard "shop/docs/widgets/write-a-widget/dashboard"
	named "shop/docs/widgets/write-a-widget/named"
	resource "shop/docs/widgets/write-a-widget/resource"
	widgets "shop/docs/widgets/write-a-widget/widgets"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

// complete adds what Shop's orders need beside the example's resources.
func complete(panel *halogen.Panel[models.User]) *halogen.Panel[models.User] {
	return panel.DatabaseNotifications(shop.Notifications).Resources(shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
}

func TestTheOrdersToShipCountTheQueueAndTheRevenueIsTheAdmins(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = complete(halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
			Dashboards(dashboard.ShopDashboard()).Widgets(halogenwidgets.New(widgets.OrdersToShip{}).Eager()).
			Resources(resource.Orders()))
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	page := client.ActingAs(&admin).Get("/admin").AssertOK()
	halogentest.AssertWidgetVisible[shopwidgets.ShopOverview](t, page)
	stats := halogentest.StatsOverviewData[widgets.OrdersToShip](t, page)
	if len(stats.Stats) != 2 || stats.Stats[0].Label != "Pending" || !strings.Contains(*stats.Stats[0].URL, "/admin/orders?filter%5Btab%5D=pending") {
		t.Errorf("the orders to ship are %+v, the first at %s", stats, *stats.Stats[0].URL)
	}
	halogentest.AssertWidgetHidden[shopwidgets.ShopOverview](t, client.ActingAs(&staff).Get("/admin").AssertOK())
	client.ActingAs(&admin).Get("/admin/orders").AssertOK()
}

func TestTheBootRefusesTwoWidgetsOfOneName(t *testing.T) {
	err := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		Dashboards(halogen.NewDashboard[models.User, struct{}]("").Widgets(halogenwidgets.New(widgets.OrdersToShip{}), halogenwidgets.New(named.ShippingQueue{}))).
		Check()
	const want = `halogen: the admin panel's dashboard at "": its widgets widgets.OrdersToShip and widgets.ShippingQueue share the name orders-to-ship: give one of them another with a Name method`
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Fatalf("the boot error %v doesn't say %q", err, want)
	}
}

func TestTheBootRefusesAWidgetAddedTwice(t *testing.T) {
	err := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).
		Dashboards(halogen.NewDashboard[models.User, struct{}]("").Widgets(halogenwidgets.New(widgets.OrdersToShip{}), halogenwidgets.New(widgets.OrdersToShip{}))).
		Check()
	const want = `halogen: the admin panel's dashboard at "": its widgets place the orders-to-ship widget twice: place it once`
	if err == nil || !strings.Contains(err.Error(), want) {
		t.Fatalf("the boot error %v doesn't say %q", err, want)
	}
}
