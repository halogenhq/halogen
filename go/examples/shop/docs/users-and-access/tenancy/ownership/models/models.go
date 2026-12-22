// Package models holds the samples for docs/users/tenancy.md.
package models

import (
	"time"

	"go.laravel.com/model"

	shop "shop/models"
)

// Coupon is a discount code of one store.
type Coupon struct {
	model.Model

	ID         int64     `json:"id"`
	StoreID    int64     `json:"store_id"`
	Code       string    `json:"code"`
	PercentOff int       `json:"percent_off"`
	CreatedAt  time.Time `json:"created_at"`
	UpdatedAt  time.Time `json:"updated_at"`
}

// Redemption is a coupon that a customer used, which belongs to the coupon's
// store.
type Redemption struct {
	model.Model

	ID            int64     `json:"id"`
	CouponID      int64     `json:"coupon_id"`
	CustomerEmail string    `json:"customer_email"`
	CreatedAt     time.Time `json:"created_at"`
	UpdatedAt     time.Time `json:"updated_at"`
	Coupon        *Coupon   `json:"coupon,omitzero" model:"belongs_to"`
}

// Supplier delivers to the stores that it's linked to.
type Supplier struct {
	model.Model

	ID        int64        `json:"id"`
	Name      string       `json:"name"`
	Email     string       `json:"email"`
	CreatedAt time.Time    `json:"created_at"`
	UpdatedAt time.Time    `json:"updated_at"`
	Stores    []shop.Store `json:"stores,omitzero" model:"belongs_to_many"`
}

// User, Store and RoleAdmin are Shop's own, as a reader's models package
// holds them beside the coupons and the suppliers.
type (
	User  = shop.User
	Store = shop.Store
)

// RoleAdmin is an admin of the shop.
const RoleAdmin = shop.RoleAdmin
