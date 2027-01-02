package halogen_test

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"io"
	"net/http"
	"net/url"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	infolist "halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/internal/etag"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"
	"halogenhq.dev/halogen/widgets"
)

// The stores of these tests are fixtures: a list of clippings kept in
// memory that only lists, and one that also finds and saves them with a
// version.

type clipping struct {
	Name string `json:"name"`
	Note string `json:"note"`
}

// A store that only lists.
type clippings struct{ rows []clipping }

func (clippings) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (c clippings) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[clipping], error) {
	return halogen.SourcePage[clipping]{Rows: c.rows, Total: new(len(c.rows))}, nil
}

// A store that finds and saves, with versions.
type editableClippings struct {
	clippings
	versions map[string]string
}

func (c editableClippings) Find(_ context.Context, key string, _ *staffer) (*clipping, error) {
	for _, row := range c.rows {
		if row.Name == key {
			return &row, nil
		}
	}

	return nil, nil
}

func (c editableClippings) Version(record *clipping) string { return c.versions[record.Name] }

func (c editableClippings) Update(_ context.Context, key, version string, data *form.FormData[clipping], _ *staffer) (halogen.Stored[clipping], error) {
	for i, row := range c.rows {
		if row.Name != key {
			continue
		}
		if version != c.versions[key] {
			return halogen.Stored[clipping]{Record: &row, Stale: true}, nil
		}
		if note, ok := data.Get(&data.Record().Note); ok {
			c.rows[i].Note = note
		}
		return halogen.Stored[clipping]{Record: &c.rows[i]}, nil
	}

	return halogen.Stored[clipping]{}, nil
}

func clippingPolicy() halogen.Policy[clipping, staffer] {
	allowed := func(context.Context, *staffer) error { return nil }
	all := func() auth.Ability[staffer] { return allowed }
	each := func(*clipping) auth.Ability[staffer] { return allowed }

	return halogen.Policy[clipping, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}
}

func clippingResource(store halogen.TableSource[clipping, staffer]) *halogen.StoreResource[clipping, staffer] {
	return halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(clippingPolicy()).
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
}

func TestAStoreResourceRefusesPagesAndActionsThatItsStoreCantServe(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(halogen.NewStoreResource[clipping, user](listedClippings{}, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, user]{ViewAny: func() auth.Ability[user] { return everyone() }, Create: func() auth.Ability[user] { return everyone() }, Update: func(*clipping) auth.Ability[user] { return everyone() }, Delete: func(*clipping) auth.Ability[user] { return everyone() }}).
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Note).Sortable()) }).
		RecordActions(action.NewDeleteAction())))
	for _, want := range []string{
		"it has a View page, which its store halogen_test.listedClippings can't serve: the store has no Find method, of StoreFinder. Implement it, or leave the page out with WithoutViewPage",
		"it has a Create page, which its store halogen_test.listedClippings can't serve: the store has no Create method, of StoreCreator. Implement it, or leave the page out with WithoutCreatePage",
		"it has an Edit page, which its store halogen_test.listedClippings can't serve: the store has no Update method, of StoreUpdater",
		"it has a delete action, which its store halogen_test.listedClippings can't serve: the store has no Delete method, of StoreDeleter",
		"the source cannot sort by note",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAStoreResourceWithoutAFormBootsWithoutThePagesThatFillOne(t *testing.T) {
	message := boot(t, halogen.NewPanel("admin", everyone).Resources(halogen.NewStoreResource[clipping, user](listedClippings{}, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, user]{ViewAny: func() auth.Ability[user] { return everyone() }, Update: func(*clipping) auth.Ability[user] { return everyone() }}).
		WithoutCreatePage().WithoutViewPage().
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })))
	if want := "it has an Edit page, whose form has no field: give the resource a Form, or leave the page out with WithoutEditPage"; !strings.Contains(message, want) {
		t.Errorf("the boot error doesn't say %q:\n%s", want, message)
	}
	if strings.Contains(message, "a Create page, whose form") {
		t.Errorf("the boot error names the Create page that the resource leaves out:\n%s", message)
	}
}

func TestAStoreResourcesAccessOpensOnlyWhatItRuns(t *testing.T) {
	message := boot(t, scripted().Resources(halogen.NewStoreResource[clipping, user](listedClippings{}, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, user]{ViewAny: func() auth.Ability[user] { return everyone() }}).
		WithoutCreatePage().WithoutEditPage().WithoutViewPage().RecordActions().EditHeaderActions().
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) }).
		API(func(*clipping) *api.Access { return api.NewReadAccess().Delete().BulkAction[action.DeleteBulkAction]() }).
		AI(func(*clipping) *ai.Access { return ai.NewReadAccess().Action[renote]() })))
	for _, want := range []string{
		"its API access opens the delete bulk action, which the resource doesn't run: show it in its ToolbarActions",
		"its API access opens deleting a record, which the resource doesn't run",
		"its AI access opens the renote action, which the resource doesn't run",
	} {
		if !strings.Contains(message, want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

type star struct{}

func (star) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.RequiresVersion()
}

func (star) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (star) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return nil, nil
}

// feature writes the clipping's note through its store.
type feature struct{ store editableClippings }

func (feature) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Undoable()
}

func (feature) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (f feature) Handle(_ context.Context, c *clipping, _ *staffer, _ struct{}) (*action.Result, error) {
	c.Note = "Front page"
	f.store.save(*c)

	return action.Success("Featured."), nil
}

// save writes the clipping under a version of its own.
func (c editableClippings) save(record clipping) {
	for i, row := range c.rows {
		if row.Name == record.Name {
			c.rows[i] = record
		}
	}
	c.versions[record.Name] += "+"
}

// Its run writes every clipping or none.
type archiveClippings struct{}

func (archiveClippings) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Atomic()
}

func (archiveClippings) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (archiveClippings) Handle(context.Context, *clipping, *staffer, struct{}) error { return nil }

func TestAStoreResourceRefusesAnUndoWithoutUpdateAndAnAtomicBulkAction(t *testing.T) {
	err := hooks(clippingResource(foundClippings{}).WithoutViewPage().WithoutCreatePage().WithoutEditPage().
		RecordActions(action.NewRecordAction(star{}), action.NewRecordAction(feature{})).
		ToolbarActions(action.NewBulkAction(archiveClippings{}))).Boot()
	if err == nil {
		t.Fatal("the resource booted")
	}
	for _, want := range []string{
		"it has an Undoable action, which its store halogen_test.foundClippings can't serve: the store has no Update method, of StoreUpdater",
		"its store has no transaction, which its archive-clippings bulk action's Atomic writes every record or none in: remove its Atomic",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, err)
		}
	}
	if strings.Contains(err.Error(), "its star action") {
		t.Errorf("the boot refuses an action that RequiresVersion:\n%s", err)
	}
}

