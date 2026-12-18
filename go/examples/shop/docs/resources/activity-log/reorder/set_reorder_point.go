// Package admin holds the record action of the Go edition's page "Keep an
// activity log" (docs/go/resources/activity-log.md) that reports what it
// changed beyond the product's columns.
package admin

//#region resources/activity-log/reorder-point
import (
	"context"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// ReorderPoint is the units below which the Stock alerts plugin lists a
// product to reorder.
type ReorderPoint struct {
	ReorderBelow int `json:"reorder_below"`
}

// SetReorderPoint sets a product's reorder point from its row, in the Stock
// alerts plugin's table.
type SetReorderPoint struct{}

// Definition asks for the reorder point.
func (SetReorderPoint) Definition(d *action.Definition[models.Product, ReorderPoint]) *action.Definition[models.Product, ReorderPoint] {
	return d.Schema(func(in *ReorderPoint) []form.Component {
		return []form.Component{form.NewTextInput(&in.ReorderBelow).Integer().Required()}
	})
}

// Authorize lets the team members who change the catalog set it.
func (SetReorderPoint) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle writes the reorder point, and reports the one that it replaced.
func (SetReorderPoint) Handle(ctx context.Context, p *models.Product, _ *models.User, input ReorderPoint) (*action.Result, error) {
	held, err := db.Table("stock_alert_reorder_points").WhereEq("product_id", p.ID).Pluck[int](ctx, "reorder_below")
	if err != nil {
		return nil, err
	}
	var old *int
	if len(held) > 0 {
		old = &held[0]
	}
	_, err = db.Table("stock_alert_reorder_points").Upsert(ctx,
		[]db.Values{{"product_id": p.ID, "reorder_below": input.ReorderBelow}},
		[]string{"product_id"},
		[]string{"reorder_below"},
	)
	if err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("reorder_below", "Reorder point", old, input.ReorderBelow)); err != nil {
		return nil, err
	}

	return action.Success("Reorder point set."), nil
}

//#endregion resources/activity-log/reorder-point
