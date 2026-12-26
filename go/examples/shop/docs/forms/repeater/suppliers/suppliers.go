// Package suppliers holds the suppliers whose products the page "Repeater"
// (docs/forms/repeater.md) repeats with their join rows.
package suppliers

import (
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"

	"shop/models"
)

// Supplier is a company that the shop buys products from, which the
// product_supplier join table links to them.
type Supplier struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Products []models.Product `json:"products,omitzero" model:"belongs_to_many"`
}

// Supply is the row of product_supplier that links a supplier to a product
// it delivers.
type Supply struct {
	Preferred    bool   `json:"preferred"`
	LeadTimeDays *int32 `json:"lead_time_days"`
}

// ProductsForm writes the products that the supplier delivers, each with its
// supply terms.
func ProductsForm(s *Supplier) *form.Form {
	return form.New(
		//#region forms/repeater/join-rows
		form.NewBelongsToManyRepeater(&s.Products, func(p *models.Product) *string { return &p.Name }).
			RelatedLabel("Product").
			Schema(func(supply *Supply) []form.Component {
				return []form.Component{
					form.NewToggle(&supply.Preferred),
					form.NewTextInput(&supply.LeadTimeDays).Suffix("days").MinValue(1),
				}
			}).
			Columns(2),
		//#endregion forms/repeater/join-rows
	)
}
