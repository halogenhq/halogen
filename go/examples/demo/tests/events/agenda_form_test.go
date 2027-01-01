package events

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	dbschema "go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// programme stores a meetup of the title with an agenda of slots, such as
// "Doors open 15", each starting at half past six.
func programme(t *testing.T, ctx context.Context, title string, slots ...string) (models.Meetup, map[string]int64) {
	t.Helper()
	starts := time.Date(2027, time.March, 4, 11, 0, 0, 0, time.UTC)
	meetup := models.Meetup{
		Title: title, Kind: models.MeetupKindTalk, Level: models.LevelOpen, StartsAt: starts, EndsAt: new(starts.Add(3 * time.Hour)),
		Hashtags: db.JSON[[]string]{V: []string{}}, Languages: db.JSON[[]string]{V: []string{"en"}}, Audiences: db.JSON[[]models.Audience]{V: []models.Audience{}},
		Slides: db.JSON[[]string]{V: []string{}}, SlideNames: db.JSON[map[string]string]{V: map[string]string{}}, Speakers: db.JSON[[]models.Speaker]{V: []models.Speaker{}},
	}
	if err := model.Create(ctx, &meetup); err != nil {
		t.Fatal(err)
	}
	keys := map[string]int64{}
	for i, name := range slots {
		item := models.AgendaItem{MeetupID: meetup.ID, Title: name, StartsAt: "18:30:00", Minutes: new(int32(15)), Position: int32(i + 1)}
		if err := model.Create(ctx, &item); err != nil {
			t.Fatal(err)
		}
		keys[name] = item.ID
	}

	return meetup, keys
}

// agendaOf returns the meetup's slots in order, such as "1 Doors open 15".
func agendaOf(t *testing.T, ctx context.Context, meetup models.Meetup) []string {
	t.Helper()
	slots, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).OrderBy("position").Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	found := make([]string, len(slots))
	for i, slot := range slots {
		found[i] = fmt.Sprintf("%d %s %d", slot.Position, slot.Title, *slot.Minutes)
	}

	return found
}

func assertAgenda(t *testing.T, ctx context.Context, meetup models.Meetup, want ...string) {
	t.Helper()
	if got := agendaOf(t, ctx, meetup); !slices.Equal(got, want) {
		t.Errorf("%s has the agenda %q, not %q", meetup.Title, got, want)
	}
}

// slot is an item of the agenda as the edit page sends it, of the slot with
// key, or a new one for 0.
func slot(key int64, title string, minutes int) map[string]any {
	item := map[string]any{"title": title, "starts_at": "18:30:00", "minutes": minutes}
	if key != 0 {
		item["id"] = key
	}

	return item
}

func withAgenda(title string, items ...any) map[string]any {
	return map[string]any{"title": title, "starts_at": "2027-03-04T11:00:00Z", "ends_at": "2027-03-04T14:00:00Z", "agenda_items": items}
}

func meetupURL(meetup models.Meetup) string { return "/admin/forge/meetups/" + itoa(meetup.ID) }

func TestACreateWritesTheAgendaInOrderAndTheEditPageShowsIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	agenda := halogentest.ReadFormPage(t, editor.Get("/admin/forge/meetups/create").AssertOK()).Field("agenda_items")
	if agenda["component"] != "Repeater" || agenda["itemLabel"] != "title" || agenda["withoutReordering"] != nil || agenda["compact"] != true {
		t.Errorf("the agenda is %v", agenda)
	}

	editor.WithoutRedirects().
		PostJSON("/admin/forge/meetups", withAgenda("Rust Hanoi", slot(0, "Doors open", 15), slot(0, "Talks", 90))).
		AssertRedirectContains("/edit")
	saved, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	assertAgenda(t, ctx, saved, "1 Doors open 15", "2 Talks 90")

	editor.Get(meetupURL(saved)+"/edit").AssertOK().
		AssertPropCount("record.agenda_items", 2).
		AssertProp("record.agenda_items.0.title", "Doors open").
		AssertProp("record.agenda_items.0.starts_at", "18:30:00").
		AssertProp("record.agenda_items.1.title", "Talks").
		AssertProp("record.agenda_items.1.minutes", 90).
		AssertPropMissing("record.agenda_items.0.position").
		AssertPropMissing("record.agenda_items.0.meetup_id")
}