func TestAnUndoPutsAStoresRecordBackUnlessItChangedSince(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}},
		versions:  map[string]string{"hanoi.png": "7"},
	}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutViewPage().
			RecordActions(action.NewRecordAction(feature{store}), action.NewEditAction()).EditHeaderActions())
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Client
	const list, page = "/admin/clippings", "/admin/clippings/hanoi.png"
	run := func() string {
		halogentest.CallAction(member.From(list).WithoutRedirects(), page, "feature", nil).AssertFound()
		if store.rows[0].Note != "Front page" {
			t.Fatalf("the action left the note %q", store.rows[0].Note)
		}

		return halogentest.UndoURL(t, member.Get(list).AssertOK())
	}

	undo := run()
	member.From(list).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	halogentest.AssertNotified(t, member.Get(list).AssertOK(), schema.StatusSuccess, "Change undone")
	if store.rows[0].Note != "Old Quarter" {
		t.Errorf("the undo left the note %q", store.rows[0].Note)
	}

	undo = run()
	store.save(clipping{Name: "hanoi.png", Note: "Cover story"})
	member.From(list).WithoutRedirects().PostJSON(undo, map[string]any{}).AssertFound()
	if store.rows[0].Note != "Cover story" {
		t.Errorf("the undo took back a later note: %q", store.rows[0].Note)
	}
}

// promote is Undoable and offers demote to undo it.
type promote struct{ feature }

func (p promote) Handle(ctx context.Context, c *clipping, user *staffer, input struct{}) (*action.Result, error) {
	result, err := p.feature.Handle(ctx, c, user, input)

	return result.Undo[demote](), err
}

type demote struct{ store editableClippings }

func (demote) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d
}

func (demote) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (demote) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return action.Success("Demoted."), nil
}

func TestARunsOwnUndoTakesThePlaceOfTheAutomaticOne(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}, versions: map[string]string{"hanoi.png": "7"}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutViewPage().
			RecordActions(action.NewRecordAction(promote{feature{store}}), action.NewRecordAction(demote{store})).EditHeaderActions())
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Client
	halogentest.CallAction(member.From("/admin/clippings").WithoutRedirects(), "/admin/clippings/hanoi.png", "promote", nil).AssertFound()
	page := member.Get("/admin/clippings").AssertOK()
	if undo := halogentest.ToastActionURL(t, page, "demote"); !strings.HasSuffix(undo, "/clippings/hanoi.png/actions/demote") {
		t.Errorf("the toast undoes the run at %q", undo)
	}
}

// relabelClipping takes the clipping from the key that its run was called with.
type relabelClipping struct{ store editableClippings }

func (relabelClipping) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d
}

func (relabelClipping) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (r relabelClipping) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	r.store.rows[0].Name = "saigon.png"

	return action.Success("Renamed.").Undo[demote](), nil
}

func TestARunWhoseRecordIsGoneSucceedsWithoutItsUndo(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{"hanoi.png": "7", "saigon.png": "1"}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutViewPage().
			RecordActions(action.NewRecordAction(relabelClipping{store}), action.NewRecordAction(demote{store})).EditHeaderActions())
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Client
	halogentest.CallAction(member.From("/admin/clippings").WithoutRedirects(), "/admin/clippings/hanoi.png", "relabel-clipping", nil).AssertFound()
	halogentest.AssertNotified(t, member.Get("/admin/clippings").AssertOK(), schema.StatusSuccess, "Renamed.")
}

type renote struct{ store editableClippings }

func (renote) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.RequiresVersion()
}

func (renote) Authorize(context.Context, *staffer, *clipping) error { return nil }

func (r renote) Handle(_ context.Context, c *clipping, _ *staffer, _ struct{}) error {
	for i := range r.store.rows {
		if r.store.rows[i].Name == c.Name {
			r.store.rows[i].Note = "Seen"
		}
	}

	return nil
}

func TestAStoreResourcesBulkActionRunsOnEachRecordAsTheListShowedIt(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png", Note: "Citadel"}}},
		versions:  map[string]string{"hanoi.png": "7:1024", "hue.png": "3:2048"},
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().
			RecordActions(action.NewEditAction(), action.NewRecordAction(star{})).EditHeaderActions().
			ToolbarActions(action.NewBulkAction(renote{store})))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings").AssertOK().AssertProp("resource.table.toolbarActions.0.name", "renote")
	editor.From("/admin/clippings").PostJSON("/admin/clippings/bulk-actions/renote", map[string]any{
		"keys":     []string{"hanoi.png", "hue.png", "halong.png"},
		"versions": map[string]string{"hanoi.png": versionTag(t, "hanoi.png", "7:1024"), "hue.png": versionTag(t, "hue.png", "2:2048")},
		"input":    map[string]any{},
	}).AssertOK()
	if store.rows[0].Note != "Seen" || store.rows[1].Note != "Citadel" {
		t.Errorf("the run noted %+v", store.rows)
	}
	store.rows[0].Note = "Old Quarter"
	editor.From("/admin/clippings").PostJSON("/admin/clippings/bulk-actions/renote", map[string]any{"all": true, "input": map[string]any{}}).AssertOK()
	if store.rows[0].Note != "Old Quarter" {
		t.Errorf("a run on every matching clipping noted %+v", store.rows)
	}

	stale := halogentest.CallActionAsShown(editor.From("/admin/clippings").Client, "/admin/clippings/hue.png", "star", schema.RecordVersion(versionTag(t, "hue.png", "2:2048")), nil).AssertOK()
	halogentest.AssertNotified(t, stale, schema.StatusDanger, "The clipping has changed. Reload and try again.")
	current := halogentest.CallActionAsShown(editor.From("/admin/clippings").Client, "/admin/clippings/hue.png", "star", schema.RecordVersion(versionTag(t, "hue.png", "3:2048")), nil).AssertOK()
	halogentest.AssertNotNotified(t, current)
}

