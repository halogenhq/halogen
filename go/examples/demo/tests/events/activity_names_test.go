package events

import (
	"slices"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// A panel whose slots and venues each show in two places: the slots under their meetup and in a list of their own, the
// venues at the top and in a cluster that keeps no history of them.
func programmeHistory() *halogen.Panel[models.User] {
	slots := func() *halogen.Resource[models.AgendaItem, models.User] {
		return panels.NewResource[models.AgendaItem]().WithoutTenantScope().
			RecordTitleAttribute(func(a *models.AgendaItem) *string { return &a.Title }).
			Policy(Policy[models.AgendaItem]{
				Owner:   "AgendaItemPolicy",
				ViewAny: policies.ViewAnyAgendaItems, Create: policies.CreateAgendaItem, Update: policies.UpdateAgendaItem, Delete: policies.DeleteAgendaItem,
			}).
			Form(func(a *models.AgendaItem) *form.Form { return form.New(form.NewTextInput(&a.Title).Required()) }).
			Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.Title)) })
	}
	venues := func() *halogen.Resource[models.Venue, models.User] {
		return panels.NewResource[models.Venue]().WithoutTenantScope().
			Policy(Policy[models.Venue]{
				Owner:   "VenuePolicy",
				ViewAny: policies.ViewAnyVenues, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue,
			}).
			Form(func(v *models.Venue) *form.Form { return form.New(form.NewTextInput(&v.Name).Required()) }).
			Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) })
	}
	meetups := panels.NewResource[models.Meetup]().WithoutTenantScope().
		Policy(Policy[models.Meetup]{
			ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup,
		}).
		Form(func(m *models.Meetup) *form.Form { return form.New(form.NewTextInput(&m.Title).Required()) }).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) })
	town := halogen.NewCluster("Town")

	return halogen.NewPanel("programmes", policies.ViewPanel).Renderer(react.New()).
		Tenant[models.Publication]().
		ActivityLog(admin.Activity).ActivityLogPage(policies.ViewActivity).
		Resources(
			slots(), meetups, slots().ParentResource(meetups, func(a *models.AgendaItem) **models.Meetup { return &a.Meetup }),
			venues(), venues().Cluster(town).WithoutActivityLog(),
		)
}

func withProgrammeHistory(t *testing.T) (*laraveltest.Client, *webtest.Client, models.AgendaItem) {
	t.Helper()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, programmeHistory())
	}))
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}
	slot := models.AgendaItem{MeetupID: meetup.ID, Title: "Doors open", StartsAt: "18:30:00"}
	if err := model.Create(client.Context(), &slot); err != nil {
		t.Fatal(err)
	}

	return client, tests.As(t, client, models.RoleAdmin), slot
}

// The titles of the records whose entries the Activity page shows of resource.
func shownOf(t *testing.T, reader *webtest.Client, resource string) []string {
	t.Helper()
	var titles []string
	for _, row := range reader.Get("/programmes/forge/activity?filter[resource][]=" + resource).AssertOK().Prop[[]schema.ResourceRecord]("records.data") {
		titles = append(titles, string(row["record"]))
	}

	return titles
}