func TestASaveKeepsCreatesChangesReordersAndDeletesTheSlots(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks", "Drinks")

	// The talks move first and run longer, the doors stay as they are, the
	// drinks go, a new slot comes last, and a clone of the doors, which
	// carries their key again, is a slot of its own.
	editor.WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi",
		slot(keys["Talks"], "Talks", 120),
		slot(keys["Doors open"], "Doors open", 15),
		slot(keys["Doors open"], "Doors open", 15),
		slot(0, "Raffle", 10),
	)).AssertRedirect(meetupURL(saved) + "/edit")
	assertAgenda(t, ctx, saved, "1 Talks 120", "2 Doors open 15", "3 Doors open 15", "4 Raffle 10")
	if talks := client.Find[models.AgendaItem](keys["Talks"]); talks.Title != "Talks" || *talks.Minutes != 120 {
		t.Errorf("the talks' item saved another slot: their own is %+v", talks)
	}
	if gone, err := model.Query[models.AgendaItem]().WhereEq("id", keys["Drinks"]).Exists(ctx); err != nil || gone {
		t.Errorf("the slot that the save leaves out stays (%v)", err)
	}

	// A save that leaves the field out leaves the slots as they are.
	input := withAgenda("Rust Hanoi 2027")
	delete(input, "agenda_items")
	editor.WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), input).AssertFound()
	if got := agendaOf(t, ctx, saved); len(got) != 4 {
		t.Errorf("a save without the agenda left %q", got)
	}
}

func TestANewSlotTakesTheTitleOfOneThatTheSameSaveDeletes(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	if err := dbschema.Alter(ctx, "agenda_items", func(table *dbschema.Blueprint) { table.Unique("meetup_id", "title") }); err != nil {
		t.Fatal(err)
	}
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks")

	tests.As(t, client, models.RoleEditor).WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slot(0, "Doors open", 30), slot(keys["Talks"], "Talks", 90))).
		AssertRedirect(meetupURL(saved) + "/edit")
	assertAgenda(t, ctx, saved, "1 Doors open 30", "2 Talks 90")
}

func TestAnItemWithAnotherMeetupsKeyCreatesASlot(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	other, keys := programme(t, ctx, "Rust Saigon", "Keynote")
	saved, _ := programme(t, ctx, "Rust Hanoi")

	tests.As(t, client, models.RoleEditor).WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slot(keys["Keynote"], "Stolen", 5))).
		AssertFound()
	assertAgenda(t, ctx, saved, "1 Stolen 5")
	assertAgenda(t, ctx, other, "1 Keynote 15")
}

func TestASlotThatChangesNothingNeedsNoPolicy(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// A moderator runs the meetup's logistics, and leaves its programme to
	// the editors.
	moderator := tests.As(t, client, models.RoleModerator)
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open")
	moderator.WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Renamed", slot(keys["Doors open"], "Doors open", 15))).
		AssertFound()
	if got := client.Find[models.Meetup](saved.ID).Title; got != "Renamed" {
		t.Errorf("the meetup is titled %q", got)
	}

	// A changed slot is the policy's to allow, which denies it, and the save
	// writes nothing.
	refused := moderator.From(meetupURL(saved)+"/edit").
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Renamed again", slot(keys["Doors open"], "Doors", 15)))
	halogentest.AssertNotified(t, refused, schema.StatusDanger, "Biên tập viên lên chương trình")
	if got := client.Find[models.Meetup](saved.ID).Title; got != "Renamed" {
		t.Errorf("the refused save titled the meetup %q", got)
	}
	assertAgenda(t, ctx, saved, "1 Doors open 15")
}

func TestADeniedSlotRollsBackTheWholeSave(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	// An editor may reschedule a confirmed slot, but not remove it: the
	// change before the removal rolls back with it, and so does the meetup's
	// own.
	editor := tests.As(t, client, models.RoleEditor)
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open", "Keynote")
	keynote := client.Find[models.AgendaItem](keys["Keynote"])
	if err := model.Update(ctx, &keynote, db.Values{"confirmed": true}); err != nil {
		t.Fatal(err)
	}
	refused := editor.From(meetupURL(saved)+"/edit").
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Renamed", slot(keys["Doors open"], "Doors", 30)))
	halogentest.AssertNotified(t, refused, schema.StatusDanger, "Không thể xóa tiết mục đã xác nhận, chỉ có thể dời lịch")
	if got := client.Find[models.Meetup](saved.ID).Title; got != "Rust Hanoi" {
		t.Errorf("the refused save titled the meetup %q", got)
	}
	assertAgenda(t, ctx, saved, "1 Doors open 15", "2 Keynote 15")

	editor.WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slot(keys["Keynote"], "Keynote", 30), slot(keys["Doors open"], "Doors open", 15))).
		AssertFound()
	assertAgenda(t, ctx, saved, "1 Keynote 30", "2 Doors open 15")

	// A moderator, whom the policy doesn't let add a slot, can't create a
	// meetup with one.
	created := tests.As(t, client, models.RoleModerator).From("/admin/forge/meetups/create").
		PostJSON("/admin/forge/meetups", withAgenda("Denied", slot(0, "Doors open", 15)))
	halogentest.AssertNotified(t, created, schema.StatusDanger, "Biên tập viên lên chương trình")
	if denied, err := model.Query[models.Meetup]().WhereEq("title", "Denied").Exists(ctx); err != nil || denied {
		t.Errorf("the refused create left its meetup (%v)", err)
	}
}