func versionTag(t *testing.T, key, version string) string {
	t.Helper()
	tag, err := etag.Of(key, schema.StringVersion(version))
	if err != nil {
		t.Fatal(err)
	}

	return tag
}

type listedClippings struct{}

func (listedClippings) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (listedClippings) Records(context.Context, halogen.SourceQuery, *user) (halogen.SourcePage[clipping], error) {
	return halogen.SourcePage[clipping]{}, nil
}

func TestAStoreResourceSavesThroughItsStoreAndRefusesAStaleSave(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}, {Name: "hue.png", Note: "Citadel"}}},
		versions:  map[string]string{"hanoi.png": "7:1024", "hue.png": "3:2048"},
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).WithoutViewPage().WithoutCreatePage().
			RecordActions(action.NewEditAction()).EditHeaderActions())
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings").AssertOK().AssertProp("records.total", 2)
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().
		AssertProp("record.note", "Old Quarter").
		AssertProp("record.$version", versionTag(t, "hanoi.png", "7:1024"))
	editor.Get("/admin/clippings/hanoi.png").AssertNotFound()
	editor.Get("/admin/clippings/halong.png/edit").AssertNotFound()

	editor.From("/admin/clippings/hanoi.png/edit").WithHeader("If-Match", versionTag(t, "hanoi.png", "6:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm"}).
		AssertOK().
		AssertFlash("conflict.theirs.note", "Old Quarter").
		AssertFlash("conflict.version", versionTag(t, "hanoi.png", "7:1024"))
	if store.rows[0].Note != "Old Quarter" {
		t.Errorf("a stale save wrote %q", store.rows[0].Note)
	}
	editor.From("/admin/clippings/hanoi.png/edit").WithoutRedirects().WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm"}).
		AssertRedirectContains("/admin/clippings/hanoi.png/edit")
	if store.rows[0].Note != "Hoàn Kiếm" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
}

// The note keeps a tag that no form shows.
func TestAStoresConflictHoldsTheValuesAsTheEditPageShowsThem(t *testing.T) {
	const tag = "[archive] "
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: tag + "Old Quarter"}}},
		versions:  map[string]string{"hanoi.png": "7:1024"},
	}
	resource := clippingResource(store).WithoutViewPage().WithoutCreatePage().
		RecordActions(action.NewEditAction()).EditHeaderActions().
		RecordTitleFunc(func(_ context.Context, c *clipping) string { return "Clipping " + c.Name }).
		MutateBeforeFill(func(_ context.Context, data *form.FormData[clipping], c *clipping) error {
			data.Set(&data.Record().Note, strings.TrimPrefix(c.Note, tag))
			return nil
		}).
		MutateBeforeSave(func(_ context.Context, data *form.FormData[clipping], _ *clipping) error {
			note, _ := data.Get(&data.Record().Note)
			data.Set(&data.Record().Note, tag+note)
			return nil
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1}).From("/admin/clippings/hanoi.png/edit")

	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().
		AssertProp("record.note", "Old Quarter").
		AssertProp("record.$title", "Clipping hanoi.png")
	editor.WithHeader("If-Match", versionTag(t, "hanoi.png", "6:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm"}).
		AssertOK().
		AssertFlash("conflict.theirs.note", "Old Quarter")
	// The form takes their note for the one that the user didn't change, and sends it back.
	editor.WithoutRedirects().WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Old Quarter"}).AssertFound()
	if store.rows[0].Note != tag+"Old Quarter" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
}

type scan struct {
	Name string  `json:"name"`
	Path *string `json:"path"`
}

// Its scans stay in memory.
type scans struct{ rows *[]scan }

func (scans) Capabilities() halogen.SourceCapabilities {
	return halogen.SourceCapabilities{Sortable: []string{"name"}}
}

func (s scans) Records(context.Context, halogen.SourceQuery, *staffer) (halogen.SourcePage[scan], error) {
	return halogen.SourcePage[scan]{Rows: *s.rows, Total: new(len(*s.rows))}, nil
}

func (s scans) Find(_ context.Context, key string, _ *staffer) (*scan, error) {
	for i := range *s.rows {
		if (*s.rows)[i].Name == key {
			return &(*s.rows)[i], nil
		}
	}

	return nil, nil
}

func (s scans) Create(_ context.Context, data *form.FormData[scan], _ *staffer) (*scan, error) {
	created := scan{}
	created.Name, _ = data.Get(&data.Record().Name)
	created.Path, _ = data.Get(&data.Record().Path)
	*s.rows = append(*s.rows, created)

	return &created, nil
}

func (s scans) Update(ctx context.Context, key, _ string, data *form.FormData[scan], user *staffer) (halogen.Stored[scan], error) {
	found, err := s.Find(ctx, key, user)
	if found != nil {
		found.Path, _ = data.Get(&data.Record().Path)
	}

	return halogen.Stored[scan]{Record: found}, err
}

type sealing struct {
	Path string `json:"path"`
}

// It downloads a scan with the seal that its modal uploads.
type sealScan struct{}

func (sealScan) Definition(d *action.Definition[scan, sealing]) *action.Definition[scan, sealing] {
	return d.Downloads().Schema(func(in *sealing) []form.Component {
		return []form.Component{form.NewFileUpload(&in.Path).Disk("public").Directory("seals").Required()}
	})
}

func (sealScan) Authorize(context.Context, *staffer, *scan) error { return nil }

func (sealScan) Handle(_ context.Context, s *scan, _ *staffer, in sealing) (*action.Result, error) {
	return action.Download(s.Name+".txt", func(w io.Writer) error {
		_, err := io.WriteString(w, in.Path)
		return err
	}), nil
}

