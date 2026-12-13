// Package http holds the store's menu of the Go edition's page "Let users reorder
// records" (docs/go/tables/reordering.md).
package http

//#region tables/reordering/5
import (
	"context"

	"go.laravel.com/model"

	"shop/models"
)

// Menu lists the categories as the team arranged them.
func Menu(ctx context.Context) ([]models.Category, error) {
	return model.Query[models.Category]().OrderBy("position").Get(ctx)
}

//#endregion tables/reordering/5
