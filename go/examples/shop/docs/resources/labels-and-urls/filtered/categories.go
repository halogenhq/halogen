// Package admin links each category to its products, for
// docs/resources/labels-and-urls.md.
package admin

//#region resources/labels-and-urls/filtered-list
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"

	"shop/models"
)

// CategoryTable lists the categories, whose number of products opens the
// products list with that category chosen.
func CategoryTable(products *halogen.Resource[models.Product, models.User]) func(c *models.Category) *table.Table {
	return func(c *models.Category) *table.Table {
		return table.New(
			table.NewTextColumn(&c.Name).Sortable().Searchable(),
			table.NewCountTextColumn(&c.Products).
				Label("Products").
				URLFunc(func(ctx context.Context, category *models.Category) (string, error) {
					return widgets.NewListURL(products).
						FilterNamed("category", strconv.FormatInt(category.ID, 10)).
						URL(ctx)
				}),
		)
	}
}

//#endregion resources/labels-and-urls/filtered-list