func TestAStoreTakesThePathsOfItsFormsUploadsNeverTheirTokens(t *testing.T) {
	var rows []scan
	renderer := halogentest.NewFixtureRenderer()
	allowed := func(context.Context, *staffer) error { return nil }
	all := func() auth.Ability[staffer] { return allowed }
	each := func(*scan) auth.Ability[staffer] { return allowed }
	panel := halogen.NewPanel("admin", all).Renderer(renderer).
		Resources(halogen.NewStoreResource(scans{&rows}, func(s *scan) *string { return &s.Name }).
			Policy(halogen.Policy[scan, staffer]{ViewAny: all, Create: all, Update: each, Delete: each}).
			WithoutViewPage().
			RecordActions(action.NewEditAction(), action.NewRecordAction(sealScan{})).
			EditHeaderActions().
			Form(func(s *scan) *form.Form {
				return form.New(form.NewTextInput(&s.Name).Required(), form.NewFileUpload(&s.Path).Disk("public").Directory("scans"))
			}).
			Table(func(s *scan) *table.Table { return table.New(table.NewTextColumn(&s.Name).Sortable()) }))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}, laraveltest.FakeDisk("local", "public"))
	editor := client.Client.NewBrowser().WithContext(func(ctx context.Context) context.Context { return auth.WithUser(ctx, &staffer{ID: 1}) }).
		WithHeader("Accept", "application/json")
	token := func(record string, action ...string) string {
		values := url.Values{"resource": {"scans"}, "field": {"path"}, "action": action}
		if record != "" {
			values.Set("record", record)
		}
		response := editor.Upload("/admin/uploads?"+values.Encode(), nil, webtest.FakeImage("file", "receipt.png", 16, 16)).AssertOK()
		var body struct {
			Token string `json:"token"`
		}
		if err := json.Unmarshal([]byte(response.Body), &body); err != nil || body.Token == "" {
			t.Fatalf("the upload answered %s", response.Body)
		}
		return body.Token
	}

	editor.Get("/admin/scans/create").AssertOK()
	created := token("")
	editor.WithoutRedirects().PostJSON("/admin/scans", map[string]any{"name": "receipt", "path": created}).AssertStatus(http.StatusFound)
	if len(rows) != 1 || rows[0].Path == nil || *rows[0].Path == created {
		t.Fatalf("the store created %+v from the upload %s", rows, created)
	}
	client.Disk("public").AssertExists(*rows[0].Path)

	first := *rows[0].Path
	replaced := token("receipt")
	editor.WithoutRedirects().WithHeader("If-Match", "*").PatchJSON("/admin/scans/receipt", map[string]any{"name": "receipt", "path": replaced}).AssertStatus(http.StatusFound)
	if rows[0].Path == nil || *rows[0].Path == replaced || *rows[0].Path == first {
		t.Fatalf("the store saved %v from the upload %s", rows[0].Path, replaced)
	}
	client.Disk("public").AssertExists(*rows[0].Path)
	client.Disk("public").AssertMissing(first)

	// A download's link runs the action in a request of its own.
	link := editor.WithoutRedirects().PostJSON("/admin/scans/receipt/actions/seal-scan", map[string]any{"path": token("receipt", "seal-scan")}).
		AssertStatus(http.StatusFound).
		Header.Get("Location")
	sealed := editor.Get(link).AssertOK().AssertDownload("receipt.txt")
	if !strings.HasPrefix(sealed.Body, "seals/") {
		t.Fatalf("the download was sealed with %q", sealed.Body)
	}
	client.Disk("public").AssertExists(sealed.Body)
}

func TestAStoreResourcesRecordsCarryTheirTitleAndTheirPagesTheirHeadings(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}},
		versions:  map[string]string{"hanoi.png": "7:1024"},
	}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordTitleFunc(func(_ context.Context, c *clipping) string { return "Clipping " + c.Name + " of " + c.Note }).
			PageHeadingFunc(func(context.Context, halogen.RecordLessPage, *staffer) (schema.PageHeading, error) {
				return schema.PageHeading{Subheading: new("The press cuttings")}, nil
			}).
			RecordHeadingFunc(func(_ context.Context, operation schema.Operation, _ *staffer, c *clipping) (schema.PageHeading, error) {
				if operation == schema.OperationView {
					return schema.PageHeading{Subheading: new("Seen in " + c.Note), Breadcrumb: new("Seen")}, nil
				}
				return schema.PageHeading{}, nil
			}))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	editor.Get("/admin/clippings").AssertOK().
		AssertProp("records.data.0.$title", "Clipping hanoi.png of Old Quarter").
		AssertProp("heading.subheading", "The press cuttings")
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().
		AssertProp("record.$title", "Clipping hanoi.png of Old Quarter").
		AssertPropMissing("heading")
	editor.Get("/admin/clippings/hanoi.png").AssertOK().
		AssertProp("record.$title", "Clipping hanoi.png of Old Quarter").
		AssertProp("heading.subheading", "Seen in Old Quarter").
		AssertProp("heading.breadcrumb", "Seen")
}

// The columns that the list sorts by, above the list.
type clippingOrder struct{}

func (clippingOrder) Content(_ context.Context, c *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	query, ok := c.TableQuery()
	if !ok {
		return widgets.NewStatsOverview(), nil
	}

	return widgets.NewStatsOverview(widgets.NewStat("Sorted by", len(query.Sort))), nil
}

func TestAWidgetAboveAStoresListReadsTheListsQuery(t *testing.T) {
	store := clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutEditPage().WithoutViewPage().RecordActions().
			HeaderWidgets(widgets.New(clippingOrder{})))
	editor := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	sorted := halogentest.StatsOverviewData[clippingOrder](t, editor.Get("/admin/clippings?sort=-name").AssertOK())
	if len(sorted.Stats) != 1 || sorted.Stats[0].Label != "Sorted by" || fmt.Sprint(sorted.Stats[0].Value) != "1" {
		t.Errorf("the widget above the list has %+v", sorted.Stats)
	}
}

// The first of the clippings by name, on the panel's home.
type latestClippings struct{}

func (latestClippings) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.TableWidget[clipping], error) {
	return widgets.NewTableWidget[clipping]().
		Columns(func(c *clipping) []any { return []any{&c.Name} }).
		DefaultSort(func(c *clipping) *string { return &c.Name }, table.SortDirectionDesc).
		RecordActions().
		Limit(1), nil
}

func TestATableWidgetShowsAStoresRecords(t *testing.T) {
	store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png"}}}, versions: map[string]string{"hanoi.png": "7"}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions()).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("").Title("Home").Widgets(widgets.New(latestClippings{})))
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	data := member.Get("/admin").AssertOK().ReloadOnly("widget:latest-clippings").Prop[schema.TableWidgetData]("widget:latest-clippings")
	if rows := data.Records.Paginator; rows == nil || rows.PerPage != 1 || len(rows.Data) != 1 || string(rows.Data[0]["name"]) != `"hanoi.png"` {
		t.Errorf("the widget has the records %+v", data.Records)
	}
	if len(data.Query.Sort) != 1 || data.Query.Sort[0].Name != "name" {
		t.Errorf("the widget sorts by %+v", data.Query.Sort)
	}
	if _, ok := data.RecordActions["hanoi.png"]["edit"]; !ok {
		t.Errorf("the row offers the actions %+v, not the edit", data.RecordActions)
	}
	if data.RecordURLs != nil {
		t.Errorf("the rows, which lead to their records' pages, carry the URLs %v", data.RecordURLs)
	}
}

