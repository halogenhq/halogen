package panel

import (
	"context"
	"net/url"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

func TestAccountsGuestPanelOnlyOpensTheListsAndRecordsThePolicyAllows(t *testing.T) {
	isPublic := true
	venues := halogen.For[models.User]().NewResource[models.Venue]().WithoutCreatePage().
		Policy(halogen.Policy[models.Venue, models.User]{
			GuestViewAny: func() auth.GuestAbility[models.User] {
				return func(_ context.Context, u *models.User) error { return auth.Allow(u == nil) }
			},
			GuestView: func(v *models.Venue) auth.GuestAbility[models.User] {
				return func(_ context.Context, u *models.User) error { return auth.Allow(u == nil && isPublic && v.ID == 1) }
			},
			Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
		}).Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
		Infolist(func(v *models.Venue) *entries.Infolist { return entries.New(entries.NewTextEntry(&v.Name)) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	renderer := halogentest.NewFixtureRenderer()
	details := halogen.NewPage[models.User]("Contact", policies.ViewPanel).
		Form(func(u *models.User) *form.Form { return form.New(form.NewTextInput(&u.Email).Disabled()) }).
		MountFunc(func(ctx context.Context, u *models.User) (*models.User, error) {
			if err := accounts.RequirePasswordConfirmation(ctx); err != nil {
				return nil, err
			}
			return u, nil
		})
	panel := halogen.NewPanel("public", policies.ViewPanel).Renderer(renderer).GuestAccess().Resources(venues).Pages(details)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		// Beside The Forge's panels, whose Redirects plugin installs the
		// table that the Forge's migrations constrain.
		options.Packages = append(options.Packages, renderer, panel)
	}))
	guest := client.Client.NewBrowser().WithoutRedirects()
	list := guest.Get("/public/venues").AssertOK().AssertProp("auth.user", nil).AssertProp("panel.loginUrl", "http://example.com/public/login").AssertProp("canCreate", false).AssertProp("resource.form.components", []any{}).AssertProp("recordActions", nil)
	list.ReloadOnly("records").AssertOK()
	venue := guest.Get("/public/venues/1").AssertOK().AssertProp("auth.user", nil)
	guest.Get("/public/venues/2").AssertRedirect("/public/login")
	guest.WithHeader("Accept", "application/json").Get("/public/venues/2").AssertForbidden()
	guest.Get("/public/venues/1/edit").AssertRedirect("/public/login")
	guest.PatchJSON("/public/venues/1", map[string]string{"name": "changed"}).AssertStatus(401)
	isPublic = false
	venue.ReloadOnly("record").AssertUnauthorized().AssertExactJSON(map[string]string{"message": "Unauthenticated."})
	guest.Get("/public").AssertRedirect("/public/login")
	guest.Get("/public/contact").AssertRedirect("/public/login")
	author := tests.As(t, client, models.RoleAuthor).WithoutRedirects()
	author.Get("/public/contact").AssertRedirect("/public/confirm-password")
	author.Post("/public/confirm-password", url.Values{"password": {"password"}}).AssertRedirect("/public/contact")
	author.Get("/public/contact").AssertOK().AssertProp("record.email", "author@example.com")
}
