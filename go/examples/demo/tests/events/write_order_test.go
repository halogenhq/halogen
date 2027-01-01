package events

import (
	"context"
	"slices"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The journal is a panel whose rooms note each step, so that a listener finds what the hook did.
func TestAnAfterHookRunsBeforeItsWritesEvent(t *testing.T) {
	var steps []string
	hook := func(step string) func(context.Context, *models.Venue) error {
		return func(context.Context, *models.Venue) error {
			steps = append(steps, step)
			return nil
		}
	}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = append(options.Listeners,
			laravel.ListenAtDispatch(func(context.Context, halogen.RecordCreated) error { return hook("created")(nil, nil) }),
			laravel.ListenAtDispatch(func(context.Context, halogen.RecordUpdated) error { return hook("updated")(nil, nil) }),
			laravel.ListenAtDispatch(func(context.Context, halogen.RecordDeleted) error { return hook("deleted")(nil, nil) }),
		)
		options.Packages = append(options.Packages, halogen.NewPanel("journal", policies.ViewPanel).
			Renderer(react.New()).
			Resources(panels.NewResource[models.Venue]().
				Slug("rooms").
				Policy(Policy[models.Venue]{
					ViewAny: policies.ViewAnyVenues,
					View:    policies.ViewVenue,
					Create:  policies.CreateVenue,
					Update:  policies.UpdateVenue,
					Delete:  policies.DeleteVenue,
				}).
				AfterCreate(hook("AfterCreate")).
				AfterSave(hook("AfterSave")).
				AfterDelete(hook("AfterDelete")).
				Form(func(v *models.Venue) *form.Form {
					return form.New(
						form.NewTextInput(&v.Name).Required(),
						form.NewTextInput(&v.Capacity).Required(),
						form.NewTextInput(&v.Address).Required(),
						form.NewTextInput(&v.City).Required(),
						form.NewTextInput(&v.CountryCode).Required(),
					)
				}).
				Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
				RecordActions(action.NewDeleteAction())))
	}))
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()

	admin.PostJSON("/journal/rooms", venue("Hue Hall", "Huế", nil)).AssertFound()
	room := "/journal/rooms/" + itoa(venueNamed(t, client, "Hue Hall").ID)
	admin.WithHeader("If-Match", "*").PatchJSON(room, venue("Hue Loft", "Huế", nil)).AssertFound()
	halogentest.CallAction(admin, room, "delete", nil).AssertFound()

	if want := []string{"AfterCreate", "created", "AfterSave", "updated", "AfterDelete", "deleted"}; !slices.Equal(steps, want) {
		t.Errorf("the writes ran %v, not %v", steps, want)
	}
}