func TestTheRowsOfAWidgetLeadWhereTheTablesRecordURLSays(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png"}, {Name: "draft.png"}}}}
	clippings := clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions().
		Table(func(c *clipping) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Sortable()).RecordURLFunc(func(_ context.Context, c *clipping) (string, error) {
				if c.Name == "draft.png" {
					return "", nil
				}

				return "https://example.com/" + c.Name, nil
			})
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).Resources(clippings).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("").Title("Home").Widgets(widgets.New(everyClipping{}), widgets.New(scopedClippings{})))
	home := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Get("/admin").AssertOK()

	urls := home.ReloadOnly("widget:every-clipping").Prop[schema.TableWidgetData]("widget:every-clipping").RecordURLs
	if to := urls["hanoi.png"]; to == nil || *to != "https://example.com/hanoi.png" {
		t.Errorf("the row leads to %v", to)
	}
	if to, ok := urls["draft.png"]; !ok || to != nil {
		t.Errorf("a row without an address leads to %v", to)
	}
	home.ReloadOnly("widget:scoped-clippings").AssertOK().AssertProp("widget:scoped-clippings", map[string]any{
		"widgetError": "halogen: the TableWidget of clippings has a Scope, which narrows a model's query, and a store reads its records: remove it, and narrow them with a Filter of the table",
	})
}

func TestAWidgetsRowsLeadToTheViewPageOfASimpleResourceWithoutAnEditModal(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png"}}}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).Simple().WithoutCreatePage().WithoutEditPage().RecordActions()).
		Dashboards(halogen.For[staffer]().NewDashboard[struct{}]("").Title("Home").Widgets(widgets.New(everyClipping{})))
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	urls := member.Get("/admin").AssertOK().ReloadOnly("widget:every-clipping").Prop[schema.TableWidgetData]("widget:every-clipping").RecordURLs
	if to := urls["hanoi.png"]; to == nil || !strings.HasSuffix(*to, "/admin/clippings/hanoi.png") {
		t.Errorf("the row leads to %v", to)
	}
}

func TestAnEntryShowsTheMarkdownOfAFieldBesideItAsHTML(t *testing.T) {
	const stored, rendered = "Old *Quarter*", "Old <em>Quarter</em>"
	fields := func(c *clipping, hidden ...schema.Operation) *form.Form {
		return form.New(form.NewMarkdownEditor(&c.Note).HiddenOn(hidden...), infolist.NewTextEntry(&c.Note).Markdown())
	}
	serve := func(simple bool, hidden ...schema.Operation) *webtest.Client {
		store := editableClippings{clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: stored}}}, versions: map[string]string{}}
		resource := clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).
			Form(func(c *clipping) *form.Form { return fields(c, hidden...) })
		if simple {
			resource.Simple()
		} else {
			resource.EditHeaderActions().ViewHeaderActions()
		}
		page := halogen.NewPage[clipping]("Note", staffersOnly).
			Form(func(c *clipping) *form.Form { return fields(c, hidden...) }).
			MountFunc(func(context.Context, *staffer) (*clipping, error) { return &clipping{Note: stored}, nil }).
			SubmitFunc(func(context.Context, *staffer, clipping) (*halogen.Notification, error) { return nil, nil })
		panel := halogen.NewPanel("admin", staffersOnly).Renderer(halogentest.NewFixtureRenderer()).Resources(resource).Pages(page)

		return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1}).Client
	}

	shows, hides := serve(false), serve(false, schema.OperationEdit)
	for _, url := range []string{"/admin/clippings/hanoi.png/edit", "/admin/note"} {
		shows.Get(url).AssertOK().AssertProp("record.note", stored).AssertProp("record.$html", map[string]string{"note": rendered})
		hides.Get(url).AssertOK().AssertProp("record.note", rendered).AssertPropMissing("record.$html")
	}
	shows.GetJSON("/admin/clippings/hanoi.png/record-view").AssertOK().AssertJSONPath("record.note", rendered)
	serve(true).Get("/admin/clippings?edit=hanoi.png").AssertOK().AssertProp("recordModal.record.note", stored).AssertProp("recordModal.record.$html.note", rendered)
	serve(true, schema.OperationEdit).Get("/admin/clippings?edit=hanoi.png").AssertOK().AssertProp("recordModal.record.note", rendered)
}

func TestAViewPageOfEntriesKeepsTheTitleOfItsRecord(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions().
			RecordTitleFunc(func(_ context.Context, c *clipping) string { return "Clipping of " + c.Note }).
			Infolist(func(c *clipping) *infolist.Infolist { return infolist.New(infolist.NewTextEntry(&c.Name)) }))
	member := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}}).ActingAs(&staffer{ID: 1})

	member.Get("/admin/clippings/hanoi.png").AssertOK().AssertProp("record.$title", "Clipping of Old Quarter")
	member.GetJSON("/admin/clippings/hanoi.png/record-view").AssertOK().AssertJSONPath("record.$title", "Clipping of Old Quarter")
}

type everyClipping struct{}

func (everyClipping) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.TableWidget[clipping], error) {
	return widgets.NewTableWidget[clipping](), nil
}

// A scope narrows a model's query, which a store doesn't have.
type scopedClippings struct{}

func (scopedClippings) Content(context.Context, *widgets.Context[staffer, struct{}]) (*widgets.TableWidget[clipping], error) {
	return widgets.NewTableWidget[clipping]().Scope(func(query *model.Builder[clipping]) *model.Builder[clipping] { return query }), nil
}

type clippingNote struct {
	Note string `json:"note"`
}

