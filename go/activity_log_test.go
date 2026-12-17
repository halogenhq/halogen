package halogen_test

import (
	"cmp"
	"context"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/pagination"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

// A log that keeps its entries elsewhere than in a table, oldest first.
type memoryLog struct {
	entries []halogen.StoredActivity[staffer]
}

func (m *memoryLog) Record(_ context.Context, activity halogen.Activity) error {
	entry := halogen.StoredActivity[staffer]{Activity: activity, ID: fmt.Sprintf("01J%023d", len(m.entries)+1), CreatedAt: time.Now()}
	if id, err := strconv.ParseInt(activity.Actor, 10, 64); err == nil {
		entry.User = &staffer{ID: id}
	}
	m.entries = append(m.entries, entry)

	return nil
}

func (m *memoryLog) newest(keeps func(halogen.StoredActivity[staffer]) bool) []halogen.StoredActivity[staffer] {
	var found []halogen.StoredActivity[staffer]
	for _, entry := range m.entries {
		if keeps(entry) {
			found = append(found, entry)
		}
	}
	slices.SortFunc(found, func(a, b halogen.StoredActivity[staffer]) int { return cmp.Compare(b.ID, a.ID) })

	return found
}

func (m *memoryLog) Timeline(_ context.Context, record halogen.ActivityRecord, page pagination.Page) (*pagination.CursorPaginator[halogen.StoredActivity[staffer]], error) {
	entries := m.newest(func(entry halogen.StoredActivity[staffer]) bool {
		return record == halogen.ActivityRecord{Panel: entry.Panel, Resource: entry.Resource, Key: entry.RecordKey}
	})

	return pagination.NewCursor(entries[:min(page.Size, len(entries))], page, pagination.Cursor{}, pagination.Cursor{}), nil
}

func (m *memoryLog) List(_ context.Context, query halogen.ActivityQuery) ([]halogen.StoredActivity[staffer], error) {
	entries := m.newest(func(entry halogen.StoredActivity[staffer]) bool {
		return entry.Panel == query.Panel && (slices.Contains(query.Resources, entry.Resource) || query.WithoutRecord && entry.Resource == "") &&
			(len(query.Events) == 0 || slices.Contains(query.Events, entry.Event)) && (query.Before == "" || entry.ID < query.Before)
	})

	return entries[:min(query.Limit, len(entries))], nil
}

func (m *memoryLog) Actors(context.Context, string) ([]staffer, error) {
	return []staffer{{ID: 1}}, nil
}

func (m *memoryLog) Prune(context.Context, string, time.Time) (int64, error) { return 0, nil }

func (m *memoryLog) HasTable(context.Context) (bool, error) { return true, nil }

func TestAPanelShowsTheHistoryThatTheHostsOwnLogKeepsToWhomItsRecordsShow(t *testing.T) {
	log := &memoryLog{}
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"},
	}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		ActivityLog(log).ActivityLogPage(staffersOnly).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm", "version": "7:1024"}).
		AssertRedirectContains("/admin/clippings/hanoi.png")
	if len(log.entries) != 1 {
		t.Fatalf("the save left %+v", log.entries)
	}
	want := halogen.Activity{Actor: "1", Panel: "/admin", Resource: "clippings", RecordKey: "hanoi.png", Event: "updated"}
	saved := log.entries[0].Activity
	changes := saved.Changes
	saved.Changes = nil
	if !reflect.DeepEqual(saved, want) || len(changes) != 1 || changes[0].Field != "note" || string(changes[0].New) != `"Hoàn Kiếm"` {
		t.Errorf("the save left %+v with %+v", saved, changes)
	}
	entries := editor.Get("/admin/clippings/hanoi.png").AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	if len(entries) != 1 || len(entries[0].Changes) != 1 || string(entries[0].Changes[0].Old) != `"Old Quarter"` {
		t.Errorf("the timeline shows %+v", entries)
	}

	// The store no longer finds the record of the newer entries, more than one read of the log holds.
	for range 120 {
		if err := log.Record(t.Context(), halogen.Activity{Actor: "1", Panel: "/admin", Resource: "clippings", RecordKey: "gone.png", Event: "updated"}); err != nil {
			t.Fatal(err)
		}
	}
	editor.Get("/admin/activity?filter[event][]=updated").AssertOK().
		AssertPropCount("records.data", 1).
		AssertProp("records.data.0.record_key", "hanoi.png")
}

// A store that tells a record that is gone from one that the user may not see.
type heldClippings struct {
	editableClippings
	held []string
}

func (c heldClippings) Exists(_ context.Context, key string) (bool, error) {
	return slices.Contains(c.held, key), nil
}

type sweepClippings struct{}

func (sweepClippings) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("Sweep")
}

func (sweepClippings) Authorize(context.Context, *staffer) error { return nil }

func (sweepClippings) Handle(context.Context, *staffer, struct{}) (*action.Result, error) {
	return action.Success("Swept."), nil
}

func TestTheLogKeepsTheRunsOnNoRecordAndTheEntriesOfARecordThatIsGone(t *testing.T) {
	log := &memoryLog{}
	count := 3
	store := heldClippings{editableClippings: editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}}, held: []string{"hanoi.png", "private.png"}}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(renderer).ActivityLog(log).ActivityLogPage(staffersOnly).
		Resources(clippingResource(store).WithoutCreatePage().IndexHeaderActions(action.NewResourceAction(sweepClippings{}))).
		CustomPages(halogen.NewCustomPage(tallyPage{&count}).HeaderActions(action.NewPageAction(resetTally{&count}))).
		AssetModules(testModule(renderer).Pages("Tally"))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	halogentest.CallAction(editor.From("/admin/clippings").WithoutRedirects().Client, "/admin/clippings", "sweep-clippings", nil).AssertFound()
	halogentest.CallAction(editor.From("/admin/tally").WithoutRedirects().Client, "/admin/tally", "reset-tally", nil).AssertFound()
	var ran []halogen.Activity
	for _, entry := range log.entries {
		ran = append(ran, entry.Activity)
	}
	want := []halogen.Activity{
		{Actor: "1", Panel: "/admin", Resource: "clippings", Event: "sweep-clippings"},
		{Actor: "1", Panel: "/admin", Resource: "tally", Event: "reset-tally"},
	}
	if !reflect.DeepEqual(ran, want) {
		t.Fatalf("the runs left %+v", ran)
	}
	// The store finds no gone.png, and says that it is gone. It holds private.png, which it doesn't find for the user.
	for _, key := range []string{"gone.png", "private.png"} {
		if err := log.Record(t.Context(), halogen.Activity{Actor: "1", Panel: "/admin", Resource: "clippings", RecordKey: key, Event: "deleted"}); err != nil {
			t.Fatal(err)
		}
	}

	rows := editor.Get("/admin/activity").AssertOK().Prop[[]map[string]any]("records.data")
	var shown []string
	for _, row := range rows {
		shown = append(shown, fmt.Sprint(row["label"], " ", row["record_key"]))
	}
	if want := []string{"Deleted gone.png", "Reset <nil>", "Sweep <nil>"}; !reflect.DeepEqual(shown, want) {
		t.Errorf("the Activity page lists %q", shown)
	}
}
