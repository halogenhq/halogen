package halogen_test

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"fmt"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/pagination"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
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
			(len(query.Events) == 0 || slices.Contains(query.Events, entry.Event)) && !slices.Contains(query.WithoutEvents, entry.Event) &&
			(query.RecordKey == "" || entry.RecordKey == query.RecordKey) &&
			(query.Search == "" || entry.RecordKey == query.Search || strings.Contains(strings.ToLower(entry.RecordTitle), strings.ToLower(query.Search))) &&
			(query.Before == "" || entry.ID < query.Before)
	})

	return entries[:min(query.Limit, len(entries))], nil
}

func (m *memoryLog) Find(_ context.Context, panel string, ids []string) ([]halogen.StoredActivity[staffer], error) {
	return m.newest(func(entry halogen.StoredActivity[staffer]) bool {
		return entry.Panel == panel && slices.Contains(ids, entry.ID)
	}), nil
}

func (m *memoryLog) Actors(context.Context, string) ([]staffer, error) {
	return []staffer{{ID: 1}}, nil
}

func (m *memoryLog) Prune(context.Context, string, time.Time) (int64, error) { return 0, nil }

func (m *memoryLog) HasTable(context.Context) (bool, error) { return true, nil }

func (m *memoryLog) HasRecordTitle(context.Context) (bool, error) { return true, nil }

func TestTheActivityPageTakesItsSlugOnceThePanelShowsIt(t *testing.T) {
	panel := func() *halogen.Panel[staffer] {
		return halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
			Pages(halogen.NewPage[clippingNote]("Activity", staffersOnly).
				Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }))
	}

	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel().ActivityLog(&memoryLog{}).ActivityLogPage(staffersOnly)}})
	if err == nil || !strings.Contains(err.Error(), "the activity page's slug is taken") {
		t.Errorf("the boot doesn't refuse the activity page beside the Activity page: %v", err)
	}
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel()}})
	client.ActingAs(&staffer{ID: 1}).Get("/admin/activity").AssertOK()
}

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

	editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm"}).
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

func TestTheActivityPageLeavesOutTheRecordsWhoseHistoryThePolicyWithholds(t *testing.T) {
	log := &memoryLog{}
	policy := clippingPolicy()
	policy.ViewActivity = func(c *clipping) auth.Ability[staffer] {
		if c.Name == "hanoi.png" {
			return staffersOnly()
		}
		return editorsOnly()
	}
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}, {Name: "hue.png"}}}, versions: map[string]string{}}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		ActivityLog(log).ActivityLogPage(staffersOnly).
		Resources(clippingResource(store).Policy(policy).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	for range 30 {
		for _, name := range []string{"hanoi.png", "hue.png"} {
			if err := log.Record(t.Context(), halogen.Activity{Actor: "1", Panel: "/admin", Resource: "clippings", RecordKey: name, Event: "updated"}); err != nil {
				t.Fatal(err)
			}
		}
	}

	for _, reader := range []struct {
		id    int64
		sizes []int
		seen  []string
	}{
		{1, []int{25, 25, 10}, []string{"hanoi.png", "hue.png"}},
		{2, []int{25, 5, 0}, []string{"hanoi.png"}},
	} {
		var seen []string
		for i, size := range reader.sizes {
			rows := client.ActingAs(&staffer{ID: reader.id}).Get(fmt.Sprintf("/admin/activity?page=%d", i+1)).AssertOK().Prop[[]map[string]any]("records.data")
			if len(rows) != size {
				t.Errorf("page %d of staffer %d has %d entries, not %d", i+1, reader.id, len(rows), size)
			}
			for _, row := range rows {
				seen = append(seen, row["record_key"].(string))
			}
		}
		slices.Sort(seen)
		if seen = slices.Compact(seen); !slices.Equal(seen, reader.seen) {
			t.Errorf("staffer %d reads the entries of %q", reader.id, seen)
		}
	}
	client.ActingAs(&staffer{ID: 2}).Get("/admin/clippings/hue.png").AssertOK()
}

func TestTheActivityLogKeepsNoTitleThatIsAPassword(t *testing.T) {
	log := &memoryLog{}
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"}}
	resource := clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions().
		RecordTitleAttribute(func(c *clipping) *string { return &c.Note }).
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note).Password()) })
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).ActivityLog(log).Resources(resource)
	laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).
		From("/admin/clippings/hanoi.png/edit").WithoutRedirects().
		WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoan Kiem"}).AssertFound()

	if len(log.entries) != 1 || log.entries[0].RecordTitle != "" {
		t.Errorf("the save left %+v", log.entries)
	}
}

