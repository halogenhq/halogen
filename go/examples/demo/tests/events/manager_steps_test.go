package events

import (
	"context"
	"net/url"
	"testing"
	"time"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A venue's meetups are booked in steps, on a panel of the test's own: The Forge books its nights from the meetups' list.
func TestAStepOfAManagersFormRunsItsAfterValidation(t *testing.T) {
	nights := panels.NewRelationManager(func(v *models.Venue) *[]models.Meetup { return &v.Meetups }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewWizard().
				Step(form.NewStep("Evening").
					Schema(form.NewTextInput(&m.Title).Required(), form.NewDateTimePicker(&m.StartsAt).Required()).
					AfterValidation(func(_ context.Context, state *form.State) error {
						state.Set(&m.Capacity, new(int32(40)))
						return nil
					})).
				Step(form.NewStep("Room").Schema(form.NewTextInput(&m.Capacity))))
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.Venues.ViewAny, Create: policies.Venues.Create, Update: policies.Venues.Update, Delete: policies.Venues.Delete,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name)) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		RelationManagers(nights)
	client := feed(t, venues, hiding("meetups"))
	loft := room(t, client, "The loft", 40)
	step := tests.As(t, client, models.RoleAdmin).WithPrecognition().WithHeader("Precognition-Validate-Only", "title,starts_at")
	booked := halogentest.NewRelationManager("/feed/venues/"+itoa(loft.ID), "meetups")

	booked.Store(step, map[string]any{"title": "Rust night", "starts_at": ""}).
		AssertUnprocessable().
		AssertHeaderMissing("Halogen-Form-State")
	passed := booked.Store(step, map[string]any{"title": "Rust night", "starts_at": time.Now().Add(7 * 24 * time.Hour)}).AssertSuccessfulPrecognition()
	if state, err := url.PathUnescape(passed.Header.Get("Halogen-Form-State")); err != nil || state != `{"state":{"capacity":40}}` {
		t.Errorf("the step sends %s: %v", state, err)
	}
}
