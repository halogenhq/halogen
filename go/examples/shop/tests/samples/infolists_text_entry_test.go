package samples

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
	textentry "shop/docs/infolists/text-entry/admin"
	"shop/policies"
)

func TestTheOrderNumberEntryCannotShowADate(t *testing.T) {
	options := bootstrap.Options()
	orders := admin.Orders().NavigationGroup("").Infolist(textentry.InvalidDate)
	panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(orders)
	options.Packages = []laravel.Package{panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its infolist: the infolist's component 1: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}
