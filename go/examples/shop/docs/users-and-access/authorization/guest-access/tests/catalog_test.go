// Package tests holds the tests for docs/users/authorization.md.
package tests

import (
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	shop "shop/admin"
	catalog "shop/docs/users-and-access/authorization/guest-access/admin"
	"shop/docs/users-and-access/tenancy/set-up/admin"
	"shop/tests"
)

//#region users-and-access/authorization/guest-access-3

// start returns Shop with a panel whose catalog guests read, beside the
// orders, which they don't.
func start(t *testing.T) *laraveltest.Client {
	return tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, o *laravel.Options) {
		o.Packages[len(o.Packages)-1] = shop.ForProducts(catalog.Panel()).
			DatabaseNotifications(shop.Notifications).
			Resources(shop.Orders(), shop.Customers(), shop.OrderItems(), shop.Products(), shop.Categories(), shop.Tags())
	}))
}

func TestGuestsReadTheCatalogAlone(t *testing.T) {
	guest := start(t).Client.NewBrowser().WithoutRedirects()
	guest.Get("/admin/catalog").AssertOK()
	guest.Get("/admin/orders").AssertRedirect("/admin/login")
}

//#endregion users-and-access/authorization/guest-access-3

func TestGuestsReadTheActiveProductsAlone(t *testing.T) {
	guest := start(t).Client.NewBrowser().WithoutRedirects()
	list := guest.Get("/admin/catalog").AssertOK().AssertProp("auth.user", nil).AssertProp("panel.loginUrl", "http://example.com/admin/login")
	if strings.Contains(list.Body, "Halo Smart Speaker") || !strings.Contains(list.Body, "Aria Wireless Headphones") {
		t.Errorf("the guest's catalog lists the archived speaker or misses the headphones")
	}
	guest.Get("/admin/catalog/aria-wireless-headphones").AssertOK()
	guest.Get("/admin/catalog/halo-smart-speaker").AssertNotFound()
	guest.Get("/admin/catalog/aria-wireless-headphones/edit").AssertRedirect("/admin/login")
	guest.Get("/admin").AssertRedirect("/admin/login")
}

func TestAPanelWithTenantsRefusesGuests(t *testing.T) {
	err := admin.Panel().GuestAccess().Check()
	if err == nil || !strings.Contains(err.Error(), "a guest belongs to no tenant") {
		t.Fatalf("the boot error is %v", err)
	}
	t.Log(err)
}
