package medialibrary_test

import (
	"context"
	"maps"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// The texts of a media: the field writes the declared ones over Spatie's
// custom properties and leaves the rest alone, asks for a required one of
// every image that isn't decorative, keeps one for each content language, and
// tells the activity log and the edit page's version of a change. The Media
// page edits, searches and filters by them.

// album is an album, whose photos have texts of one language and whose slides
// have an alternative text in each.
type album struct {
	ID     int64                    `json:"id"`
	Title  string                   `json:"title"`
	Photos []medialibrary.MediaItem `json:"photos" db:"-"`
	Slides []medialibrary.MediaItem `json:"slides" db:"-"`
}

func createAlbums(ctx context.Context) error {
	return schema.Create(ctx, "albums", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
	})
}

func described() *medialibrary.MediaCollection[album] {
	return medialibrary.NewMediaCollection[album](spatie.Collection{Name: "photos"}).ImageEditor().ExistingMedia().Properties(
		medialibrary.NewAlternativeText().Required().HelperText("Say what the photo shows."),
		medialibrary.NewCaption(),
		medialibrary.NewCredit(),
		medialibrary.NewMediaProperty("licence").MaxLength(10),
	)
}

func translated() *medialibrary.MediaCollection[album] {
	return medialibrary.NewMediaCollection[album](spatie.Collection{Name: "slides"}).Properties(
		medialibrary.NewAlternativeText().Translatable().Required(),
		medialibrary.NewCredit().Key("photographer"),
	)
}

func albums() *halogen.Resource[album, user] {
	return halogen.For[user]().NewResource[album]().
		Policy(halogen.Policy[album, user]{
			ViewAny: everyone,
			Create:  everyone,
			View:    func(*album) auth.Ability[user] { return everyone() },
			Update:  func(*album) auth.Ability[user] { return everyone() },
			Delete:  func(*album) auth.Ability[user] { return nobody() },
		}).
		RecordTitleAttribute(func(a *album) *string { return &a.Title }).
		Form(func(a *album) *form.Form {
			return form.New(
				form.NewTextInput(&a.Title).Required(),
				medialibrary.NewMediaUpload(&a.Photos, described()),
				medialibrary.NewMediaUpload(&a.Slides, translated()),
			)
		}).
		Table(func(a *album) *table.Table {
			return table.New(table.NewTextColumn(&a.Title), table.NewRelatedImageColumn("slides", translated()))
		}).
		Infolist(func(a *album) *entries.Infolist {
			return entries.New(entries.NewRelatedImageEntry(&a.Photos), entries.NewRelatedImageEntry(&a.Slides))
		})
}

// gallery returns an application whose panel has the albums and two content
// languages, and a browser of Ada's.
func gallery(t *testing.T) (*laraveltest.Client, *webtest.Client) {
	t.Helper()
	plugin := medialibrary.New[user]().Properties(medialibrary.NewAlternativeText().Translatable(), medialibrary.NewCredit())
	client := newApp(t, plugin, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages[len(options.Packages)-1] = panel(plugin).
			ContentLocale("en", "English").
			ContentLocale("vi", "Vietnamese").
			Resources(albums())
		options.Migrations = append(options.Migrations, db.Migration{Name: "2027_01_01_000001_create_albums_table", Run: createAlbums})
	}))

	return client, browser(client, &ada)
}

func newAlbum(t *testing.T, client *laraveltest.Client) album {
	t.Helper()
	a := album{Title: "Harbour night"}
	if err := model.Create(client.Context(), &a); err != nil {
		t.Fatal(err)
	}

	return a
}

