package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	"shop/database/factories"
	cards "shop/docs/tables/layout/cards"
	readonly "shop/docs/tables/layout/readonly"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheStaffReadTheCatalogOnly(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel).Renderer(react.New()).Resources(readonly.Products())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	admin := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	full := client.ActingAs(&admin).Get("/admin/products").AssertOK().AssertPropMissing("resource.table.readOnly")
	halogentest.ReadList(t, full).AssertBulkActionVisible("delete")
	read := client.ActingAs(&staff).Get("/admin/products").AssertOK().AssertProp("resource.table.readOnly", true)
	read.AssertProp("resource.table.recordActions", []any{}).AssertProp("resource.table.toolbarActions", []any{})
}

func TestTheLayoutsBoot(t *testing.T) {
	for name, resource := range map[string]halogen.PanelResource[models.User]{
		"cards": cards.Products(),
		"stock": cards.Products().Table(cards.StockTable),
	} {
		t.Run(name, func(t *testing.T) {
			halogentest.AssertResourceBoots(t, resource)
		})
	}
}
