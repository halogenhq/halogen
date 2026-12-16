// Package models holds the product of the Go edition's page "Build your
// first resource" (docs/go/getting-started/quickstart.md), beside Shop's
// user.
package models

//#region getting-started/quickstart/4
import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"
)

// Product is something the shop sells.
type Product struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`
	// SKU is the stock-keeping unit that the warehouse labels the product
	// with.
	SKU   string          `json:"sku"`
	Price numeric.Decimal `json:"price"`
	// Stock is the units on the shelf, none unless a write sets it.
	Stock     int       `json:"stock" db:",default"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

//#endregion getting-started/quickstart/4
