package admin

//#region tables/reordering/4
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// The store's menu starts with one of the shelves at the catalog's top.
func topLevelFirst(_ context.Context, categories []*models.Category) error {
	if len(categories) > 0 && categories[0].ParentID != nil {
		return auth.Deny("The store's menu opens with a top-level category.")
	}

	return nil
}

func announceFirst(ctx context.Context, categories []*models.Category) error {
	if len(categories) == 0 {
		return nil
	}

	return halogen.NewNotification(categories[0].Name + " opens the store's menu").Send(ctx)
}

//#endregion tables/reordering/4
