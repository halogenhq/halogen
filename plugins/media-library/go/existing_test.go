package medialibrary_test

import (
	"context"
	"net/url"
	"reflect"
	"slices"
	"strings"
	"testing"

	"github.com/google/uuid"
	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// A field with ExistingMedia: it offers the files that the collection takes
// to whoever may open the Media page, and a save copies the chosen ones.

const gone = "The file is gone, or isn't one that you may choose."

func addPhoto(t *testing.T, client *laraveltest.Client, m meetup, name string) spatie.Media {
	t.Helper()

	return addMedia(t, client, m, "photos", name+".png", string(webtest.FakeImage("file", name+".png", 32, 24).Content))
}

func addMedia(t *testing.T, client *laraveltest.Client, m meetup, collection, name, content string) spatie.Media {
	t.Helper()
	ctx := client.Context()
	owner, err := spatie.OwnerOf(&m)
	if err != nil {
		t.Fatal(err)
	}
	added, err := spatie.From(ctx).AddMediaFromString(owner, content).UsingFileName(name).ToMediaCollection(ctx, collection)
	if err != nil {
		t.Fatal(err)
	}

	return added
}

// copyOf returns the item that copies m's file.
func copyOf(m spatie.Media, name string) map[string]any {
	return map[string]any{"existing": m.UUID, "name": name}
}

func found(b *webtest.Client, field, search string) []schema.SelectOption {
	return b.GetJSON("/admin/meetups/fields/" + field + "/options?search=" + url.QueryEscape(search)).AssertOK().JSON[[]schema.SelectOption]()
}

func labels(options []schema.SelectOption) []string {
	names := make([]string, len(options))
	for at, option := range options {
		names[at] = option.Label
	}

	return names
}

func save(b *webtest.Client, m meetup, photos ...any) *webtest.Response {
	return writer(b).WithHeader("If-Match", "*").PatchJSON(record(m), map[string]any{"title": m.Title, "photos": photos})
}

func names(t *testing.T, client *laraveltest.Client, m meetup) []string {
	t.Helper()
	names := []string{}
	for _, photo := range media(t, client, m, "photos") {
		names = append(names, photo.Name)
	}

	return names
}

func TestTheFieldOffersTheFilesThatTheCollectionTakes(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	harbour := newMeetup(t, client, "Harbour night")
	boat, pier := addPhoto(t, client, harbour, "Boat"), addPhoto(t, client, harbour, "Pier")
	addMedia(t, client, harbour, "scans", "notes.txt", "plain text")
	large := addPhoto(t, client, harbour, "Large")
	large.Size = 65 * 1024
	if err := spatie.From(client.Context()).Save(client.Context(), &large); err != nil {
		t.Fatal(err)
	}

	page := editor.Get("/admin/meetups/create").AssertOK()
	form := halogentest.ReadFormPage(t, page)
	for field, want := range map[string]bool{"photos": true, "scans": false} {
		if got := form.Field(field)["props"].(map[string]any)["existing"]; got != want {
			t.Errorf("the props of %s say %v", field, got)
		}
	}
	options := found(editor, "photos", "")
	if got := labels(options); !slices.Equal(got, []string{"Pier", "Boat"}) {
		t.Fatalf("the field offers %v", got)
	}
	if got := options[1]; got.Value != boat.UUID || got.Description == nil || *got.Description != "Boat.png" || got.Image == nil || !strings.HasSuffix(*got.Image, "-thumb.jpg") {
		t.Errorf("the boat shows as %+v", got)
	}
	if got := labels(found(editor, "photos", "BOA")); !slices.Equal(got, []string{"Boat"}) {
		t.Errorf("BOA finds %v", got)
	}
	if got := labels(found(editor, "photos", "pier.p")); !slices.Equal(got, []string{"Pier"}) {
		t.Errorf("a file's name finds %v", got)
	}
	if got := found(editor, "photos", "%"); len(got) != 0 {
		t.Errorf("%% finds %v", got)
	}
	named := editor.GetJSON("/admin/meetups/fields/photos/options?" + url.Values{"values[]": {pier.UUID, large.UUID, "boat"}}.Encode()).AssertOK().JSON[[]schema.SelectOption]()
	if got := labels(named); !slices.Equal(got, []string{"Pier"}) {
		t.Errorf("the chosen files are named %v", got)
	}
	if got := found(editor, "scans", ""); len(got) != 0 {
		t.Errorf("a field without ExistingMedia offers %v", got)
	}
}

func TestTheNewestFilesComeFirst(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	boat := addPhoto(t, client, newMeetup(t, client, "Harbour night"), "Boat")
	for range 60 {
		again := boat
		again.ID, again.UUID, again.Name = 0, uuid.NewString(), "Boat again"
		if err := model.Create(client.Context(), &again); err != nil {
			t.Fatal(err)
		}
	}
	// One more than the window shows.
	if got := labels(found(browser(client, &ada), "photos", "")); len(got) != 51 || slices.Contains(got, "Boat") {
		t.Errorf("the field offers %d files: %v", len(got), got)
	}
}

func TestWhoMayNotOpenTheMediaPageChoosesNone(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	harbour, pier := newMeetup(t, client, "Harbour night"), newMeetup(t, client, "Pier day")
	boat := addPhoto(t, client, harbour, "Boat")
	editor := browser(client, &dan)
	page := halogentest.ReadFormPage(t, editor.Get(record(pier)+"/edit").AssertOK())
	if got := page.Field("photos")["props"].(map[string]any)["existing"]; got != false {
		t.Errorf("the field says %v", got)
	}
	if got := found(editor, "photos", ""); len(got) != 0 {
		t.Errorf("Dan chooses among %v", got)
	}
	save(editor, pier, copyOf(boat, "Boat")).AssertUnprocessable().AssertInvalidMessage("photos.0", gone)
	if got := names(t, client, pier); len(got) != 0 {
		t.Errorf("Dan copied %v", got)
	}
}

func TestAPanelWithoutTheMediaPageKeepsTheFieldAlone(t *testing.T) {
	client := newApp(t, medialibrary.New[user]().WithoutMediaPage())
	harbour := newMeetup(t, client, "Harbour night")
	addPhoto(t, client, harbour, "Boat")
	editor := browser(client, &ada)
	editor.Get("/admin/media-library").AssertNotFound()
	page := halogentest.ReadFormPage(t, editor.Get(record(harbour)+"/edit").AssertOK())
	if got := page.Field("photos")["props"].(map[string]any)["existing"]; got != false {
		t.Errorf("the field says %v", got)
	}
	if got := found(editor, "photos", ""); len(got) != 0 {
		t.Errorf("Ada chooses among %v", got)
	}
}

func TestAPanelsGrantAnswersWhoChooses(t *testing.T) {
	granted := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages[len(options.Packages)-1] = panel(medialibrary.New[user]()).
			AuthorizeFunc(func(_ context.Context, u *user, ability halogen.PolicyAbility) (*bool, error) {
				if ability.Name != "MediaPolicy::view_any" {
					return nil, nil
				}
				return new(u.ID == dan.ID), nil
			})
	})
	client := newApp(t, medialibrary.New[user](), granted)
	addPhoto(t, client, newMeetup(t, client, "Harbour night"), "Boat")
	if got := labels(found(browser(client, &dan), "photos", "")); !slices.Equal(got, []string{"Boat"}) {
		t.Errorf("whom the panel grants the Media page chooses among %v", got)
	}
	if got := found(browser(client, &ada), "photos", ""); len(got) != 0 {
		t.Errorf("whom the panel denies it chooses among %v", got)
	}
}

