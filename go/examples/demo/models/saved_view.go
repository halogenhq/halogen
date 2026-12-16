package models

import (
	"time"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/schema"
)

// SavedView is a list's state that a user keeps under a name, which the
// list's Views menu applies.
type SavedView struct {
	model.Model

	ID        string                     `json:"id" db:",ulid"`
	UserID    int64                      `json:"user_id"`
	Panel     string                     `json:"panel"`
	Resource  string                     `json:"resource"`
	Name      string                     `json:"name"`
	State     db.JSON[schema.TableState] `json:"state"`
	Shared    bool                       `json:"shared"`
	IsDefault bool                       `json:"is_default"`
	CreatedAt time.Time                  `json:"created_at"`
	UpdatedAt time.Time                  `json:"updated_at"`
}
