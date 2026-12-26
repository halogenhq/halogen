package samples

import (
	"strings"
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
	const want = "halogen: the admin panel's orders resource: its infolist: the number entry, whose type is string, shows a date, which only a time.Time or a date.Date column holds"
	if err == nil || !strings.HasSuffix(err.Error(), want) {
		t.Fatalf("expected %q, got %v", want, err)
	}
}
