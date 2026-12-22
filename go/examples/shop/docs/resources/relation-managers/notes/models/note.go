// Package models holds the notes of the page "Managing Relationships"
// (docs/resources/managing-relationships.md), which the team keeps on its
// suppliers.
package models

import (
	"time"

	"go.laravel.com/model"

	shop "shop/models"
)

// User is Shop's.
type User = shop.User

//#region resources/relation-managers/supplier-notes-models

// Notable is what the team keeps notes on.
type Notable interface{ notable() }

// Note is a note of the team's, on a supplier, or on nothing until someone
// files it.
type Note struct {
	model.Model

	ID          int64     `json:"id"`
	Body        string    `json:"body"`
	NotableType *string   `json:"notable_type"`
	NotableID   *int64    `json:"notable_id"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`

	Notable Notable `json:"notable,omitzero" model:"morph_to"`
}

// Supplier is a company that the shop buys products from.
type Supplier struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`

	Notes []Note `json:"notes,omitzero" model:"morph_many,name=notable"`
}

func (*Supplier) notable() {}

//#endregion resources/relation-managers/supplier-notes-models
