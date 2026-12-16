// Package models holds the supplier of the Go edition's page "Relation
// managers" (docs/go/resources/relation-managers.md), beside Shop's models
// that its samples name.
package models

import (
	"time"

	"go.laravel.com/model"

	shop "shop/models"
)

// Product and User are Shop's.
type (
	Product = shop.Product
	User    = shop.User
)

//#region resources/relation-managers/4

// Supplier is a company that the shop buys products from, which the
// product_supplier join table links to them.
type Supplier struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Products []Product `json:"products,omitzero" model:"belongs_to_many"`
}

// Supply is the row of product_supplier that links a supplier to a product
// it delivers.
type Supply struct {
	// Preferred is whether the shop orders the product from this supplier
	// first.
	Preferred bool `json:"preferred"`
	// LeadTimeDays is how many days the supplier's deliveries take.
	LeadTimeDays *int32 `json:"lead_time_days"`
}

//#endregion resources/relation-managers/4
