// Package admin holds the definition samples for docs/actions/index.md.
package admin

import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	optimistic "shop/docs/actions/results/optimistic"
	"shop/models"
)

// ToggleFeatured puts a product on the home page, or takes it off.
type ToggleFeatured struct{ optimistic.ToggleFeatured }

//#region actions/index/per-record

// Definition says what the action does to each product.
func (ToggleFeatured) Definition(d *action.Definition[models.Product, struct{}]) *action.Definition[models.Product, struct{}] {
	return d.
		LabelFunc(func(_ context.Context, product *models.Product) string {
			if product.Featured {
				return "Unfeature"
			}
			return "Feature"
		}).
		IconFunc(func(product *models.Product) schema.Icon {
			if product.Featured {
				return schema.IconStarOff
			}
			return schema.IconStar
		}).
		ColorFunc(func(product *models.Product) schema.Color {
			if product.Featured {
				return schema.ColorGray
			}
			return schema.ColorWarning
		}).
		BadgeFunc(func(_ context.Context, product *models.Product) *schema.NavigationBadge {
			if product.Stock > 0 {
				return nil
			}
			return &schema.NavigationBadge{Label: "Sold out"}
		})
}

//#endregion actions/index/per-record
