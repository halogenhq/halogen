// Package admin holds the samples of the Go edition's page "Add widgets to
// resource pages" (docs/go/resources/widgets.md) that a panel's package
// holds.
package admin

//#region resources/widgets/1
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
	"shop/policies"
)

// StockLevels is the active products, and how many of them are low on
// stock or sold out.
type StockLevels struct{}

func (StockLevels) Content(ctx context.Context, c *widgets.Context[models.User, struct{}]) (*widgets.StatsOverview, error) {
	active := c.Scope(model.Query[models.Product]()).WhereEq("status", models.ProductStatusActive)
	all, err := widgets.NewStatAggregate(active).Label("Active products").Count(ctx)
	if err != nil {
		return nil, err
	}
	low, err := widgets.NewStatAggregate(active.WhereBetween("stock", 1, 9)).Label("Low on stock").Count(ctx)
	if err != nil {
		return nil, err
	}
	soldOut, err := widgets.NewStatAggregate(active.WhereLe("stock", 0)).Label("Sold out").Count(ctx)
	if err != nil {
		return nil, err
	}

	return widgets.NewStatsOverview(
		all,
		low.Description("Below 10 units").Icon(schema.IconTriangleExclamationPoint).Color(schema.ColorWarning),
		soldOut.Color(schema.ColorDanger),
	), nil
}

// Products is the catalog, with its stock levels above the list.
func Products() *halogen.Resource[models.Product, models.User] {
	return halogen.NewResource[models.Product, models.User]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		HeaderWidgets(widgets.New(StockLevels{}).On(widgets.PageIndex)).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Sortable().Searchable())
		})
}

//#endregion resources/widgets/1
