// Package admin holds the empty list's action of the Go edition's page
// "Design the empty state" (docs/go/tables/empty-state.md).
package admin

//#region tables/empty-state/2
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products offers to pull the supplier's catalog into an empty list.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required())
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name)).
				EmptyStateAction[SyncSupplierCatalog]()
		}).
		IndexHeaderActions(
			action.NewResourceAction(SyncSupplierCatalog{}).Label("Sync supplier catalog").Icon(schema.IconRefreshCw),
		)
}

// SyncSupplierCatalog pulls the supplier's catalog into the shop's
// products, as drafts.
type SyncSupplierCatalog struct{}

func (SyncSupplierCatalog) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d
}

func (SyncSupplierCatalog) Authorize(ctx context.Context, user *models.User) error {
	return policies.CreateProduct()(ctx, user)
}

func (SyncSupplierCatalog) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	synced, err := syncCatalog(ctx)
	if err != nil {
		return nil, err
	}

	return action.Success(fmt.Sprintf("%d products synced as drafts.", synced)), nil
}

//#endregion tables/empty-state/2

// syncCatalog stands for the supplier's API, which Shop doesn't call.
func syncCatalog(context.Context) (int, error) {
	return 0, nil
}

var panels = halogen.For[models.User]()
