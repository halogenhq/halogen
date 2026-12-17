package tests

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/database/factories"
	columns "shop/docs/tables/relationship-columns/admin"
	"shop/policies"
	"shop/tests"
)

func TestTheFraudRiskLoadsAfterTheRows(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders().Table(columns.FraudRiskTable), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	user := client.Create(factories.User)
	order := client.Create(factories.Order)
	list := client.ActingAs(&user).Get("/admin/orders?search=" + order.Number + "&lazy[]=" + order.Number).AssertOK()
	list.AssertPropMissing("records.data.0.fraud_risk")
	want := "Medium"
	if order.ShippingCountry == "US" || order.ShippingCountry == "CA" {
		want = "Low"
	} else if order.GiftWrap {
		want = "Review"
	}
	list.ReloadOnly("lazyStates").AssertProp("lazyStates."+order.Number+".fraud_risk", want)
}

func TestTheCarrierIsAskedOnceForThePagesDeliveries(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := admin.ContentLocales(halogen.NewPanel("admin", policies.ViewPanel)).
			Renderer(react.New()).
			DatabaseNotifications(admin.Notifications).
			Resources(admin.Orders().Table(columns.DeliveryTable), admin.Customers(), admin.OrderItems(), admin.Products(), admin.Categories(), admin.Tags())
		options.Packages = []laravel.Package{panel}
	}))
	user := client.Create(factories.User)
	shipped, packed := client.Create(factories.Order), client.Create(factories.Order)
	carrier := httpclienttest.New(client).
		Respond("api.carrier.example/tracking", httpclienttest.JSON(map[string]string{shipped.Number: "Out for delivery"}))

	list := client.ActingAs(&user).Get("/admin/orders?lazy[]=" + shipped.Number + "&lazy[]=" + packed.Number).AssertOK()
	list.AssertPropMissing("records.data.0.delivery")
	carrier.AssertSentCount(0)

	list.ReloadOnly("lazyStates").
		AssertProp("lazyStates."+shipped.Number+".delivery", "Out for delivery").
		AssertProp("lazyStates."+packed.Number+".delivery", nil)
	carrier.AssertSentCount(1)
}
