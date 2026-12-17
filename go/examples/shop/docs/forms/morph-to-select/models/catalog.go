// Package models holds the banner of the Go edition's page "MorphToSelect"
// (docs/go/forms/morph-to-select.md), beside the products and the categories
// that it opens, which a reader's models package already has.
package models

import (
	"go.laravel.com/model"

	shop "shop/models"
)

// User is Shop's own.
type User = shop.User

// ProductStatusActive is the status of a product that the store sells.
const ProductStatusActive = shop.ProductStatusActive

// Product is an item of the catalog.
type Product struct {
	model.Model

	ID     int64              `json:"id"`
	Name   string             `json:"name"`
	SKU    string             `json:"sku"`
	Status shop.ProductStatus `json:"status"`
}

// Category is a shelf of the catalog.
type Category struct {
	model.Model

	ID   int64  `json:"id"`
	Name string `json:"name"`
}