func TestARecordPageOpensToItsAbilityAndKeepsToItsRecordsVersion(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}},
		versions:  map[string]string{"hanoi.png": "7:1024"},
	}
	note := halogen.For[staffer]().NewRecordPage[clippingNote, clipping]("Note").
		Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*clippingNote, error) {
			return &clippingNote{Note: c.Note}, nil
		}).
		SubmitFunc(func(_ context.Context, _ *staffer, c *clipping, data clippingNote) (*halogen.Notification, error) {
			store.rows[0].Note = data.Note
			store.versions[c.Name] = "8:1024"
			return nil, nil
		}).
		VisibleFor(func(*clipping) auth.Ability[staffer] {
			return func(_ context.Context, s *staffer) error { return auth.Allow(s.ID == 1) }
		}).
		HeadingFunc(func(_ context.Context, _ *staffer, c *clipping, data *clippingNote) string {
			return "Note on " + c.Name + ": " + data.Note
		})
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(halogen.For[staffer]().NewSubNavigation[clipping]().View().Edit().Page(note)))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})
	const page = "/admin/clippings/hanoi.png/note"

	editor.Get(page).AssertOK().
		AssertProp("page.title", "Note on hanoi.png: Old Quarter").
		AssertProp("record.$version", versionTag(t, "hanoi.png", "7:1024")).
		AssertProp("subNavigation.2.url", page)
	reader := client.ActingAs(&staffer{ID: 2})
	reader.Get(page).AssertForbidden()
	if items := reader.Get("/admin/clippings/hanoi.png").AssertOK().Prop[[]schema.SubNavigationItem]("subNavigation"); len(items) != 2 {
		t.Errorf("a staffer whom the page denies sees %+v", items)
	}

	editor.From(page).WithHeader("If-Match", versionTag(t, "hanoi.png", "6:1024")).PatchJSON(page, map[string]any{"note": "Hoàn Kiếm"}).
		AssertOK().
		AssertFlash("conflict.theirs.note", "Old Quarter").
		AssertFlash("conflict.version", versionTag(t, "hanoi.png", "7:1024"))
	if store.rows[0].Note != "Old Quarter" {
		t.Errorf("a stale save wrote %q", store.rows[0].Note)
	}
	editor.From(page).WithoutRedirects().WithHeader("If-Match", versionTag(t, "hanoi.png", "7:1024")).PatchJSON(page, map[string]any{"note": "Hoàn Kiếm"}).AssertRedirectContains(page)
	if store.rows[0].Note != "Hoàn Kiếm" {
		t.Errorf("the save wrote %q", store.rows[0].Note)
	}
}

func TestARecordsOwnPageAndItsFilesNeedItsViewAbilityAndNoViewPage(t *testing.T) {
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png"}, {Name: "hue.png"}}},
		versions:  map[string]string{"hanoi.png": "7:1024", "hue.png": "3:512"},
	}
	policy := clippingPolicy()
	policy.View = func(c *clipping) auth.Ability[staffer] {
		return func(context.Context, *staffer) error { return auth.Allow(c.Name == "hanoi.png") }
	}
	policy.Update = func(*clipping) auth.Ability[staffer] {
		return func(_ context.Context, s *staffer) error { return auth.Allow(s.ID == 1) }
	}
	note := halogen.For[staffer]().NewRecordPage[clippingNote, clipping]("Note").
		Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*clippingNote, error) {
			return &clippingNote{Note: c.Note}, nil
		})
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).
		Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).Policy(policy).WithoutCreatePage().WithoutViewPage().
			RecordTitleAttribute(func(c *clipping) *string { return &c.Name }).
			Table(func(c *clipping) *table.Table {
				return table.New(table.NewTextColumn(&c.Name), table.NewImageColumn(&c.Note).Disk("local").Decorative())
			}).
			RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(halogen.For[staffer]().NewSubNavigation[clipping]().Edit().Page(note)))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	reader, editor := client.ActingAs(&staffer{ID: 2}).Client, client.ActingAs(&staffer{ID: 1}).Client

	page := reader.Get("/admin/clippings/hanoi.png/note").AssertOK()
	crumbs := page.Prop[[]schema.Breadcrumb]("breadcrumbs")
	if at := slices.IndexFunc(crumbs, func(crumb schema.Breadcrumb) bool { return crumb.Title == "hanoi.png" }); at < 0 || crumbs[at].URL != nil {
		t.Errorf("the page's breadcrumbs are %+v, want hanoi.png's without a link", crumbs)
	}
	reader.Get("/admin/clippings/hue.png/note").AssertForbidden()

	editor.Get("/admin/clippings/hanoi.png").AssertNotFound()
	editor.GetJSON("/admin/clippings/hanoi.png/record-view").AssertNotFound()
	editor.Get("/admin/clippings/hanoi.png/edit").AssertOK().AssertProp("canView", false)
	list := editor.Get("/admin/clippings").AssertOK()
	if can := list.Prop[schema.RecordAbilities]("can")["hanoi.png"]; slices.Contains(can, schema.RecordAbilityView) || !slices.Contains(can, schema.RecordAbilityUpdate) {
		t.Errorf("the list lets its editor %v hanoi.png, which has an edit page and no View page", can)
	}
	// A private image is withheld as null from who may not read its record, where a missing one stays as it is stored.
	for at, want := range []any{"", nil} {
		if got := list.Prop[[]map[string]any]("records.data")[at]["note"]; got != want {
			t.Errorf("row %d's image reads %v, want %v", at, got, want)
		}
	}
}

// A store that lists and finds, and changes none.
type foundClippings struct{ clippings }

func (c foundClippings) Find(_ context.Context, key string, _ *staffer) (*clipping, error) {
	for _, row := range c.rows {
		if row.Name == key {
			return &row, nil
		}
	}

	return nil, nil
}

func TestAStoreResourceWithoutAnEditPageShowsItsRecordsAlone(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).
		Resources(clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions(action.NewViewAction()))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	list := editor.Get("/admin/clippings").AssertOK().AssertProp("resource.table.recordActions.0.name", "view")
	if urls := list.Prop[schema.RecordURLs]("recordUrls"); urls["hanoi.png"] == nil || !strings.HasSuffix(*urls["hanoi.png"], "/admin/clippings/hanoi.png") {
		t.Errorf("the row leads to %v, not its View page", urls)
	}
	view := editor.Get("/admin/clippings/hanoi.png").AssertOK()
	if actions := view.Prop[[]schema.ActionItem]("headerActions"); len(actions) != 0 {
		t.Errorf("the View page offers %+v", actions)
	}
	editor.Get("/admin/clippings/hanoi.png/edit").AssertNotFound()
	editor.WithHeader("If-Match", "*").PatchJSON("/admin/clippings/hanoi.png", map[string]any{"note": "Hoàn Kiếm"}).AssertNotFound()

	err := hooks(clippingResource(store).WithoutCreatePage().WithoutEditPage().RecordActions(action.NewEditAction())).Boot()
	if want := "its record actions hold EditAction, which opens the edit page that WithoutEditPage leaves out: remove the action, or WithoutEditPage"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
	err = hooks(clippingResource(store).WithoutCreatePage().WithoutViewPage().RecordActions(action.NewViewAction())).Boot()
	if want := "its record actions hold ViewAction, which opens the View page that WithoutViewPage leaves out: remove the action, or WithoutViewPage"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("the boot error doesn't say %q:\n%v", want, err)
	}
}

