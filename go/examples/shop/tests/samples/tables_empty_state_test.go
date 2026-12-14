package samples

import (
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/bootstrap"
	"shop/database/factories"
	emptystate "shop/docs/tables/empty-state/action"
	"shop/models"
	"shop/policies"
	"shop/tests"
)

func TestTheEmptyListOffersTheSync(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(emptystate.Products())
		options.Packages = []laravel.Package{react.New(), panel}
	}))
	admin := client.Create(factories.User)
	list := client.ActingAs(&admin).Get("/admin/products").AssertOK()
	list.AssertProp("resource.table.emptyStateActions", []any{"sync-supplier-catalog"})
	halogentest.AssertHeaderActionVisible(t, list, "sync-supplier-catalog")
	ran := halogentest.CallResourceAction(client.ActingAs(&admin).Client.From("/admin/products"), "/admin/products", "sync-supplier-catalog", nil)
	halogentest.AssertNotified(t, ran, schema.StatusSuccess, "0 products synced as drafts.")
	staff := client.Create(factories.User.State(factories.Staff))
	halogentest.AssertHeaderActionHidden(t, client.ActingAs(&staff).Get("/admin/products").AssertOK(), "sync-supplier-catalog")
}

func TestTheEmptyStatesActionIsOneOfTheHeaders(t *testing.T) {
	options := bootstrap.Options()
	panel := halogen.NewPanel("admin", policies.ViewPanel()).Renderer(react.New()).Resources(
		emptystate.Products().IndexHeaderActions().Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).EmptyStateAction[emptystate.SyncSupplierCatalog]()
		}),
	)
	options.Packages = []laravel.Package{react.New(), panel}
	_, err := laravel.New(options)
	const want = "laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its table's empty state offers the admin.SyncSupplierCatalog action, which isn't one of its IndexHeaderActions: add it there"
	if err == nil || err.Error() != want {
		t.Fatalf("expected %q, got %v", want, err)
	}
}