func TestTheActivityLogNamesAResourceByItsWholePath(t *testing.T) {
	client, admins, slot := withProgrammeHistory(t)
	venue := hall(t, client, "Han River Loft")
	under := "/programmes/forge/meetups/" + itoa(slot.MeetupID) + "/agenda-items/" + itoa(slot.ID)

	admins.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(under, map[string]any{"title": "Welcome"}).AssertFound()
	admins.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/programmes/forge/town/venues/"+itoa(venue.ID), map[string]any{"name": "Han River Hall"}).AssertFound()

	updated := func(e halogen.StoredActivity[models.User]) bool { return e.Event == "updated" }
	halogentest.AssertActivityLogged(t, client.Context(), admin.Activity, "/programmes", "meetups/agenda-items", slot.ID, updated)
	halogentest.AssertActivityNotLogged(t, client.Context(), admin.Activity, "/programmes", "agenda-items", slot.ID)
	halogentest.AssertActivityNotLogged(t, client.Context(), admin.Activity, "/programmes", "town/venues", venue.ID)
	halogentest.AssertActivityNotLogged(t, client.Context(), admin.Activity, "/programmes", "venues", venue.ID)

	if shown := shownOf(t, admins, "meetups/agenda-items"); !slices.Equal(shown, []string{`"Welcome"`}) {
		t.Errorf("the Activity page shows %s of the meetups' slots", shown)
	}
	if shown := shownOf(t, admins, "agenda-items"); len(shown) != 0 {
		t.Errorf("the Activity page shows %s of the list of every slot", shown)
	}
	timeline := func(page string) []schema.ActivityEntry {
		return admins.Get(page).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	}
	if entries := timeline(under); len(entries) != 1 || *entries[0].Resource != "meetups/agenda-items" {
		t.Errorf("the slot's timeline under its meetup is %+v", entries)
	}
	if entries := timeline("/programmes/forge/agenda-items/" + itoa(slot.ID)); len(entries) != 0 {
		t.Errorf("the slot's timeline in the list of every slot is %+v", entries)
	}
}

func TestARelationManagersWritesAreInTheLogUnderTheirOwnResource(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = append(options.Packages, programmes().ActivityLog(admin.Activity))
	}))
	meetup := models.Meetup{Title: "Rust Hanoi", StartsAt: time.Now().Add(7 * 24 * time.Hour)}
	if err := model.Create(client.Context(), &meetup); err != nil {
		t.Fatal(err)
	}
	slot := models.AgendaItem{MeetupID: meetup.ID, Title: "Doors open", StartsAt: "18:30:00"}
	if err := model.Create(client.Context(), &slot); err != nil {
		t.Fatal(err)
	}

	tests.As(t, client, models.RoleAdmin).WithoutRedirects().
		PostJSON("/programmes/forge/meetups/"+itoa(meetup.ID)+"/relations/agenda_items/"+itoa(slot.ID)+"/actions/delete", nil).AssertFound()

	halogentest.AssertActivityLogged(t, client.Context(), admin.Activity, "/programmes", "meetups/slots", slot.ID,
		func(e halogen.StoredActivity[models.User]) bool { return e.Event == "deleted" })
}

func TestAnEntryWithoutATitleShowsOnlyWhenItsNameIsOneResources(t *testing.T) {
	client, admins, slot := withProgrammeHistory(t)
	write := func(resource string, key int64, title any) {
		t.Helper()
		if err := db.Table("activity_log").Insert(client.Context(), db.Values{
			"id": time.Now().Format("20060102150405.0000000"), "panel": "/programmes", "resource": resource, "record_key": itoa(key), "record_title": title,
			"event": "updated", "changes": "[]", "created_at": time.Now().UTC(), "user_id": 1, "tenant": "1",
		}); err != nil {
			t.Fatal(err)
		}
	}
	write("meetups", slot.MeetupID, nil)
	write("agenda-items", slot.ID, nil)

	if shown := shownOf(t, admins, "meetups"); len(shown) != 1 {
		t.Errorf("the Activity page shows %s of the meetups", shown)
	}
	if shown := shownOf(t, admins, "agenda-items"); len(shown) != 0 {
		t.Errorf("the Activity page shows %s of an entry that may be of a meetup's slot", shown)
	}
	timeline := "/programmes/forge/agenda-items/" + itoa(slot.ID)
	if entries := admins.Get(timeline).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data"); len(entries) != 0 {
		t.Errorf("the slot's timeline shows %+v", entries)
	}
	write("agenda-items", slot.ID, "")
	if shown := shownOf(t, admins, "agenda-items"); len(shown) != 1 {
		t.Errorf("the Activity page shows %s of the entry written with a title", shown)
	}
}
