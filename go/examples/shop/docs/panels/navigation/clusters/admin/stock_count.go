package admin

//#region panels/navigation/clusters-3
import (
	"context"

	"halogenhq.dev/halogen"

	"shop/models"
	"shop/policies"
)

// StockCount is the count that the team walks the shelves with.
type StockCount struct{}

func (StockCount) Component() string { return "StockCount" }

func (StockCount) Slug() string { return "stock-count" }

func (StockCount) Title(context.Context) string { return "Stock count" }

func (StockCount) Authorize(ctx context.Context, user *models.User) error {
	return policies.ViewAnyProducts()(ctx, user)
}

func (StockCount) Props(context.Context, *models.User, struct{}) (struct{}, error) {
	return struct{}{}, nil
}

// StockCountPage registers the count in the catalog.
func StockCountPage() *halogen.CustomPage[models.User] {
	return halogen.NewCustomPage(StockCount{}).Cluster(CatalogCluster)
}

//#endregion panels/navigation/clusters-3