// with returns an album's image with the custom properties, added as an
// application's own code adds one.
func with(t *testing.T, client *laraveltest.Client, a album, collection, name string, properties map[string]any) spatie.Media {
	t.Helper()
	ctx := client.Context()
	owner, err := spatie.OwnerOf(&a)
	if err != nil {
		t.Fatal(err)
	}
	added, err := spatie.From(ctx).AddMediaFromString(owner, string(pixel)).
		UsingFileName(strings.ToLower(name)+".png").UsingName(name).
		WithCustomProperties(properties).ToMediaCollection(ctx, collection)
	if err != nil {
		t.Fatal(err)
	}

	return added
}

func assertProperties(t *testing.T, client *laraveltest.Client, m spatie.Media, want map[string]any) {
	t.Helper()
	found, err := spatie.From(client.Context()).Find(client.Context(), m.ID)
	if err != nil {
		t.Fatal(err)
	}
	if got := map[string]any(found.CustomProperties); len(got) != len(want) || len(want) > 0 && !reflect.DeepEqual(got, want) {
		t.Errorf("%s has %v, want %v", found.Name, got, want)
	}
}

// changed returns the item of a kept media with changes.
func changed(m spatie.Media, changes map[string]any) map[string]any {
	item := kept(m)
	maps.Copy(item, changes)

	return item
}

func albumRecord(a album) string {
	return "/admin/albums/" + strconv.FormatInt(a.ID, 10)
}

func update(b *webtest.Client, a album, field string, items ...any) *webtest.Response {
	return writer(b).WithHeader("If-Match", "*").PatchJSON(albumRecord(a), map[string]any{"title": a.Title, field: items})
}

func refuse(t *testing.T, b *webtest.Client, a album, field string, item map[string]any, problem string) {
	t.Helper()
	update(b, a, field, item).AssertUnprocessable().AssertInvalidMessage(field+".0", problem)
}

func assertEdits(t *testing.T, b *webtest.Client, a album, path string, want map[string]any) {
	t.Helper()
	if got := b.Get(albumRecord(a) + "/edit").AssertOK().Prop[map[string]any](path); !reflect.DeepEqual(got, want) {
		t.Errorf("%s is %v, want %v", path, got, want)
	}
}

