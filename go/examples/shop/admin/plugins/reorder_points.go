package plugins

//#region extending/build-a-plugin/reorder-points
import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ReorderPoints keeps each product's own reorder point in the plugin's
// stock_alert_reorder_points table, so that the shop's products need no
// column for it.
type ReorderPoints struct{}

type reorderPoint struct {
	ProductID    int64 `db:"product_id"`
	ReorderBelow int   `db:"reorder_below"`
}

// Load returns the reorder point of each of products, nil for one without.
func (ReorderPoints) Load(ctx context.Context, products []*models.Product) ([]*int, error) {
	ids := make([]int64, len(products))
	for i, product := range products {
		ids[i] = product.ID
	}
	points, err := db.Table("stock_alert_reorder_points").WhereIn("product_id", ids).Get[reorderPoint](ctx)
	if err != nil {
		return nil, err
	}
	units := make(map[int64]int, len(points))
	for _, point := range points {
		units[point.ProductID] = point.ReorderBelow
	}
	loaded := make([]*int, len(products))
	for i, id := range ids {
		if below, ok := units[id]; ok {
			loaded[i] = &below
		}
	}

	return loaded, nil
}

// Save writes product's reorder point, and deletes it for nil.
func (ReorderPoints) Save(ctx context.Context, product *models.Product, value *int, _ *form.Save) (*form.Change, error) {
	points := db.Table("stock_alert_reorder_points").WhereEq("product_id", product.ID)
	held, err := points.Pluck[int](ctx, "reorder_below")
	if err != nil {
		return nil, err
	}
	var old *int
	if len(held) > 0 {
		old = &held[0]
	}
	if old == nil && value == nil || old != nil && value != nil && *old == *value {
		return nil, nil
	}
	if value == nil {
		_, err = points.Delete(ctx)
	} else {
		_, err = db.Table("stock_alert_reorder_points").Upsert(ctx,
			[]db.Values{{"product_id": product.ID, "reorder_below": *value}},
			[]string{"product_id"},
			[]string{"reorder_below"},
		)
	}
	if err != nil {
		return nil, err
	}

	return &form.Change{Old: old, New: value}, nil
}

//#endregion extending/build-a-plugin/reorder-points
