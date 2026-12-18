package admin

//#region pages/schema-pages/4
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// LowStock is the products with fewer than ten units left, the lowest
// first.
type LowStock struct{}

// Heading returns the table's heading.
func (LowStock) Heading(context.Context, *widgets.Context[models.User, struct{}]) string {
	return "Products to reorder"
}

// Content returns the products' table.
func (LowStock) Content(context.Context, *widgets.Context[models.User, struct{}]) (*widgets.TableWidget[models.Product], error) {
	return widgets.NewTableWidget[models.Product]().
		Columns(func(p *models.Product) []any { return []any{&p.Name, &p.Stock} }).
		QueryFunc(func(products *model.Builder[models.Product]) *model.Builder[models.Product] {
			return products.WhereLt("stock", 10)
		}).
		DefaultSort(func(p *models.Product) *int { return &p.Stock }, table.SortDirectionAsc), nil
}

// LowStockPage is the report of what to reorder.
func LowStockPage() *halogen.Page[struct{}, models.User] {
	return halogen.NewPage[struct{}]("Low stock", policies.ViewAnyProducts).
		NavigationIcon(schema.IconPackageMinus).
		NavigationGroup("Catalog").
		FooterWidgets(widgets.New(LowStock{}))
}

//#endregion pages/schema-pages/4