func TestAHookThatRefusesViewHidesNoFileOnThePageOrInTheWindow(t *testing.T) {
	refused := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages[len(options.Packages)-1] = panel(medialibrary.New[user]()).
			AuthorizeFunc(func(_ context.Context, _ *user, ability halogen.PolicyAbility) (*bool, error) {
				if ability.Name != "MediaPolicy::view" {
					return nil, nil
				}
				return new(false), nil
			})
	})
	client := newApp(t, medialibrary.New[user](), refused)
	addPhoto(t, client, newMeetup(t, client, "Harbour night"), "Boat")
	editor := browser(client, &ada)
	halogentest.LoadTable(t, editor.Get("/admin/media-library").AssertOK()).AssertProp("records.data.0.name", "Boat")
	if got := labels(found(editor, "photos", "")); !slices.Equal(got, []string{"Boat"}) {
		t.Errorf("the window offers %v", got)
	}
}

func TestAPageInAClusterAnswersWhoChooses(t *testing.T) {
	client := newApp(t, medialibrary.New[user]().Cluster(halogen.NewCluster("Events")))
	addPhoto(t, client, newMeetup(t, client, "Harbour night"), "Boat")
	if got := labels(found(browser(client, &ada), "photos", "")); !slices.Equal(got, []string{"Boat"}) {
		t.Errorf("Ada chooses among %v", got)
	}
	if got := found(browser(client, &dan), "photos", ""); len(got) != 0 {
		t.Errorf("Dan chooses among %v", got)
	}
}

func TestASaveCopiesTheFile(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	harbour, pier := newMeetup(t, client, "Harbour night"), newMeetup(t, client, "Pier day")
	boat := addPhoto(t, client, harbour, "Boat")
	boat.CustomProperties = map[string]any{"credit": "Lan"}
	if err := spatie.From(client.Context()).Save(client.Context(), &boat); err != nil {
		t.Fatal(err)
	}
	chosen := copyOf(boat, "The boat")
	chosen["crop"] = map[string]any{"x": 0, "y": 0, "width": 12, "height": 6}
	save(editor, pier, chosen).AssertFound()

	copied := media(t, client, pier, "photos")
	if len(copied) != 1 || copied[0].Name != "The boat" || copied[0].FileName != "Boat.png" || copied[0].Order != 1 || copied[0].UUID == boat.UUID || copied[0].CustomProperties["credit"] != "Lan" {
		t.Fatalf("the copy is %+v", copied)
	}
	if got := copied[0].Manipulations["*"]; !reflect.DeepEqual(got, crop(12, 6, 0, 0)) {
		t.Errorf("the copy's crop is %+v", got)
	}
	if !copied[0].HasGeneratedConversion("thumb") {
		t.Error("the copy has no thumbnail")
	}
	if source := media(t, client, harbour, "photos")[0]; source.Name != "Boat" || len(source.Manipulations) != 0 {
		t.Errorf("the source is %+v", source)
	}

	// A copy without a crop of its own keeps its source's.
	save(editor, pier, kept(copied[0]), copyOf(copied[0], "Again")).AssertFound()
	again := media(t, client, pier, "photos")
	if len(again) != 2 || len(again[0].Manipulations["*"]) != 0 || !reflect.DeepEqual(again[1].Manipulations["*"], crop(12, 6, 0, 0)) {
		t.Errorf("the copies are %+v", again)
	}

	if err := spatie.From(client.Context()).Delete(client.Context(), boat.ID); err != nil {
		t.Fatal(err)
	}
	client.Disk("public").AssertExists(copied[0].OriginalPath)
}