func TestTheActivityPageNamesARecordOnlyToWhoMaySeeItsTitle(t *testing.T) {
	for name, titled := range map[string]func(*halogen.StoreResource[clipping, staffer]) *halogen.StoreResource[clipping, staffer]{
		"attribute": func(r *halogen.StoreResource[clipping, staffer]) *halogen.StoreResource[clipping, staffer] {
			return r.RecordTitleAttribute(func(c *clipping) *string { return &c.Note })
		},
		"function": func(r *halogen.StoreResource[clipping, staffer]) *halogen.StoreResource[clipping, staffer] {
			return r.RecordTitleFunc(func(_ context.Context, c *clipping) string { return c.Note + " (" + c.Name + ")" })
		},
	} {
		t.Run(name, func(t *testing.T) {
			log := &memoryLog{}
			store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"}}
			resource := titled(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions().
				Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note).VisibleFor(editorsOnly)) }))
			panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
				ActivityLog(log).ActivityLogPage(staffersOnly).Resources(resource)
			client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
			editor, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

			editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().
				WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoan Kiem"}).AssertFound()
			if len(log.entries) != 1 || !strings.HasPrefix(log.entries[0].RecordTitle, "Hoan Kiem") {
				t.Fatalf("the save left %+v", log.entries)
			}
			title := log.entries[0].RecordTitle
			editor.Get("/admin/activity").AssertOK().AssertProp("records.data.0.record", title).AssertProp("records.data.0.record_kind", "Clipping")
			editor.Get("/admin/activity?search=KIEM").AssertOK().AssertPropCount("records.data", 1)
			hidden := writer.Get("/admin/activity").AssertOK().AssertProp("records.data.0.record", "hanoi.png")
			if strings.Contains(hidden.Body, "Hoan Kiem") {
				t.Error("the page names the record to a reader whom the title is hidden from")
			}
			writer.Get("/admin/activity?search=KIEM").AssertOK().AssertPropCount("records.data", 0)
			writer.Get("/admin/activity?search=hanoi.png").AssertOK().AssertPropCount("records.data", 1)
		})
	}
}

func TestTheActivityPagesExportHoldsWhatItsReaderSees(t *testing.T) {
	log := &memoryLog{}
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7:1024"}}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		ActivityLog(log).ActivityLogPage(staffersOnly).ActivityLogExport(staffersOnly).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions().
			Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note).VisibleFor(editorsOnly)) }))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

	editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().
		WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "=1+1"}).AssertFound()
	// More than one read of the log holds, between them one that the page leaves out.
	for i := range 120 {
		key := "hanoi.png"
		if i == 60 {
			key = "gone.png"
		}
		if err := log.Record(t.Context(), halogen.Activity{Actor: "1", Panel: "/admin", Resource: "clippings", RecordKey: key, Event: "deleted"}); err != nil {
			t.Fatal(err)
		}
	}

	columns := []string{"after", "event", "field", "before", "record_key"}
	rows := halogentest.ExportRows(t, editor.Client, "/admin/activity", halogentest.ExportChoice{Query: "filter[event][]=updated&page=2", Columns: columns})
	if want := [][]string{{"Event", "Record ID", "Field", "Before", "After"}, {"Updated", "hanoi.png", "Note", "Old Quarter", "'=1+1"}}; !reflect.DeepEqual(rows, want) {
		t.Errorf("the editor's file holds %q", rows)
	}
	if rows := halogentest.ExportRows(t, editor.Client, "/admin/activity", halogentest.ExportChoice{Query: "filter[event][]=deleted"}); len(rows) != 120 {
		t.Errorf("the file of the deletes has %d rows", len(rows))
	}
	rows = halogentest.ExportRows(t, writer.Client, "/admin/activity", halogentest.ExportChoice{Query: "filter[event][]=updated", Columns: columns})
	if strings.Contains(fmt.Sprint(rows), "Old Quarter") {
		t.Errorf("the writer's file holds %q", rows)
	}

	newest := log.entries[len(log.entries)-1].Activity
	if newest.Event != "export_downloaded" || newest.Resource != "activity" || newest.Actor != "2" {
		t.Errorf("the export left %+v", newest)
	}
	editor.Get("/admin/activity?filter[event][]=export_downloaded").AssertOK().AssertPropCount("records.data", 3)
}