func TestANewFileGetsItsTexts(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	target := "/admin/uploads?" + url.Values{"resource": {"albums"}, "field": {"photos"}, "record": {strconv.FormatInt(a.ID, 10)}}.Encode()
	uploaded := editor.WithHeader("Accept", "application/json").Upload(target, nil, webtest.FakeImage("file", "boat.png", 32, 24)).AssertOK()
	update(editor, a, "photos", map[string]any{
		"upload":     uploaded.JSON[map[string]string]()["token"],
		"name":       "Boat",
		"properties": map[string]any{"alt": " A red boat ", "caption": "", "credit": "Lan Phan", "owner": "nobody"},
	}).AssertFound()

	boat, err := model.Query[spatie.Media]().First(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	assertProperties(t, client, boat, map[string]any{"alt": "A red boat", "credit": "Lan Phan"})
	assertEdits(t, editor, a, "record.photos.0.properties", map[string]any{"alt": "A red boat", "caption": nil, "credit": "Lan Phan", "licence": nil})
	editor.Get(albumRecord(a)+"/edit").AssertProp("record.photos.0.decorative", false)
}

func TestTheFieldKnowsItsTextsAndThePanelsLanguages(t *testing.T) {
	_, editor := gallery(t)
	page := halogentest.ReadFormPage(t, editor.Get("/admin/albums/create").AssertOK())
	props := page.Field("photos")["props"].(map[string]any)
	var keys []any
	for _, property := range props["properties"].([]any) {
		keys = append(keys, property.(map[string]any)["key"])
	}
	if !reflect.DeepEqual(keys, []any{"alt", "caption", "credit", "licence"}) {
		t.Errorf("the texts are %v", keys)
	}
	want := map[string]any{
		"key": "alt", "label": "Alternative text", "helperText": "Say what the photo shows.", "multiline": false,
		"maxLength": 255.0, "required": true, "translatable": false, "decorative": true,
	}
	if got := props["properties"].([]any)[0]; !reflect.DeepEqual(got, want) {
		t.Errorf("the alternative text is %v", got)
	}
	if got := props["languages"]; !reflect.DeepEqual(got, []any{}) {
		t.Errorf("the photos' languages are %v", got)
	}
	languages := page.Field("slides")["props"].(map[string]any)["languages"]
	if !reflect.DeepEqual(languages, []any{map[string]any{"code": "en", "label": "English"}, map[string]any{"code": "vi", "label": "Vietnamese"}}) {
		t.Errorf("the slides' languages are %v", languages)
	}
}

func TestAWriteKeepsWhatItLeavesOutAndWhatTheFieldDoesntDeclare(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	before := map[string]any{"alt": "A red boat", "credit": "Lan", "focus": map[string]any{"x": 1.0}}
	boat := with(t, client, a, "photos", "Boat", before)
	update(editor, a, "photos", kept(boat)).AssertFound()
	assertProperties(t, client, boat, before)
	editor.Get(albumRecord(a) + "/edit").AssertPropMissing("record.photos.0.properties.focus")

	update(editor, a, "photos", changed(boat, map[string]any{
		"properties": map[string]any{"credit": nil, "caption": "At the pier\nin May", "focus": "x"},
	})).AssertFound()
	assertProperties(t, client, boat, map[string]any{"alt": "A red boat", "caption": "At the pier\nin May", "focus": map[string]any{"x": 1.0}})
}

func TestARequiredTextIsAskedOfEveryImageThatIsntDecorative(t *testing.T) {
	const missing = "Alternative text of Boat is required."
	client, editor := gallery(t)
	a := newAlbum(t, client)
	boat := with(t, client, a, "photos", "Boat", nil)
	refuse(t, editor, a, "photos", kept(boat), missing)

	update(editor, a, "photos", changed(boat, map[string]any{"properties": map[string]any{"alt": nil}, "decorative": true})).AssertFound()
	assertProperties(t, client, boat, map[string]any{"alt": ""})
	update(editor, a, "photos", kept(boat)).AssertFound()
	editor.Get(albumRecord(a)+"/edit").AssertProp("record.photos.0.decorative", true)
	editor.Get(albumRecord(a)).AssertProp("record.photos.0.name", "")

	refuse(t, editor, a, "photos", changed(boat, map[string]any{"decorative": false}), missing)
}

func TestAnotherFileThanAnImageHasNoAlternativeText(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	ctx := client.Context()
	owner, err := spatie.OwnerOf(&a)
	if err != nil {
		t.Fatal(err)
	}
	notes, err := spatie.From(ctx).AddMediaFromString(owner, "Bring rope.").UsingFileName("notes.txt").ToMediaCollection(ctx, "photos")
	if err != nil {
		t.Fatal(err)
	}
	update(editor, a, "photos", kept(notes)).AssertFound()
	assertEdits(t, editor, a, "record.photos.0.properties", map[string]any{"caption": nil, "credit": nil, "licence": nil})
}

func TestATextThatTheFieldDoesntTakeIsRefusedAtItsPlace(t *testing.T) {
	const long = "longer than the field takes"
	client, editor := gallery(t)
	a := newAlbum(t, client)
	boat := with(t, client, a, "photos", "Boat", map[string]any{"alt": "A red boat", "licence": long})
	texts := func(texts map[string]any) map[string]any {
		return changed(boat, map[string]any{"properties": texts})
	}
	refuse(t, editor, a, "photos", texts(map[string]any{"alt": strings.Repeat("a", 256)}), "Alternative text of Boat is longer than 255 characters.")
	refuse(t, editor, a, "photos", texts(map[string]any{"alt": map[string]any{"en": "A boat"}}), "The media's texts aren't valid.")
	update(editor, a, "photos", texts(map[string]any{"licence": long})).AssertFound()
	refuse(t, editor, a, "photos", texts(map[string]any{"licence": "longer still"}), "Licence of Boat is longer than 10 characters.")
}

func TestAPropertyInAnotherShapeIsLeftAlone(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	shape := map[string]any{"alt": map[string]any{"text": "A boat"}, "credit": "Lan"}
	boat := with(t, client, a, "photos", "Boat", shape)
	assertEdits(t, editor, a, "record.photos.0.properties", map[string]any{"caption": nil, "credit": "Lan", "licence": nil})

	update(editor, a, "photos", changed(boat, map[string]any{
		"properties": map[string]any{"alt": "Mine", "credit": "Lan"}, "decorative": true,
	})).AssertFound()
	assertProperties(t, client, boat, shape)
	editor.Get(albumRecord(a)).
		AssertProp("record.photos.0.name", "Boat").
		AssertProp("record.photos.0.caption", "Lan")
}

func TestATranslatableTextHasOneInEachContentLanguage(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	slide := with(t, client, a, "slides", "Boat", map[string]any{"alt": "A red boat"})
	assertEdits(t, editor, a, "record.slides.0.properties", map[string]any{"alt": map[string]any{"en": "A red boat", "vi": nil}, "photographer": nil})

	update(editor, a, "slides", changed(slide, map[string]any{
		"properties": map[string]any{"alt": map[string]any{"vi": "Thuyền đỏ", "fr": "Un bateau"}},
	})).AssertFound()
	assertProperties(t, client, slide, map[string]any{"alt": map[string]any{"en": "A red boat", "vi": "Thuyền đỏ"}})
	editor.Get(albumRecord(a)).AssertProp("record.slides.0.name", "A red boat")
	editor.Get("/admin/albums").AssertOK().ReloadOnly("lazyStates").
		AssertProp("lazyStates."+strconv.FormatInt(a.ID, 10)+".slides.0.name", "A red boat")

	refuse(t, editor, a, "slides", changed(slide, map[string]any{
		"properties": map[string]any{"alt": map[string]any{"en": nil}},
	}), "Alternative text (English) of Boat is required.")
}

func TestAWriteKeepsTheTextOfALanguageThatThePanelDoesntHave(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	slide := with(t, client, a, "slides", "Boat", map[string]any{"alt": map[string]any{"en": "A red boat", "fr": "Un bateau"}})
	update(editor, a, "slides", changed(slide, map[string]any{
		"properties": map[string]any{"alt": map[string]any{"en": "A boat", "vi": nil}, "photographer": "Lan"},
	})).AssertFound()
	assertProperties(t, client, slide, map[string]any{"alt": map[string]any{"en": "A boat", "fr": "Un bateau"}, "photographer": "Lan"})
}

func TestAChangeSaysWhichTextOrCropChanged(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	boat := with(t, client, a, "photos", "Boat", map[string]any{"alt": "A red boat"})
	events := eventtest.New(client)
	for place, step := range []struct {
		changes  map[string]any
		old, new string
	}{
		{map[string]any{"properties": map[string]any{"credit": "Lan Phan"}}, "Boat", "Boat (Credit: Lan Phan)"},
		{map[string]any{"decorative": true}, "Boat (Alternative text: A red boat)", "Boat (Alternative text: Decorative image)"},
		{map[string]any{"crop": map[string]any{"x": 5, "y": 6, "width": 20, "height": 10}}, "Boat", "Boat (Cropped: 20 × 10, 5, 6)"},
	} {
		update(editor, a, "photos", changed(boat, step.changes)).AssertFound()
		updated := events.Dispatched[halogen.RecordUpdated]()
		if len(updated) != place+1 || len(updated[place].Changes) != 1 {
			t.Fatalf("the updates are %+v", updated)
		}
		change := updated[place].Changes[0]
		if string(change.Old) != `["`+step.old+`"]` || string(change.New) != `["`+step.new+`"]` {
			t.Errorf("the change is from %s to %s, want from %s to %s", change.Old, change.New, step.old, step.new)
		}
	}
}

func TestAnExistingFileBringsItsTexts(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	texts := map[string]any{"alt": "A red boat", "credit": "Lan", "focus": "left"}
	boat := with(t, client, a, "photos", "Boat", texts)
	options := editor.GetJSON("/admin/albums/fields/photos/options?search=").AssertOK().JSON[[]map[string]any]()
	want := map[string]any{
		"mimeType":   "image/png",
		"properties": map[string]any{"alt": "A red boat", "caption": nil, "credit": "Lan", "licence": nil},
		"decorative": false,
	}
	if len(options) != 1 || !reflect.DeepEqual(options[0]["props"], want) {
		t.Errorf("the field offers %v", options)
	}

	update(editor, a, "photos", kept(boat), map[string]any{"existing": boat.UUID, "name": "Again", "properties": map[string]any{"credit": "Minh"}}).AssertFound()
	assertProperties(t, client, boat, texts)
	copied, err := model.Query[spatie.Media]().OrderByDesc("id").First(client.Context())
	if err != nil || copied.Name != "Again" {
		t.Fatalf("the copy is %+v: %v", copied, err)
	}
	assertProperties(t, client, copied, map[string]any{"alt": "A red boat", "credit": "Minh", "focus": "left"})
}

func TestAChangeOfATextIsANewerVersion(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	boat := with(t, client, a, "photos", "Boat", map[string]any{"alt": "A red boat"})
	version := func() string {
		return editor.Get(albumRecord(a) + "/edit").AssertOK().Prop[string]("record.$version")
	}
	before := version()
	boat.CustomProperties = map[string]any{"alt": "A red boat", "credit": "Lan"}
	if err := spatie.From(client.Context()).Save(client.Context(), &boat); err != nil {
		t.Fatal(err)
	}
	if after := version(); after == before {
		t.Errorf("the version stays %s", after)
	}
}

func TestTheMediaPageEditsTheTexts(t *testing.T) {
	client, editor := gallery(t)
	boat := with(t, client, newAlbum(t, client), "photos", "Boat", nil)
	edit := func(texts map[string]any) *webtest.Response {
		return halogentest.CallAction(writer(editor), mediaRecord(boat), "edit-media", map[string]any{"name": "Boat", "texts": texts})
	}
	texts := map[string]any{"alt": map[string]any{"en": "A red boat"}, "credit": "Lan Phan"}
	edit(map[string]any{"properties": texts, "decorative": false})
	assertProperties(t, client, boat, texts)

	edit(map[string]any{"properties": map[string]any{"credit": strings.Repeat("a", 256)}}).
		AssertUnprocessable().AssertInvalidMessage("texts", "Credit of Boat is longer than 255 characters.")
	edit(map[string]any{"properties": map[string]any{}, "decorative": true})
	assertProperties(t, client, boat, map[string]any{"alt": "", "credit": "Lan Phan"})
}

// Each database reads a path of its JSON in a way of its own.
func TestTheMediaPageFindsTheTextsAndTheImagesWithoutOne(t *testing.T) {
	client, editor := gallery(t)
	a := newAlbum(t, client)
	for _, stored := range []struct {
		name  string
		texts map[string]any
	}{
		{"Bare", nil},
		{"Null", map[string]any{"alt": nil}},
		{"Decorative", map[string]any{"alt": "", "credit": "Photo: Lan"}},
		{"Half", map[string]any{"alt": map[string]any{"en": "A red boat"}}},
		{"Whole", map[string]any{"alt": map[string]any{"en": "A blue pier", "vi": "Cầu tàu xanh"}, "credit": "Minh Trần"}},
	} {
		with(t, client, a, "photos", stored.name, stored.texts)
	}
	ctx := client.Context()
	owner, err := spatie.OwnerOf(&a)
	if err != nil {
		t.Fatal(err)
	}
	if _, err := spatie.From(ctx).AddMediaFromString(owner, "Bring rope.").UsingFileName("notes.txt").ToMediaCollection(ctx, "papers"); err != nil {
		t.Fatal(err)
	}
	listed := func(query url.Values) []string {
		page := halogentest.LoadTable(t, editor.Get("/admin/media-library?"+query.Encode()).AssertOK())
		names := []string{}
		for _, row := range page.Prop[[]struct {
			Name string `json:"name"`
		}]("records.data") {
			names = append(names, row.Name)
		}

		return names
	}

	for value, want := range map[string][]string{"0": {"Half", "Null", "Bare"}, "1": {"Whole", "Decorative"}} {
		if got := listed(url.Values{"filter[has_alternative_text]": {value}}); !slices.Equal(got, want) {
			t.Errorf("the filter keeps %v for %s, want %v", got, value, want)
		}
	}
	for search, want := range map[string][]string{
		"RED":     {"Half"},
		"blue":    {"Whole"},
		"cầu tàu": {"Whole"},
		"minh":    {"Whole"},
		"lan":     {"Decorative"},
		"notes":   {"notes"},
		// A key is no text.
		"credit": {},
	} {
		if got := listed(url.Values{"search": {search}}); !slices.Equal(got, want) {
			t.Errorf("%s finds %v, want %v", search, got, want)
		}
	}
}

// An application may have the column of a collection and no field for it.
func TestACollectionOfAColumnAloneShowsItsAlternativeText(t *testing.T) {
	medialibrary.NewMediaCollection[album](spatie.Collection{Name: "covers"}).Properties(medialibrary.NewAlternativeText().Key("depiction"))

	boat := medialibrary.MediaItem{Name: "Boat", Properties: map[string]any{"depiction": "A red boat"}}
	if got := boat.NamedImage(t.Context()).Name; got != "A red boat" {
		t.Errorf("the image says %q", got)
	}
}

func TestAMediaPageWithoutTextsEditsTheNameAlone(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "boat.png")
	boat := media(t, client, m, "photos")[0]
	for _, filter := range editor.Get("/admin/media-library").AssertOK().Prop[[]struct {
		Name string `json:"name"`
	}]("filters") {
		if filter.Name == "has_alternative_text" {
			t.Error("the page filters by a text that the plugin doesn't declare")
		}
	}
	halogentest.CallAction(writer(editor), mediaRecord(boat), "edit-media", map[string]any{
		"name": "Boat", "texts": map[string]any{"properties": map[string]any{"alt": "A red boat"}, "decorative": true},
	})
	assertProperties(t, client, boat, map[string]any{})
}

func TestTwoPropertiesOfOneKeyAreRefused(t *testing.T) {
	const problem = `two properties have the key "credit"`
	twice := []*medialibrary.MediaProperty{medialibrary.NewCredit(), medialibrary.NewMediaProperty("credit")}
	err := medialibrary.New[user]().Properties(twice...).Boot(nil, halogen.NewPanel("admin", everyone).Info())
	if err == nil || !strings.Contains(err.Error(), problem) {
		t.Errorf("the plugin boots: %v", err)
	}
	for properties, want := range map[*medialibrary.MediaProperty]string{
		medialibrary.NewMediaProperty("credit.name"):    `a property has the key "credit.name": a key has letters, digits, dashes and underscores`,
		medialibrary.NewMediaProperty("custom_headers"): `a property has the key "custom_headers", which Spatie reads for itself`,
	} {
		if got := described().Properties(properties).Problems(); !slices.Equal(got, []string{want}) {
			t.Errorf("the collection's problems are %v", got)
		}
	}
	if got := described().Properties(twice...).Problems(); !slices.Equal(got, []string{problem}) {
		t.Errorf("the collection's problems are %v", got)
	}
}
