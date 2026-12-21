// Package models holds the contact in Manage customers.
package models

//#region getting-started/tutorial-orders/customers-2
import (
	"time"

	"go.laravel.com/model"
)

// Customer is a contact in the store.
type Customer struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	Phone     *string   `json:"phone"`
	Country   string    `json:"country"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

//#endregion getting-started/tutorial-orders/customers-2