func TestThePanelKeepsTheExportOfTheLogFromWhomItDoes(t *testing.T) {
	serve := func(set func(*halogen.Panel[staffer]) *halogen.Panel[staffer]) *laraveltest.Client {
		panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).ActivityLog(&memoryLog{}).ActivityLogPage(staffersOnly)

		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{set(panel)}})
	}
	without := serve(func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] { return panel }).ActingAs(&staffer{ID: 1})
	without.Get("/admin/activity").AssertOK().AssertPropMissing("resource.table.exporter")
	without.PostJSON("/admin/activity/exports", nil).AssertNotFound()

	client := serve(func(panel *halogen.Panel[staffer]) *halogen.Panel[staffer] {
		return panel.ActivityLogExport(editorsOnly)
	})
	editor, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})
	editor.Get("/admin/activity").AssertOK().AssertPropCount("resource.table.exporter.columns", 9)
	file := editor.WithoutRedirects().PostJSON("/admin/activity/exports", nil).AssertFound().Header.Get("Location")
	editor.Get(file + "0").AssertForbidden()
	writer.Get("/admin/activity").AssertOK().AssertPropMissing("resource.table.exporter")
	writer.PostJSON("/admin/activity/exports", nil).AssertForbidden()
	writer.Get(file).AssertForbidden()

	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).ActivityLog(&memoryLog{}).ActivityLogExport(staffersOnly)
	if _, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel}}); err == nil || !strings.Contains(err.Error(), "ActivityLogExport exports what the Activity page shows, and the panel has none: add ActivityLogPage") {
		t.Errorf("the boot takes an export without the page: %v", err)
	}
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
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().ViewHeaderActions().
			IndexHeaderActions(action.NewResourceAction(sweepClippings{}))).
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
	if want := []string{"Deleted gone.png", "Ran Reset <nil>", "Ran Sweep <nil>"}; !reflect.DeepEqual(shown, want) {
		t.Errorf("the Activity page lists %q", shown)
	}
}

// What the record's pages show of a clipping: its note, and a credit that the clipping itself doesn't hold.
type captionData struct {
	Note   string `json:"note"`
	Credit string `json:"credit"`
}

// The first staffer edits; the others read.
func editorsOnly() auth.Ability[staffer] {
	return func(_ context.Context, user *staffer) error { return auth.Allow(user.ID == 1) }
}

// A store whose pages write over its rows, as a record page's submit does.
type captionedClippings struct {
	editableClippings
	credits map[string]string
}

func TestARecordPagesSaveIsItsRecordsUpdateWhichEachReaderSeesAsItsPagesShowThem(t *testing.T) {
	log := &memoryLog{}
	panels := halogen.For[staffer]()
	store := captionedClippings{editableClippings: editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png", Note: "Citadel"}}}, versions: map[string]string{}}, credits: map[string]string{}}
	// The caption opens to everyone on Hanoi's clipping, and to the editors alone on the others.
	caption := panels.NewRecordPage[captionData, clipping]("Caption").
		Form(func(c *captionData) *form.Form {
			return form.New(form.NewTextInput(&c.Note), form.NewTextInput(&c.Credit))
		}).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*captionData, error) {
			return &captionData{Note: c.Note, Credit: store.credits[c.Name]}, nil
		}).
		SubmitFunc(func(_ context.Context, _ *staffer, c *clipping, data captionData) (*halogen.Notification, error) {
			for i := range store.rows {
				if store.rows[i].Name == c.Name {
					store.rows[i].Note = data.Note
				}
			}
			store.credits[c.Name] = data.Credit
			return nil, nil
		}).
		VisibleFor(func(c *clipping) auth.Ability[staffer] {
			if c.Name == "hanoi.png" {
				return staffersOnly()
			}
			return editorsOnly()
		})
	// The review shows the note to the editors alone, which keeps it from the other readers wherever it shows.
	review := panels.NewRecordPage[captionData, clipping]("Review").
		Form(func(c *captionData) *form.Form { return form.New(form.NewTextInput(&c.Note).VisibleFor(editorsOnly)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*captionData, error) {
			return &captionData{Note: c.Note}, nil
		}).
		HeadingFunc(func(ctx context.Context, _ *staffer, c *clipping, _ *captionData) string {
			address, err := panels.NewRecordPage[captionData, clipping]("Review").URL(ctx, c)
			if err != nil {
				return err.Error()
			}
			return address
		})
	resource := clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
		RecordSubNavigation(panels.NewSubNavigation[clipping]().View().Edit().Page(caption).Page(review))
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).
		ActivityLog(log).ActivityLogPage(staffersOnly).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor, writer := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})

	editor.Get("/admin/clippings/hue.png/review").AssertOK().AssertProp("page.title", "http://example.com/admin/clippings/hue.png/review")
	for name, note := range map[string]string{"hanoi.png": "Old Quarter at dusk", "hue.png": "Citadel at noon"} {
		editor.From("/admin/clippings/"+name+"/caption").WithoutRedirects().
			WithHeader("If-Match", "*").PatchJSON("/admin/clippings/"+name+"/caption", map[string]any{"note": note, "credit": "Lan"}).AssertFound()
	}
	if len(log.entries) != 2 {
		t.Fatalf("the saves left %+v", log.entries)
	}
	for _, entry := range log.entries {
		var fields []string
		for _, change := range entry.Changes {
			fields = append(fields, change.Field)
		}
		if entry.Event != "updated" || entry.RecordKey == "" || !slices.Equal(fields, []string{"note", "credit"}) {
			t.Errorf("a save left %+v with %q", entry.Activity, fields)
		}
	}

	timeline := func(reader *webtest.Client, name string) []string {
		entries := reader.Get("/admin/clippings/" + name).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
		return changedFields(entries)
	}
	listed := func(reader *webtest.Client, name string) []string {
		var entries []schema.ActivityEntry
		for _, row := range reader.Get("/admin/activity").AssertOK().Prop[[]map[string]any]("records.data") {
			if row["record_key"] != name {
				continue
			}
			data, err := json.Marshal(row["entry"])
			if err != nil {
				t.Fatal(err)
			}
			var entry schema.ActivityEntry
			if err := json.Unmarshal(data, &entry); err != nil {
				t.Fatal(err)
			}
			entries = append(entries, entry)
		}
		return changedFields(entries)
	}
	for _, read := range []func(*webtest.Client, string) []string{timeline, listed} {
		if fields := read(editor.Client, "hanoi.png"); !slices.Equal(fields, []string{"note", "credit"}) {
			t.Errorf("the editor reads %q of Hanoi's save", fields)
		}
		if fields := read(writer.Client, "hanoi.png"); !slices.Equal(fields, []string{"credit"}) {
			t.Errorf("a writer reads %q of Hanoi's save", fields)
		}
		if fields := read(writer.Client, "hue.png"); len(fields) != 0 {
			t.Errorf("a writer reads %q of Hue's save, whose caption they may not open", fields)
		}
	}
}

