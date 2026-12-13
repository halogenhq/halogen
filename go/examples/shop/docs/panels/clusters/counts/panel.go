// Package admin holds the panel whose cluster's item counts what runs low,
// of the Go edition's page "Group resources in a cluster"
// (docs/go/panels/clusters.md).
package admin

//#region panels/clusters/6
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/navigation"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// Panel counts the products with five units or fewer on the catalog's item.
func Panel() *halogen.Panel[models.User] {
	products := Products()

	return halogen.NewPanel("admin", policies.ViewPanel()).
		Renderer(react.New()).
		Resources(products).
		NavigationItems(navigation.NewClusterItem[models.User](CatalogCluster).
			BadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
				scoped, err := products.ScopedQuery(ctx)
				if err != nil {
					return nil, err
				}
				low, err := scoped.Where("stock", "<=", 5).Count(ctx)
				if err != nil || low == 0 {
					return nil, err
				}

				return &schema.NavigationBadge{
					Label:   strconv.Itoa(low),
					Color:   schema.ColorDanger,
					Tooltip: new("Products low on stock"),
				}, nil
			}))
}

//#endregion panels/clusters/6
