package events

import (
	"context"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"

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

// A fixture panel whose venues create and save their meetups through
// functions of their own, and delete them as the meetups' resource does
// unless rows, the actions of each meetup, says otherwise.
func replacing(rows ...action.Item) *halogen.Panel[models.User] {
	season := panels.NewRelationManager(func(v *models.Venue) *[]models.Meetup { return &v.Meetups }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewDateTimePicker(&m.StartsAt).Required())
		}).
		CreateRecordFunc(func(ctx context.Context, m *models.Meetup) (*models.Meetup, error) {
			m.Title += " (booked)"
			return m, model.Create(ctx, m)
		}).
		SaveRecordFunc(func(ctx context.Context, m *models.Meetup, values db.Values) error {
			values["title"] = values["title"].(string) + " (moved)"
			return model.Update(ctx, m, values)
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	if len(rows) > 0 {
		season.RecordActions(rows...)
	}
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.Venues.ViewAny, Create: policies.Venues.Create, Update: policies.Venues.Update, Delete: policies.Venues.Delete,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		RelationManagers(season)
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.Meetups.ViewAny, Create: policies.Meetups.Create, Update: policies.Meetups.Update, Delete: policies.Meetups.Delete,
		}).
		DeleteRecordFunc(func(ctx context.Context, m *models.Meetup) error {
			return model.Update(ctx, m, db.Values{"title": "Cancelled"})
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })

	return halogen.NewPanel("seasons", policies.Admin.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		Resources(venues, meetups)
}

func TestAManagerReplacesItsCreateAndSaveAndDeletesAsTheRelatedResourceDoes(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, replacing())
	}))
	ctx := client.Context()
	loft := room(t, client, "The loft", 40)
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	meetups := halogentest.NewRelationManager("/seasons/forge/venues/"+strconv.FormatInt(loft.ID, 10), "meetups")
	starts := time.Now().Add(7 * 24 * time.Hour).UTC().Format(time.RFC3339)
	only := func() models.Meetup {
		t.Helper()
		found, err := model.Query[models.Meetup]().WhereEq("venue_id", loft.ID).Get(ctx)
		if err != nil || len(found) != 1 {
			t.Fatalf("the loft has %d meetups: %v", len(found), err)
		}
		return found[0]
	}

	meetups.Store(admin, map[string]any{"title": "Rust night", "starts_at": starts}).AssertFound()
	booked := only()
	if booked.Title != "Rust night (booked)" {
		t.Errorf("the replaced create stored %q", booked.Title)
	}

	meetups.Update(admin, booked.ID, map[string]any{"title": "Go night", "starts_at": starts}).AssertFound()
	if got := only().Title; got != "Go night (moved)" {
		t.Errorf("the replaced save stored %q", got)
	}

	// A check that the write would pass runs none of the functions.
	checks := admin.WithPrecognition()
	meetups.Store(checks, map[string]any{"title": "Zig night", "starts_at": starts}).AssertSuccessfulPrecognition()
	meetups.Update(checks, booked.ID, map[string]any{"title": "Zig night", "starts_at": starts}).AssertSuccessfulPrecognition()
	meetups.CallAction(checks, booked.ID, "delete", nil).AssertSuccessfulPrecognition()
	if got := only().Title; got != "Go night (moved)" {
		t.Errorf("a Precognition request left the meetup titled %q", got)
	}

	meetups.CallAction(admin, booked.ID, "delete", nil).AssertFound()
	if got := only().Title; got != "Cancelled" {
		t.Errorf("the related resource's delete left the meetup titled %q", got)
	}
}

func TestAManagersEditAndDeleteWriteThroughTheirOwnFunctions(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, replacing(
			action.NewEditAction().SaveFunc(func(ctx context.Context, m *models.Meetup, values db.Values) error {
				values["title"] = values["title"].(string) + " (edited)"
				return model.Update(ctx, m, values)
			}),
			action.NewDeleteAction().DeleteFunc(func(ctx context.Context, m *models.Meetup) error {
				return model.Update(ctx, m, db.Values{"title": "Withdrawn"})
			}),
		))
	}))
	ctx := client.Context()
	loft := room(t, client, "The loft", 40)
	admin := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	meetups := halogentest.NewRelationManager("/seasons/forge/venues/"+strconv.FormatInt(loft.ID, 10), "meetups")
	starts := time.Now().Add(7 * 24 * time.Hour).UTC().Format(time.RFC3339)
	titled := func(want string) models.Meetup {
		t.Helper()
		meetup, err := model.Query[models.Meetup]().WhereEq("venue_id", loft.ID).First(ctx)
		if err != nil || meetup.Title != want {
			t.Fatalf("the loft's meetup is %q, not %q: %v", meetup.Title, want, err)
		}
		return meetup
	}

	meetups.Store(admin, map[string]any{"title": "Rust night", "starts_at": starts}).AssertFound()
	booked := titled("Rust night (booked)")
	meetups.Update(admin, booked.ID, map[string]any{"title": "Go night", "starts_at": starts}).AssertFound()
	titled("Go night (edited)")
	meetups.CallAction(admin, booked.ID, "delete", nil).AssertFound()
	titled("Withdrawn")
}