func changedFields(entries []schema.ActivityEntry) []string {
	var fields []string
	for _, entry := range entries {
		for _, change := range entry.Changes {
			fields = append(fields, change.Field)
		}
	}

	return fields
}

// It licenses a clipping in tables of its own, which the clipping's form doesn't show.
type licenseClipping struct{}

func (licenseClipping) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Label("License")
}

func (licenseClipping) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (licenseClipping) Handle(ctx context.Context, _ *clipping, _ *staffer, _ struct{}) (*action.Result, error) {
	if err := action.Changed(ctx, action.NewChange("rights_holder", "Rights holder", nil, "Thanh Ha")); err != nil {
		return nil, err
	}
	if err := action.Changed(ctx, action.NewChange("licence_key", "Licence key", "k-1", "k-2").Secret()); err != nil {
		return nil, err
	}

	return action.Success("Licensed."), nil
}

type licenseClippings struct{}

func (licenseClippings) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Label("License")
}

func (licenseClippings) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (licenseClippings) Handle(ctx context.Context, c *clipping, _ *staffer, _ struct{}) error {
	return action.Changed(ctx, action.NewChange("rights_holder", "Rights holder", nil, c.Name))
}

// It runs on no record, so it has no record's change to report.
type licenseEveryClipping struct{ reported *error }

func (licenseEveryClipping) Definition(d *action.Definition[struct{}, struct{}]) *action.Definition[struct{}, struct{}] {
	return d.Label("License all")
}

func (licenseEveryClipping) Authorize(context.Context, *staffer) error { return nil }

func (l licenseEveryClipping) Handle(ctx context.Context, _ *staffer, _ struct{}) (*action.Result, error) {
	*l.reported = action.Changed(ctx, action.NewChange("rights_holder", "Rights holder", nil, "Thanh Ha"))

	return action.Success("Licensed."), nil
}

