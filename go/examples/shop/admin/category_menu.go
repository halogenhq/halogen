package admin

//#region tables/reordering/4
import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"

	"shop/models"
)

// topLevelFirst keeps a subcategory from opening the store's menu, which
// starts with one of the shelves at the catalog's top.
func topLevelFirst(_ context.Context, categories []*models.Category) error {
	if len(categories) > 0 && categories[0].ParentID != nil {
		return auth.Deny("The store's menu opens with a top-level category.")
	}

	return nil
}

// announceFirst tells the admin which category the store's menu opens with.
func announceFirst(ctx context.Context, categories []*models.Category) error {
	if len(categories) == 0 {
		return nil
	}

	return halogen.NewNotification(categories[0].Name + " opens the store's menu").Send(ctx)
}

//#endregion tables/reordering/4
