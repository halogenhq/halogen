package events

import (
	"context"
	"io"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queuetest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type floorPlan struct{}

func (floorPlan) Definition(d *action.Definition[models.Venue, struct{}]) *action.Definition[models.Venue, struct{}] {
	return d.Openable()
}

func (floorPlan) Authorize(_ context.Context, user *models.User, _ *models.Venue) error {
	return auth.Allow(user.Role == models.RoleAdmin)
}

func (floorPlan) Handle(_ context.Context, venue *models.Venue, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Download(venue.Name+".pdf", func(w io.Writer) error {
		_, err := io.WriteString(w, pdf)
		return err
	}), nil
}

type doorList struct{}

func (doorList) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Downloads()
}

func (doorList) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (doorList) Handle(_ context.Context, meetup *models.Meetup, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Download(meetup.Title+".pdf", func(w io.Writer) error {
		_, err := io.WriteString(w, pdf)
		return err
	}), nil
}

// The Forge makes no file to read in the browser, and its managers offer none.
func TestAnActionsFileIsKeptToOpenOverThePageAndInAManager(t *testing.T) {
	nights := panels.NewRelationManager(func(v *models.Venue) *[]models.Meetup { return &v.Meetups }).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		RecordActions(action.NewRecordAction(doorList{}))
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.ViewAnyVenues, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name)) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		RecordActions(action.NewRecordAction(floorPlan{})).
		RelationManagers(nights)
	client := feed(t, venues, hiding("meetups"))
	loft := room(t, client, "The loft", 40)
	meetup := night(t, client, "Rust night", nil)
	meetup.VenueID = &loft.ID
	if err := model.Save(client.Context(), meetup); err != nil {
		t.Fatal(err)
	}
	admin := tests.As(t, client, models.RoleAdmin)

	plan := halogentest.CallAction(admin.From("/feed/venues"), "/feed/venues/"+itoa(loft.ID), "floor-plan", nil).
		AssertRedirect("/feed/venues").
		AssertFlashMissing("toasts").
		Flash[schema.FileDetails]("file")
	if plan.Name != "The loft.pdf" || plan.Viewer != schema.FileViewerPDF {
		t.Fatalf("the plan shows as %+v", plan)
	}
	admin.Get(*plan.URL).AssertOK().AssertHeader("Content-Type", "application/pdf")
	admin.Get(*plan.DownloadURL).AssertOK().AssertDownload("The loft.pdf")

	booked := halogentest.NewRelationManager("/feed/venues/"+itoa(loft.ID), "meetups")
	list := booked.CallAction(admin, meetup.ID, "door-list", nil).AssertRedirect(booked.PageURL()).Flash[schema.FileDetails]("file")
	if list.Viewer != "" || list.URL != nil {
		t.Errorf("the list opens as %+v", list)
	}
	admin.Get(*list.DownloadURL).AssertOK().AssertDownload("Rust night.pdf")
}

type draftPlan struct{ floorPlan }

func (draftPlan) Definition(d *action.Definition[models.Venue, struct{}]) *action.Definition[models.Venue, struct{}] {
	return d.Openable().Queued()
}

func TestTheFileOfAQueuedRunOpensWhileItsUserMayViewTheRecord(t *testing.T) {
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.ViewAnyVenues, Create: policies.CreateVenue, Delete: policies.DeleteVenue,
			View: func(v *models.Venue) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(v.Capacity > 0) }
			},
			Update: func(v *models.Venue) auth.Ability[models.User] {
				return func(context.Context, *models.User) error { return auth.Allow(v.Name != "The loft (closed)") }
			},
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name)) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		RecordActions(action.NewRecordAction(draftPlan{}))
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, halogen.NewPanel("plans", policies.ViewPanel).
			Renderer(react.New()).
			DatabaseNotifications(databasenotifications.New("notifications")).
			Resources(venues))
	}))
	ctx := client.Context()
	loft := room(t, client, "The loft", 40)
	queue, notifications := queuetest.New(client), notificationtest.New(client)
	admin := tests.As(t, client, models.RoleAdmin).From("/plans/venues")
	halogentest.CallAction(admin, "/plans/venues/"+itoa(loft.ID), "draft-plan", nil).AssertRedirect("/plans/venues").AssertFlashMissing("file")
	batch := halogentest.AssertActionQueued(t, queue, "venues", "draft-plan")
	client.Attempt(batch.Jobs[0]).AssertSucceeded()
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, queue, "venues")).AssertSucceeded()
	var open string
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		if len(n.Actions) != 1 || n.Actions[0].Label != "Open" || n.Actions[0].RunURL == nil {
			return false
		}
		open = *n.Actions[0].RunURL

		return true
	})

	// The run often leaves its record in a state that the policy's update refuses.
	if err := model.Update(ctx, &loft, db.Values{"name": "The loft (closed)"}); err != nil {
		t.Fatal(err)
	}
	plan := admin.PostJSON(open, map[string]any{}).AssertRedirect("/plans/venues").Flash[schema.FileDetails]("file")
	if plan.Name != "The loft.pdf" || plan.Viewer != schema.FileViewerPDF {
		t.Errorf("the plan is %+v", plan)
	}

	if err := model.Update(ctx, &loft, db.Values{"capacity": 0}); err != nil {
		t.Fatal(err)
	}
	admin.PostJSON(open, map[string]any{}).AssertForbidden()
}
