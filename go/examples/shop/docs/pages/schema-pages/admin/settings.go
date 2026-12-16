package admin

//#region pages/schema-pages/6
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/cache"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// StoreSettings is what the Settings page shows of the store's settings.
type StoreSettings struct {
	StoreName string `json:"store_name"`
}

// SettingsPage is the store's settings, whose header clears the cache.
func SettingsPage() *halogen.Page[StoreSettings, models.User] {
	return halogen.NewPage[StoreSettings]("Settings", policies.ViewPanel).
		NavigationIcon(schema.IconSettings).
		Form(func(s *StoreSettings) *form.Form {
			return form.New(
				form.NewSection("Store").Schema(form.NewTextInput(&s.StoreName).Required()),
			)
		}).
		HeaderActions(action.NewPageAction(ClearCache{}))
}

// ClearCache clears every value in the store's cache, so that the next
// requests read afresh.
type ClearCache struct{}

// Definition asks the admin to confirm before the cache is cleared.
func (ClearCache) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Clear the cache").
		Icon(schema.IconRefreshCw).
		RequiresConfirmation()
}

// Authorize keeps the cache to admins.
func (ClearCache) Authorize(_ context.Context, user *models.User) error {
	if user.Role != models.RoleAdmin {
		return auth.Deny("Only an admin clears the cache.")
	}

	return nil
}

// Handle clears the cache.
func (ClearCache) Handle(ctx context.Context, _ *models.User, _ struct{}) (*action.Result, error) {
	if err := cache.Flush(ctx); err != nil {
		return nil, err
	}

	return action.Success("The cache was cleared."), nil
}

//#endregion pages/schema-pages/6
