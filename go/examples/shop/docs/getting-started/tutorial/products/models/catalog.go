// Package models holds the catalog before the tutorial adds orders.
package models

//#region getting-started/tutorial/products-5
import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

// ProductStatus is whether a product is on sale.
type ProductStatus string

// The statuses of a product.
const (
	// ProductStatusDraft is a product still being written up, which the store doesn't show.
	ProductStatusDraft ProductStatus = "draft"
	// ProductStatusActive is a product on sale.
	ProductStatusActive ProductStatus = "active"
	// ProductStatusArchived is a retired product kept for order history.
	ProductStatusArchived ProductStatus = "archived"
)

// ProductStatuses are the statuses of a product, in the order the panel lists them.
var ProductStatuses = []ProductStatus{ProductStatusDraft, ProductStatusActive, ProductStatusArchived}

// Label returns the status as the panel shows it.
func (s ProductStatus) Label() string {
	switch s {
	case ProductStatusActive:
		return "Active"
	case ProductStatusArchived:
		return "Archived"
	default:
		return "Draft"
	}
}

// Color supplies the status colour for badges and buttons.
func (s ProductStatus) Color() schema.Color {
	switch s {
	case ProductStatusActive:
		return schema.ColorSuccess
	case ProductStatusArchived:
		return schema.ColorWarning
	default:
		return schema.ColorGray
	}
}

// Icon supplies the status icon.
func (s ProductStatus) Icon() schema.Icon {
	switch s {
	case ProductStatusActive:
		return schema.IconCircleCheck
	case ProductStatusArchived:
		return schema.IconArchive
	default:
		return schema.IconPencil
	}
}

// Product belongs to a category and uses its slug in URLs.
type Product struct {
	model.Model

	ID          int64           `json:"id"`
	CategoryID  int64           `json:"category_id"`
	Name        string          `json:"name"`
	Slug        string          `json:"slug"`
	SKU         string          `json:"sku" db:"sku"`
	Description *string         `json:"description"`
	Price       numeric.Decimal `json:"price"`
	Stock       int             `json:"stock" db:",default"`
	Status      ProductStatus   `json:"status" db:",default"`
	Featured    bool            `json:"featured" db:",default"`
	CreatedAt   time.Time       `json:"created_at"`
	UpdatedAt   time.Time       `json:"updated_at"`
	// Images are the paths of the product's photos on the public disk, the first the cover on the store's pages.
	Images   *db.JSON[[]string] `json:"images"`
	Category *Category          `json:"category,omitzero" model:"belongs_to"`
}

// RouteKeyName names a product in its URLs by its slug.
func (Product) RouteKeyName() string {
	return "slug"
}

//#endregion getting-started/tutorial/products-5

//#region getting-started/tutorial/products-6

// Category is a shelf of the catalog, under another one or at its top.
type Category struct {
	model.Model

	ID        int64     `json:"id"`
	ParentID  *int64    `json:"parent_id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Parent        *Category `json:"parent,omitzero" model:"belongs_to,foreign_key=parent_id"`
	Products      []Product `json:"products,omitzero" model:"has_many"`
	ProductsCount *int64    `json:"products_count,omitzero" model:"count"`
}

//#endregion getting-started/tutorial/products-6
