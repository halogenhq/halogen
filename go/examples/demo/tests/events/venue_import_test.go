package events

import (
	"context"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/workflowtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The Forge books its nights one at a time, so a venue's season comes as a sheet in this test's panel alone.
func seasons() *halogen.Panel[models.User] {
	season := panels.NewRelationManager(func(v *models.Venue) *[]models.Meetup { return &v.Meetups }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), form.NewDateTimePicker(&m.StartsAt).Required())
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		RecordActions(action.NewRecordAction(confirmBooking{})).
		Import(func(m *models.Meetup) *imports.Importer {
			return imports.New(imports.NewColumn(&m.Title).RequiredMapping(), imports.NewColumn(&m.StartsAt).RequiredMapping())
		})
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Venue]{
			ViewAny: policies.ViewAnyVenues, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
		}).
		Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
		RelationManagers(season)
	meetups := panels.NewResource[models.Meetup]().WithoutCreatePage().WithoutTenantScope().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })

	return halogen.NewPanel("seasons", policies.ViewPanel).
		Renderer(react.New()).
		Tenant[models.Publication]().
		DatabaseNotifications(databasenotifications.New("notifications")).
		Resources(venues, meetups)
}

type confirmBooking struct{}

func (confirmBooking) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Queued()
}

func (confirmBooking) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (confirmBooking) Handle(ctx context.Context, meetup *models.Meetup, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Booking confirmed."), model.Update(ctx, meetup, db.Values{"title": meetup.Title + " (confirmed)"})
}

func TestAQueuedBookingRunsOnTheVenuesMeetup(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, seasons())
	}))
	ctx := client.Context()
	loft := room(t, client, "The loft", 40)
	night := models.Meetup{VenueID: &loft.ID, Title: "Rust night", StartsAt: client.Now().Add(24 * time.Hour)}
	if err := model.Create(ctx, &night); err != nil {
		t.Fatal(err)
	}
	fake, notifications := queuetest.New(client), notificationtest.New(client)
	organiser := tests.As(t, client, models.RoleAdmin).WithoutRedirects()
	meetups := halogentest.NewRelationManager("/seasons/forge/venues/"+itoa(loft.ID), "meetups")
	meetups.CallAction(organiser, night.ID, "confirm-booking", nil).AssertFound()
	halogentest.AssertActionQueued(t, fake, "venues", "confirm-booking")
	halogentest.AssertBulkBatch(t, fake, 1)
	batch := halogentest.QueuedRelationManagerRun(t, fake, "venues", "meetups")
	client.AssertDatabaseHas("meetups", db.Values{"id": night.ID, "title": "Rust night"})
	for _, job := range batch.Jobs {
		client.Attempt(job.(queue.Job)).AssertSucceeded()
	}
	halogentest.AssertQueuedOutcome(t, ctx, batch, night.ID, schema.OutcomeSucceeded)
	client.AssertDatabaseHas("meetups", db.Values{"id": night.ID, "venue_id": loft.ID, "title": "Rust night (confirmed)"})
	halogentest.RunBatchFinally(t, ctx, batch, false)
	client.Attempt(halogentest.QueuedRunFinish(t, fake, "venues")).AssertSucceeded()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, tests.Staff(t, ctx, models.RoleAdmin), func(n schema.Notification) bool {
		return n.Title == "Booking confirmed." && n.Status == schema.StatusSuccess
	})
}

func TestTheViewPageOfAVenueTakesNoSeason(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, seasons())
	}))
	loft := room(t, client, "The loft", 40)
	admin := tests.As(t, client, models.RoleAdmin)
	venue := "/seasons/forge/venues/" + itoa(loft.ID)

	admin.Get(venue+"/edit?relation=meetups").AssertOK().AssertPropCount("relationManager:meetups.resource.table.importer.columns", 2)
	admin.Get(venue+"?relation=meetups").AssertOK().
		AssertProp("relationManager:meetups.resource.table.headerActions", []any{}).
		AssertPropMissing("relationManager:meetups.resource.table.importer")
}

// An organiser moves to the newsroom while a venue's season imports, so the
// run stops. Back on the community team, they try it again from its
// notification, and from their runs once it has stopped again, at the venue
// that it fills and no other.
func TestAVenuesSeasonThatStoppedGoesOnIntoItsVenue(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, seasons())
	}))
	ctx := client.Context()
	fake, workflows, notifications := queuetest.New(client), workflowtest.New(client), notificationtest.New(client)
	member := tests.Hire(t, ctx, models.RoleModerator, "lan.pham@example.com")
	organiser := tests.AsUser(client.NewBrowser(), member)
	loft, hall := room(t, client, "The loft", 40), room(t, client, "The hall", 120)
	meetupsOf := func(venue models.Venue) string {
		return "/seasons/forge/venues/" + strconv.FormatInt(venue.ID, 10) + "/relations/meetups"
	}
	edit := strings.TrimSuffix(meetupsOf(loft), "relations/meetups") + "edit"

	sheet := "Title,Starts at\r\nRust night,2027-03-04T11:00:00Z\r\n"
	halogentest.Import(organiser.From(edit), meetupsOf(loft), "season.csv", []byte(sheet), nil).AssertRedirect(edit)
	run := halogentest.RunImportWorkflow(t, client, workflows, "venues")
	halogentest.AssertImportQueued(t, fake, "venues.meetups", 1)
	stop := func() {
		for _, role := range []models.Role{models.RoleAuthor, models.RoleModerator} {
			member.Role = role
			if err := model.Save(ctx, member); err != nil {
				t.Fatal(err)
			}
			if role == models.RoleAuthor {
				run.Advance().AssertFailed()
			}
		}
	}
	client.Travel(11 * time.Minute)
	stop()

	var retry string
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member, func(n schema.Notification) bool {
		if n.Title != "Import stopped" || len(n.Actions) != 1 || n.Actions[0].RunURL == nil {
			return false
		}
		retry = *n.Actions[0].RunURL
		return true
	})
	_, id, ok := strings.Cut(retry, meetupsOf(loft)+"/imports/retry/")
	if !ok {
		t.Fatalf("the notification tries again at %q", retry)
	}
	retry = meetupsOf(loft) + "/imports/retry/" + id
	organiser.PostJSON(meetupsOf(hall)+"/imports/retry/"+id, map[string]any{}).AssertNotFound()
	tryAgain := func() {
		organiser.From(edit).PostJSON(retry, map[string]any{}).AssertRedirect(edit)
	}
	tryAgain()

	stop()
	if again := organiser.Get(edit).AssertOK().Prop[string]("queuedRuns.0.notification.actions.0.runUrl"); !strings.HasSuffix(again, retry) {
		t.Errorf("the organiser's runs try the import again at %q, not %q", again, retry)
	}
	tryAgain()
	run.Advance().AssertCompleted()

	booked, err := model.Query[models.Meetup]().WhereEq("title", "Rust night").Get(ctx)
	if err != nil || len(booked) != 1 || booked[0].VenueID == nil || *booked[0].VenueID != loft.ID {
		t.Errorf("the season booked %+v, not one night at venue %d: %v", booked, loft.ID, err)
	}
}