func TestAFileThatTheFieldDoesntTakeIsRefusedAtItsPlace(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	harbour, pier := newMeetup(t, client, "Harbour night"), newMeetup(t, client, "Pier day")
	boat, large := addPhoto(t, client, harbour, "Boat"), addPhoto(t, client, harbour, "Large")
	notes := addMedia(t, client, harbour, "scans", "notes.txt", "plain text")
	large.Size = 65 * 1024
	if err := spatie.From(client.Context()).Save(client.Context(), &large); err != nil {
		t.Fatal(err)
	}

	for _, refused := range []struct {
		at, message string
		photos      []any
	}{
		{"photos.1", "The file is chosen twice.", []any{copyOf(boat, "Boat"), copyOf(boat, "Boat")}},
		{"photos.0", gone, []any{map[string]any{"existing": uuid.NewString(), "name": "None"}}},
		{"photos.0", gone, []any{map[string]any{"existing": "boat", "name": "None"}}},
		{"photos.0", "The collection doesn't take this type of file.", []any{copyOf(notes, "Notes")}},
		{"photos.0", "The file is larger than the media library takes.", []any{copyOf(large, "Large")}},
	} {
		save(editor, pier, refused.photos...).AssertUnprocessable().AssertInvalidMessage(refused.at, refused.message)
	}
	writer(editor).WithHeader("If-Match", "*").PatchJSON(record(pier), map[string]any{"title": pier.Title, "scans": []any{copyOf(boat, "Boat")}}).
		AssertUnprocessable().AssertInvalidMessage("scans.0", gone)

	if err := storage.Use("public").Delete(client.Context(), boat.OriginalPath); err != nil {
		t.Fatal(err)
	}
	save(editor, pier, copyOf(boat, "Boat")).AssertUnprocessable().AssertInvalidMessage("photos.0", gone)
	if got := names(t, client, pier); len(got) != 0 {
		t.Errorf("the refused saves left %v", got)
	}
}

func TestASaveTakesAtMost500ExistingFilesInOneField(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	harbour, pier := newMeetup(t, client, "Harbour night"), newMeetup(t, client, "Pier day")
	boat := addPhoto(t, client, harbour, "Boat")
	for _, refused := range []struct {
		count       int
		at, message string
	}{
		{501, "scans", "Choose at most 500 existing files."},
		{500, "scans.0", gone},
	} {
		scans := slices.Repeat([]any{copyOf(boat, "Boat")}, refused.count)
		writer(editor).WithHeader("If-Match", "*").PatchJSON(record(pier), map[string]any{"title": pier.Title, "scans": scans}).
			AssertUnprocessable().AssertInvalidMessage(refused.at, refused.message)
	}
	if got := media(t, client, pier, "scans"); len(got) != 0 {
		t.Errorf("the refused saves left %v", got)
	}
}

func TestASaveMayChooseTheFileThatItTakesOut(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	pier := newMeetup(t, client, "Pier day")
	boat := addPhoto(t, client, pier, "Boat")
	save(browser(client, &ada), pier, copyOf(boat, "Boat again")).AssertFound()
	copied := media(t, client, pier, "photos")
	if len(copied) != 1 || copied[0].Name != "Boat again" {
		t.Fatalf("the photos are %+v", copied)
	}
	client.Disk("public").AssertExists(copied[0].OriginalPath)
	client.Disk("public").AssertMissing(boat.OriginalPath)
}

func TestASaveThatRollsBackLeavesNoCopy(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	harbour, pier := newMeetup(t, client, "Harbour night"), newMeetup(t, client, "Pier day")
	boat := addPhoto(t, client, harbour, "Boat")
	before := files(t, client, "public")
	editor.From(record(pier)+"/edit").WithHeader("If-Match", "*").PatchJSON(record(pier), map[string]any{"title": refused, "photos": []any{copyOf(boat, "Boat")}}).AssertOK()
	if after := files(t, client, "public"); !slices.Equal(before, after) {
		t.Errorf("the rolled-back save left %v, not %v", after, before)
	}
	if got := names(t, client, pier); len(got) != 0 {
		t.Errorf("the meetup kept %v", got)
	}
}