func TestAnActionsOwnChangesFollowItsFormsInTheLogUnderTheirLabels(t *testing.T) {
	log := &memoryLog{}
	var outside error
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}, {Name: "hue.png"}}}, versions: map[string]string{}}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).ActivityLog(log).
		Resources(clippingResource(store).WithoutCreatePage().EditHeaderActions().ViewHeaderActions().
			RecordActions(action.NewEditAction(), action.NewRecordAction(licenseClipping{})).
			ToolbarActions(action.NewBulkAction(licenseClippings{})).
			IndexHeaderActions(action.NewResourceAction(licenseEveryClipping{&outside})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})
	logged := func(entry halogen.StoredActivity[staffer]) []string {
		var changes []string
		for _, change := range entry.Changes {
			changes = append(changes, fmt.Sprintf("%s %s %s %s", change.Field, change.Label, change.Old, change.New))
		}
		return changes
	}

	halogentest.CallAction(editor.From("/admin/clippings").WithoutRedirects().Client, "/admin/clippings/hanoi.png", "license-clipping", nil).AssertFound()
	halogentest.CallBulkAction(editor.From("/admin/clippings").WithoutRedirects().Client, "/admin/clippings", "license-clippings", []any{"hanoi.png", "hue.png"}, nil).AssertFound()
	halogentest.CallAction(editor.From("/admin/clippings").WithoutRedirects().Client, "/admin/clippings", "license-every-clipping", nil).AssertFound()
	if len(log.entries) != 4 {
		t.Fatalf("the runs left %+v", log.entries)
	}
	want := []string{`rights_holder Rights holder null "Thanh Ha"`, `licence_key Licence key "[redacted]" "[redacted]"`}
	if got := logged(log.entries[0]); log.entries[0].Event != "license-clipping" || !slices.Equal(got, want) {
		t.Errorf("the run on Hanoi's clipping left %s with %q", log.entries[0].Event, got)
	}
	for i, name := range []string{"hanoi.png", "hue.png"} {
		entry := log.entries[1+i]
		if got := logged(entry); entry.RecordKey != name || entry.Batch == "" || !slices.Equal(got, []string{`rights_holder Rights holder null "` + name + `"`}) {
			t.Errorf("the bulk run on %s left %+v", name, entry.Activity)
		}
	}
	if want := "nothing runs on one record here"; outside == nil || !strings.Contains(outside.Error(), want) {
		t.Errorf("a run on no record reports its change with %v", outside)
	}

	entries := editor.Get("/admin/clippings/hanoi.png").AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
	if len(entries) != 2 || len(entries[1].Changes) != 2 {
		t.Fatalf("the timeline shows %+v", entries)
	}
	holder, key := entries[1].Changes[0], entries[1].Changes[1]
	if holder.Field != "rights_holder" || holder.Label != "Rights holder" || string(holder.New) != `"Thanh Ha"` || holder.Masked != nil {
		t.Errorf("the timeline shows the rights holder's change as %+v", holder)
	}
	if key.Label != "Licence key" || key.Masked == nil || !*key.Masked || string(key.Old) != "null" || string(key.New) != "null" {
		t.Errorf("the timeline shows the licence key's change as %+v", key)
	}
}

func TestARestorableResourceKeepsItsActivityLog(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Renderer(halogentest.NewFixtureRenderer()).
		Resources(panels.NewResource[post]().Policy(open[post]()).Restorable().WithoutActivityLog().
			Form(func(p *post) *form.Form { return form.New(form.NewTextInput(&p.Title)) }).
			Table(func(p *post) *table.Table { return table.New(table.NewTextColumn(&p.Title)) })))
	if !strings.Contains(message, "posts resource: its Restorable puts back values that the activity log kept, which its WithoutActivityLog leaves out: remove one of them") {
		t.Errorf("the boot fails with %s", message)
	}
}

func TestARecordPagesURLIsUnderTheResourceThatListsIt(t *testing.T) {
	panels := halogen.For[staffer]()
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{"hanoi.png": "7"}}
	review := func() *halogen.RecordPage[captionData, clipping, staffer] {
		page := panels.NewRecordPage[captionData, clipping]("Review").
			Form(func(c *captionData) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
			MountFunc(func(context.Context, *staffer, *clipping) (*captionData, error) { return &captionData{}, nil })
		return page.HeadingFunc(func(ctx context.Context, _ *staffer, c *clipping, _ *captionData) string {
			address, err := page.URL(ctx, c)
			if err != nil {
				return err.Error()
			}
			return address
		})
	}
	listing := func(slug string) *halogen.StoreResource[clipping, staffer] {
		policy := clippingPolicy()
		policy.Owner = slug
		return clippingResource(store).Slug(slug).Policy(policy).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(panels.NewSubNavigation[clipping]().View().Edit().Page(review()))
	}
	panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).Resources(listing("clippings"), listing("archive"))
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	for _, page := range []string{"/admin/clippings/hanoi.png/review", "/admin/archive/hanoi.png/review"} {
		member.Get(page).AssertOK().AssertProp("page.title", "http://example.com"+page)
	}
}