func TestAGuestSeesTheFormReadOnlyOfAResourceWithoutAnInfolist(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	guests := func() auth.GuestAbility[staffer] {
		return func(_ context.Context, s *staffer) error { return auth.Allow(s == nil) }
	}
	denied := func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return auth.Deny("") } }
	resource := halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
		Policy(halogen.Policy[clipping, staffer]{
			GuestViewAny: guests,
			GuestView:    func(*clipping) auth.GuestAbility[staffer] { return guests() },
			ViewAny:      denied, Create: denied,
			Update: func(*clipping) auth.Ability[staffer] { return denied() }, Delete: func(*clipping) auth.Ability[staffer] { return denied() },
		}).
		WithoutCreatePage().WithoutEditPage().RecordActions().
		Form(func(c *clipping) *form.Form { return form.New(form.NewTextInput(&c.Note)) }).
		Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("public", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(renderer).GuestAccess().Resources(resource)
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})

	page := client.NewBrowser().Get("/public/clippings/hanoi.png").AssertOK().
		AssertProp("auth.user", nil).
		AssertProp("record.note", "Old Quarter").
		AssertProp("resource.form.components.0.name", "note").
		AssertProp("headerActions", []any{})
	if actions := page.Prop[[]any]("resource.table.recordActions"); len(actions) != 0 {
		t.Errorf("a guest's View page offers %v", actions)
	}
}

// A store resource is a resource that a panel lists.
var _ halogen.PanelResource[staffer] = (*halogen.StoreResource[clipping, staffer])(nil)

func TestAStoreResourcesPolicyNeedsTheAbilitiesOfItsPagesAndActionsAlone(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png"}}}}
	allowed := func(context.Context, *staffer) error { return nil }
	all := func() auth.Ability[staffer] { return allowed }
	each := func(*clipping) auth.Ability[staffer] { return allowed }
	listing := func(policy halogen.Policy[clipping, staffer]) *halogen.StoreResource[clipping, staffer] {
		return halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
			Policy(policy).
			WithoutCreatePage().WithoutEditPage().
			Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })
	}

	// A list of records that opens on their View page needs View, and no
	// ability of a page it doesn't have.
	if err := hooks(listing(halogen.Policy[clipping, staffer]{ViewAny: all, View: each}).RecordActions(action.NewViewAction())).Boot(); err != nil {
		t.Errorf("a store resource without a create or an edit page refuses a policy without Create and Update: %v", err)
	}
	err := hooks(listing(halogen.Policy[clipping, staffer]{ViewAny: all}).RecordActions(action.NewDeleteAction())).Boot()
	if want := "its policy leaves out Update and Delete"; err == nil || !strings.Contains(err.Error(), want) {
		t.Errorf("a View page without View and a Delete action without Delete boot: %v", err)
	}
}

func TestAViewOnlyStoreResourceOffersNothingThatItsPolicyLeavesOut(t *testing.T) {
	store := foundClippings{clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}}}
	var ran []string
	renderer := halogentest.NewFixtureRenderer()
	panel := halogen.NewPanel("admin", viewClippings).Renderer(renderer).
		Resources(halogen.NewStoreResource(store, func(c *clipping) *string { return &c.Name }).
			Policy(halogen.Policy[clipping, staffer]{ViewAny: viewClippings, View: viewClipping}).
			WithoutCreatePage().WithoutEditPage().
			RecordActions(action.NewViewAction()).
			Table(func(c *clipping) *table.Table { return table.New(table.NewTextColumn(&c.Name).Sortable()) })).
		ResourcesFunc(func(_ halogen.PanelResource[staffer], additions *halogen.ResourceAdditions[staffer]) *halogen.ResourceAdditions[staffer] {
			return additions.
				AddRecordAction(action.NewPanelRecordAction[staffer](pinClipping{&ran})).
				AddBulkAction(action.NewPanelBulkAction[staffer](archiveClipping{&ran}))
		})
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor := client.ActingAs(&staffer{ID: 1})

	page := editor.Get("/admin/clippings").AssertOK()
	if can := page.Prop[schema.RecordAbilities]("can"); !slices.Equal(can["hanoi.png"], []schema.RecordAbility{schema.RecordAbilityView}) {
		t.Errorf("the list offers %v on hanoi.png, not view alone", can["hanoi.png"])
	}
	// The panel's actions need Update, which the policy leaves out.
	if _, ok := page.Prop[map[string]map[string]any]("recordActions")["hanoi.png"]["pin"]; ok {
		t.Error("hanoi.png's row offers the panel's pin action")
	}
	if bulk := page.Prop[schema.BulkActionNames]("bulkActions"); slices.Contains(bulk["hanoi.png"], "archive") {
		t.Errorf("hanoi.png's bulk actions are %v", bulk["hanoi.png"])
	}
	halogentest.CallAction(editor.Client, "/admin/clippings/hanoi.png", "pin", nil).AssertNotFound()
	halogentest.CallBulkAction(editor.Client, "/admin/clippings", "archive", []any{"hanoi.png"}, nil).AssertOK()
	if len(ran) != 0 {
		t.Errorf("the panel's actions ran %v", ran)
	}

	var listed []string
	for _, ability := range panel.Abilities(t.Context()) {
		if ability.Subject == halogen.AbilitySubjectResource && ability.Slug == "clippings" {
			listed = append(listed, ability.Name)
		}
	}
	if want := []string{"ClippingPolicy::view_any", "ClippingPolicy::view"}; !slices.Equal(listed, want) {
		t.Errorf("the inventory lists %v, want %v", listed, want)
	}
	list := halogen.PanelAbility{Subject: halogen.AbilitySubjectResource, Slug: "clippings", PolicyAbility: halogen.PolicyAbility{Name: "ClippingPolicy::view_any"}}
	if allows, err := panel.Allows(t.Context(), &staffer{ID: 1}, list); err != nil || allows == nil || !*allows {
		t.Errorf("Allows answers %v, %v for the list", allows, err)
	}
}

