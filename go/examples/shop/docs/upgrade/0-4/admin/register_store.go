package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"

	"shop/models"
	"shop/policies"
)

// NewStore is what a new store starts with.
type NewStore struct {
	Name string `json:"name"`
	Slug string `json:"slug"`
}

// RegisterStorePage returns the page that opens a store.
func RegisterStorePage() *halogen.Page[NewStore, models.User] {
	return halogen.NewPage[NewStore, models.User]("Open a store", policies.ViewPanel).
		Slug("new").
		Form(func(p *NewStore) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required(), form.NewTextInput(&p.Slug).Required())
		}).
		SubmitFunc(openStore)
}

//#region upgrade/0-4/tenant-registration

// openStore saves the store with its first member.
func openStore(ctx context.Context, user *models.User, data NewStore) (*halogen.Notification, error) {
	store := models.Store{Name: data.Name, Slug: data.Slug}
	if err := model.Create(ctx, &store); err != nil {
		return nil, err
	}

	return nil, model.Attach(ctx, &store, user)
}

//#endregion upgrade/0-4/tenant-registration
