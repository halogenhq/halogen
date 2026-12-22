package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	readonly "shop/docs/tables/layout/readonly"
	"shop/policies"
	"shop/tests"
)

func TestTheStaffReadTheCatalogOnly(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(readonly.Products())
		options.Packages = []laravel.Package{panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	full := client.ActingAs(&admin).Get("/admin/products").AssertOK().AssertPropMissing("resource.table.readOnly")
	halogentest.ReadList(t, full).AssertBulkActionVisible("delete")
	read := client.ActingAs(&staff).Get("/admin/products").AssertOK().AssertProp("resource.table.readOnly", true)
	read.AssertProp("resource.table.recordActions", []any{}).AssertProp("resource.table.toolbarActions", []any{})
}
