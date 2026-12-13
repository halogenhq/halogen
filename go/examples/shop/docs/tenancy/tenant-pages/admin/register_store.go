// Package admin holds the pages that register and edit a store, of the Go
// edition's page "Switch, register and manage tenants"
// (docs/go/tenancy/tenant-pages.md).
package admin

//#region tenancy/tenant-pages/3
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/tenancy"

	"shop/models"
)

// NewStore is what a new store starts with.
type NewStore struct {
	Name string `json:"name"`
	// Slug is the store's address in the panel, as /shops/{slug}.
	Slug string `json:"slug"`
}

// createStore lets the shop's admins open a store.
func createStore() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// RegisterStorePage returns the page that opens a store, at /shops/new.
func RegisterStorePage() *halogen.Page[NewStore, models.User] {
	return halogen.NewPage[NewStore, models.User]("Open a store", createStore).
		Slug("new").
		Form(func(p *NewStore) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewTextInput(&p.Slug).Required().Rules(rule.AlphaDash).MaxLength(255).
					UniqueIn(func(s *models.Store) *string { return &s.Slug }),
			)
		}).
		SubmitFunc(func(ctx context.Context, user *models.User, data NewStore) (*halogen.Notification, error) {
			if tenancy.IsReservedSlug(data.Slug) {
				var invalid validation.Errors
				invalid.Add("slug", "The panel uses this address for a page of its own.")
				return nil, &web.InputError{Fields: invalid}
			}
			store := models.Store{Name: data.Name, Slug: data.Slug}
			if err := model.Create(ctx, &store); err != nil {
				return nil, err
			}

			return nil, model.Attach(ctx, &store, "users", user.ID)
		}).
		RedirectFunc(func(ctx context.Context, _ *models.User, data NewStore) (string, error) {
			return tenancy.URL(ctx, &models.Store{Slug: data.Slug})
		})
}

//#endregion tenancy/tenant-pages/3
