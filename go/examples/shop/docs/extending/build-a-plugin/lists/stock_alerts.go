// Package plugins contains the examples for docs/plugins/build-a-plugin.md.
package plugins

//#region extending/build-a-plugin/resources-with
import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"

	"shop/models"
)

// StockAlerts marks the products that sold out in their list.
type StockAlerts struct{}

func (StockAlerts) ID() string { return "stock-alerts" }

func (StockAlerts) Schema() int { return 1 }

func (StockAlerts) Register(panel *halogen.Panel[models.User]) {
	panel.ResourcesFunc(func(resource halogen.PanelResource[models.User], additions *halogen.ResourceAdditions[models.User]) *halogen.ResourceAdditions[models.User] {
		if resource.Labels().Slug != "products" {
			return additions
		}

		return additions.AddColumn(halogen.NewPanelColumn("sold_out", soldOut).Label("Sold out"))
	})
}

// soldOut returns a mark for each listed product without a unit in stock,
// by the slug of its URL.
func soldOut(ctx context.Context, _ string, slugs []string, _ *models.User) (map[string]any, error) {
	products, err := db.Table("products").WhereIn("slug", slugs).WhereEq("stock", 0).Pluck[string](ctx, "slug")
	if err != nil {
		return nil, err
	}
	marks := map[string]any{}
	for _, product := range products {
		marks[product] = "Sold out"
	}

	return marks, nil
}

//#endregion extending/build-a-plugin/resources-with