func TestTheSlotsThatASaveWritesAreInItsChanges(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open")
	events := eventtest.New(client)
	editor.WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slot(keys["Doors open"], "Doors open", 30))).AssertFound()
	holds := func(changed jsontext.Value, minutes float64) bool {
		var items []map[string]any
		want := map[string]any{"id": float64(keys["Doors open"]), "title": "Doors open", "starts_at": "18:30:00", "minutes": minutes}
		return json.Unmarshal(changed, &items) == nil && len(items) == 1 && maps.Equal(items[0], want)
	}
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		change, ok := e.Change("agenda_items")
		return ok && len(e.Changes) == 1 && holds(change.Old, 15) && holds(change.New, 30)
	})

	updated := len(events.Dispatched[halogen.RecordUpdated]())
	editor.WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slot(keys["Doors open"], "Doors open", 30))).AssertFound()
	if got := len(events.Dispatched[halogen.RecordUpdated]()); got != updated {
		t.Errorf("a save that changed nothing dispatched %d events", got-updated)
	}
}

func TestASaveConflictsWithASlotThatChangedSinceThePageOpened(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	saved, keys := programme(t, ctx, "Rust Hanoi", "Doors open", "Talks")
	version := func() string {
		t.Helper()
		return editor.Get(meetupURL(saved) + "/edit").AssertOK().Prop[string]("record.$version")
	}
	// The page opened at version changes the doors' slot and keeps the
	// talks'.
	stale := func(version string) *webtest.Response {
		t.Helper()
		input := withAgenda("Rust Hanoi", slot(keys["Doors open"], "Doors open", 30), slot(keys["Talks"], "Talks", 15))
		return editor.From(meetupURL(saved)+"/edit").WithHeader("If-Match", version).PatchJSON(meetupURL(saved), input)
	}

	// The talks' slot changes on its own page under the meetup, which leaves
	// the meetup as it was.
	opened := version()
	editor.WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(meetupURL(saved)+"/agenda-items/"+itoa(keys["Talks"]), map[string]any{"title": "Talks", "starts_at": "18:30", "minutes": 120}).
		AssertFound()
	current := version()
	if current == opened {
		t.Fatalf("the agenda's change left the meetup's version at %v", opened)
	}
	stale(opened).
		AssertFlash("conflict.version", current).
		AssertFlash("conflict.theirs.agenda_items.1.minutes", 120).
		AssertFlashMissing("toasts")
	assertAgenda(t, ctx, saved, "1 Doors open 15", "2 Talks 120")

	// A slot added since the page opened is never deleted as one that the
	// save left out.
	raffle := models.AgendaItem{MeetupID: saved.ID, Title: "Raffle", StartsAt: "21:00:00", Minutes: new(int32(10)), Position: 3}
	if err := model.Create(ctx, &raffle); err != nil {
		t.Fatal(err)
	}
	stale(current).AssertFlash("conflict.theirs.agenda_items.2.title", "Raffle")
	assertAgenda(t, ctx, saved, "1 Doors open 15", "2 Talks 120", "3 Raffle 10")

	// A slot deleted since is never created again from the item that held it.
	opened = version()
	talks := client.Find[models.AgendaItem](keys["Talks"])
	if err := model.Delete(ctx, &talks); err != nil {
		t.Fatal(err)
	}
	stale(opened).AssertFlash("conflict.theirs.agenda_items.1.title", "Raffle")
	assertAgenda(t, ctx, saved, "1 Doors open 15", "3 Raffle 10")

	stale(version())
	assertAgenda(t, ctx, saved, "1 Doors open 30", "2 Talks 15")
}

func TestAnAgendaOfMoreSlotsThanAFormProcessesIsA413(t *testing.T) {
	client := tests.New(t)
	editor := tests.As(t, client, models.RoleEditor)
	saved, _ := programme(t, client.Context(), "Rust Hanoi", slices.Repeat([]string{"Talks"}, 501)...)

	editor.Get(meetupURL(saved) + "/edit").AssertStatus(413)
	slots := slices.Repeat([]any{slot(0, "Talks", 15)}, 501)
	editor.WithHeader("If-Match", "*").PatchJSON(meetupURL(saved), withAgenda("Rust Hanoi", slots...)).AssertStatus(413)
}
