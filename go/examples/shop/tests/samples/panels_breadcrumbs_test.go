package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	shop "shop/admin"
	"shop/database/factories"
	breadcrumbs "shop/docs/panels/navigation/breadcrumbs/admin"
	"shop/tests"
)

func TestThePanelSendsNoBreadcrumbs(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.ForProducts(breadcrumbs.Panel()).Resources(shop.Products(), shop.Categories(), shop.Tags())
	}))
	admin := client.Create(factories.User)
	client.ActingAs(&admin).Get("/admin/products/create").AssertOK().AssertProp("panel.withoutBreadcrumbs", true)
}
