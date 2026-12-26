package panel

import (
	"context"
	"net/url"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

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

func TestAGuestReachesNoRecordThroughAQueryFunc(t *testing.T) {
	anyone := func() auth.GuestAbility[models.User] {
		return func(context.Context, *models.User) error { return nil }
	}
	panels := halogen.For[models.User]()
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().
		Policy(halogen.Policy[models.Venue, models.User]{
			GuestViewAny: anyone, GuestView: func(*models.Venue) auth.GuestAbility[models.User] { return anyone() },
			Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	hosted := func(_ context.Context, query *model.Builder[models.Venue], user *models.User) (*model.Builder[models.Venue], error) {
		return query.WhereGe("id", min(user.ID, 0)), nil
	}
	mine := func(_ context.Context, query *model.Builder[models.Meetup], user *models.User) (*model.Builder[models.Meetup], error) {
		return query.WhereGe("id", min(user.ID, 0)), nil
	}
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().
		Policy(halogen.Policy[models.Meetup, models.User]{
			GuestViewAny: anyone, GuestView: func(*models.Meetup) auth.GuestAbility[models.User] { return anyone() },
			Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewSelect(&m.VenueID).Relationship(&m.Venue, &m.Venue.Name).QueryFunc(hosted))
		}).
		Table(func(m *models.Meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.ID).Sortable(), table.NewTextColumn(&m.Title)).
				Tabs(table.NewTab("all"), table.NewTab("mine").QueryFunc(mine)).
				Filters(table.NewQueryFilter("hosted").QueryFunc(mine)).
				SearchFunc(func(ctx context.Context, query *model.Builder[models.Meetup], user *models.User, _ string) (*model.Builder[models.Meetup], error) {
					return mine(ctx, query, user)
				})
		})
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("public", policies.ViewPanel).Renderer(renderer).GuestAccess().Resources(venues, meetups)
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, renderer, panel)
	}))
	venue := models.Venue{Name: "The Forge Loft", City: "Hanoi", CountryCode: "VN"}
	meetup := models.Meetup{Title: "Go Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(client.Context(), &venue); err != nil {
		t.Fatal(err)
	}
	meetup.VenueID = &venue.ID
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}
	guest := client.Client.NewBrowser().WithoutRedirects()
	member := tests.As(t, client, models.RoleAuthor)

	view := "/public/meetups/" + strconv.FormatInt(meetup.ID, 10)
	guest.Get(view).AssertOK().AssertProp("record.title", "Go Hanoi").AssertProp("optionLabels", map[string]any{})
	member.Get(view).AssertOK().AssertProp("optionLabels.venue_id", "The Forge Loft")
	const newest = "/public/meetups?sort=-id&"
	guest.Get(newest).AssertOK().AssertProp("records.data.0.title", "Go Hanoi")
	for _, query := range []string{"tab=mine", "filter[hosted]=1", "search=Hanoi"} {
		guest.Get(newest+query).AssertOK().AssertProp("records.data", []any{})
		member.Get(newest+query).AssertOK().AssertProp("records.data.0.title", "Go Hanoi")
	}
}
