package samples

import (
	"testing"

	laravel "go.laravel.com"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/react"

	"shop/admin"
	"shop/bootstrap"
	textcolumn "shop/docs/tables/text-column/admin"
	"shop/policies"
)

func TestTheOrderNumberCannotShowADate(t *testing.T) {
	options := bootstrap.Options()
	orders := admin.Orders().NavigationGroup("").Table(textcolumn.InvalidDate)
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(orders)
	options.Packages = []laravel.Package{react.New(), panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's orders resource: its table: the table's column 1: the number column, whose type is string, shows a date, which only a time.Time or a date.Date column holds"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}
