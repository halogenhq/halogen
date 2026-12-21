package admin

//#region users-and-access/tenant-pages/5
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StoreProfile is what the profile edits of the current store.
type StoreProfile struct {
	Name string `json:"name"`
}

// editStore lets the shop's admins edit the store of the request's URL.
func editStore() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// EditStoreProfilePage returns the current store's profile, at
// /shops/{store}/store.
func EditStoreProfilePage() *halogen.Page[StoreProfile, models.User] {
	return halogen.NewPage[StoreProfile]("Store profile", editStore).
		Slug("store").
		Form(func(p *StoreProfile) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		MountFunc(func(ctx context.Context, _ *models.User) (*StoreProfile, error) {
			store, err := models.CurrentStore(ctx)
			if err != nil {
				return nil, err
			}
			return &StoreProfile{Name: store.Name}, nil
		}).
		SubmitFunc(func(ctx context.Context, _ *models.User, profile StoreProfile) (*halogen.Notification, error) {
			store, err := models.CurrentStore(ctx)
			if err != nil {
				return nil, err
			}
			if err := model.Update(ctx, &store, db.Values{"name": profile.Name}); err != nil {
				return nil, err
			}
			return halogen.NewNotification("Saved.").Status(schema.StatusSuccess), nil
		})
}

//#endregion users-and-access/tenant-pages/5