func viewClippings() auth.Ability[staffer] {
	return func(context.Context, *staffer) error { return nil }
}

func viewClipping(*clipping) auth.Ability[staffer] { return viewClippings() }

type sendClipping struct{}

func (sendClipping) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Label("Send")
}

func (sendClipping) Authorize(_ context.Context, s *staffer, _ *clipping) error {
	return auth.Allow(s.ID == 1)
}

func (sendClipping) Handle(context.Context, *clipping, *staffer, struct{}) (*action.Result, error) {
	return action.Success("Sent"), nil
}

type resendClipping struct{ sendClipping }

func (resendClipping) Definition(d *action.Definition[clipping, struct{}]) *action.Definition[clipping, struct{}] {
	return d.Name("send-clipping")
}

type clippingKey struct{}

func (clippingKey) Content(_ context.Context, c *widgets.Context[staffer, struct{}]) (*widgets.StatsOverview, error) {
	page, _ := c.Page()

	return widgets.NewStatsOverview(widgets.NewStat(string(page), c.RecordKey())), nil
}

func TestARecordPagesHeaderRunsTheRecordsActions(t *testing.T) {
	panels := halogen.For[staffer]()
	store := editableClippings{
		clippings: clippings{rows: []clipping{{Name: "hanoi.png", Note: "Old Quarter"}}},
		versions:  map[string]string{"hanoi.png": "7:1024"},
	}
	note := panels.NewRecordPage[clippingNote, clipping]("Note").
		Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
		MountFunc(func(_ context.Context, _ *staffer, c *clipping) (*clippingNote, error) {
			return &clippingNote{Note: c.Note}, nil
		}).
		SubheadingFunc(func(_ context.Context, s *staffer, c *clipping, data *clippingNote) string {
			if s.ID == 2 {
				return ""
			}
			return c.Name + ": " + data.Note
		}).
		HeaderActions(action.NewEditAction(), action.NewActionGroup(
			action.NewRecordAction(sendClipping{}),
			action.NewURLAction[clipping]("Open").URLFunc(func(_ context.Context, c *clipping) (string, error) { return "https://example.com/" + c.Name, nil }),
		)).
		HeaderWidgets(widgets.New(clippingKey{}))
	panel := halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).
		Resources(clippingResource(store).WithoutCreatePage().RecordActions(action.NewEditAction()).EditHeaderActions().
			RecordSubNavigation(panels.NewSubNavigation[clipping]().View().Edit().Page(note)))
	client := laraveltest.New(t, laravel.Options{Packages: []laravel.Package{panel}})
	editor, reader := client.ActingAs(&staffer{ID: 1}), client.ActingAs(&staffer{ID: 2})
	const page = "/admin/clippings/hanoi.png/note"

	opened := editor.Get(page).AssertOK().
		AssertProp("page.subheading", "hanoi.png: Old Quarter").
		AssertProp("page.headerActions.1.group.0.name", "send-clipping").
		AssertProp("actionStates.edit.url", "/admin/clippings/hanoi.png/edit").
		AssertProp("actionStates.open.url", "https://example.com/hanoi.png").
		AssertProp("actionRecord.resource", "clippings").
		AssertProp("actionRecord.key", "hanoi.png").
		AssertProp("actionRecord.title", "hanoi.png").
		AssertProp("actionRecord.modelLabel", "clipping").
		AssertProp("headerWidgets.0.name", "clipping-key")
	if data := halogentest.StatsOverviewData[clippingKey](t, opened); len(data.Stats) != 1 || data.Stats[0].Label != "view" || fmt.Sprint(data.Stats[0].Value) != "hanoi.png" {
		t.Errorf("the widget above the page has %+v", data.Stats)
	}
	shown := reader.Get(page).AssertOK().AssertPropMissing("page.subheading")
	if states := shown.Prop[map[string]schema.RecordActionState]("actionStates"); len(states) != 2 {
		t.Errorf("a staffer whom the action denies sees %+v", states)
	}

	const run = "/admin/clippings/hanoi.png/actions/send-clipping"
	halogentest.AssertNotified(t, editor.From(page).PostJSON(run, map[string]any{}).AssertOK(), schema.StatusSuccess, "Sent")
	reader.From(page).PostJSON(run, map[string]any{}).AssertForbidden()
	editor.From(page).PostJSON("/admin/clippings/saigon.png/actions/send-clipping", map[string]any{}).AssertNotFound()
	editor.From(page).PostJSON("/admin/clippings/hanoi.png/actions/open", map[string]any{}).AssertNotFound()
}

func TestARecordPagesHeaderRefusesWhatItsRecordCantRun(t *testing.T) {
	panels := halogen.For[staffer]()
	page := func(title string, items ...action.Item) *halogen.RecordPage[clippingNote, clipping, staffer] {
		return panels.NewRecordPage[clippingNote, clipping](title).
			Form(func(n *clippingNote) *form.Form { return form.New(form.NewTextInput(&n.Note)) }).
			HeaderActions(items...)
	}
	resource := clippingResource(editableClippings{versions: map[string]string{}}).
		WithoutCreatePage().RecordActions(action.NewRecordAction(sendClipping{})).EditHeaderActions().
		RecordSubNavigation(panels.NewSubNavigation[clipping]().
			Page(page("Resend", action.NewRecordAction(resendClipping{}))).
			Page(page("Twice", action.NewRecordAction(sendClipping{}), action.NewRecordAction(sendClipping{}))).
			Page(page("Export", action.NewExportAction())))
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{
		halogen.NewPanel("admin", func() auth.Ability[staffer] { return func(context.Context, *staffer) error { return nil } }).Renderer(halogentest.NewFixtureRenderer()).Resources(resource),
	}})
	if err == nil {
		t.Fatal("the application started")
	}
	for _, want := range []string{
		"two of its actions are named send-clipping, and a record page's or a relation manager's header holds one of them, which its URL can't tell from the other: give one of them another name",
		"its twice page's header actions hold the send-clipping action twice: show it once",
		"its export page's header actions hold the export action, which opens a dialog of the list: show it in IndexHeaderActions or ToolbarActions",
	} {
		if !strings.Contains(err.Error(), want) {
			t.Errorf("the boot error doesn't say %q:\n%v", want, err)
		}
	}
}
