// Package models holds the store's settings with the payment gateway's key,
// of the Go edition's page "Build a page from fields, tables and widgets"
// (docs/go/pages/schema-pages.md), beside Shop's models that its samples
// name.
package models

import (
	"context"
	"database/sql"
	"errors"
	"time"

	"go.laravel.com/crypt"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	shop "shop/models"
)

// User is Shop's.
type User = shop.User

//#region pages/schema-pages/gateway-key-column

// Setting is the store's settings: the one row that the Settings page edits.
type Setting struct {
	model.Model

	ID                    int64            `json:"id"`
	StoreName             string           `json:"store_name"`
	SupportEmail          string           `json:"support_email"`
	FreeShippingThreshold *numeric.Decimal `json:"free_shipping_threshold"`
	// PaymentGatewayKey is the key that the store takes payments with, which
	// the database stores encrypted.
	PaymentGatewayKey *crypt.Encrypted[string] `json:"-"`
	CreatedAt         time.Time                `json:"created_at"`
	UpdatedAt         time.Time                `json:"updated_at"`
}

//#endregion pages/schema-pages/gateway-key-column

// CurrentSetting returns the store's settings, made with their defaults the
// first time they're read.
func CurrentSetting(ctx context.Context) (*Setting, error) {
	setting, err := model.Query[Setting]().OrderBy("id").First(ctx)
	if errors.Is(err, sql.ErrNoRows) {
		setting = Setting{StoreName: "Shop", SupportEmail: "support@example.com"}
		err = model.Create(ctx, &setting)
	}
	if err != nil {
		return nil, err
	}

	return &setting, nil
}
