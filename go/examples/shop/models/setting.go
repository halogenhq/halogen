package models

import (
	"context"
	"database/sql"
	"errors"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"
)

// Setting is the store's settings: the one row that the panel's settings
// page edits.
type Setting struct {
	model.Model

	ID int64 `json:"id"`
	// StoreName is the name on the storefront and on the customers' emails.
	StoreName string `json:"store_name"`
	// SupportEmail is where customers write to, and the sender of the
	// store's emails.
	SupportEmail string `json:"support_email"`
	// FreeShippingThreshold is the order total from which shipping is free,
	// or nil when shipping is never free.
	FreeShippingThreshold *numeric.Decimal `json:"free_shipping_threshold"`
	// SupportHours is when the support team answers, as days and hours in
	// the order of the week, such as {"Monday to Friday", "9:00 to 18:00"}.
	SupportHours db.JSON[[][2]string] `json:"support_hours" db:",default"`
	CreatedAt    time.Time            `json:"created_at"`
	UpdatedAt    time.Time            `json:"updated_at"`
}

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
