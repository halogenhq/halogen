package models

import (
	"time"

	"go.laravel.com/numeric"
)

// Category is a shelf of the catalog, under another one or at its top.
type Category struct {
	ID        int64     `json:"id"`
	ParentID  *int64    `json:"parent_id"`
	Name      string    `json:"name"`
	Slug      string    `json:"slug"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

// ProductStatus is whether a product is on sale.
type ProductStatus string

// The statuses of a product.
const (
	ProductStatusDraft    ProductStatus = "draft"
	ProductStatusActive   ProductStatus = "active"
	ProductStatusArchived ProductStatus = "archived"
)

// Product is an item of the catalog, on one of its shelves. Its URLs name it
// by its slug. A new product takes its stock, status and featured flag from
// the columns' defaults, none in stock and a draft that the home page
// doesn't feature, unless it sets them.
type Product struct {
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
}

// RouteKeyName names a product in its URLs by its slug.
func (Product) RouteKeyName() string {
	return "slug"
}
