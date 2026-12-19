package medialibrary_test

import (
	"context"
	"os"
	"reflect"
	"strconv"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/storage"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// A record's media field: a save stores each upload in Spatie's collection,
// keeps the media that the value names in its order, renames and crops them,
// deletes the rest, and leaves no file when it rolls back. Its check refuses
// another record's media, its edit page's version leaves out the links, and
// its words read in English in a panel of another locale. A column reads a
// page's thumbnails with one query, and a private collection's files go out
// at links that expire.

func crop(width, height, x, y float64) []spatie.Manipulation {
	return []spatie.Manipulation{{Operation: "manual-crop", Arguments: []float64{width, height, x, y}}}
}

func files(t *testing.T, client *laraveltest.Client, disk string) []string {
	t.Helper()
	var found []string
	for path, err := range storage.Use(disk).AllFiles(client.Context(), "") {
		if err != nil {
			t.Fatal(err)
		}
		found = append(found, path)
	}

	return found
}

func TestACreateStoresEachUploadWithItsNameAndCrop(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	items := uploads(t, editor, "photos", 0, "stage.png", "crowd.png")
	items[0].(map[string]any)["name"] = "The stage"
	items[1].(map[string]any)["crop"] = map[string]any{"x": 2, "y": 2, "width": 16, "height": 12}
	writer(editor).PostJSON("/admin/meetups", map[string]any{"title": "Rust meetup", "photos": items, "scans": []any{}}).AssertFound()

	m := latestMeetup(t, client)
	stored := media(t, client, m, "photos")
	if len(stored) != 2 || stored[0].Name != "The stage" || stored[1].Name != "crowd.png" {
		t.Fatalf("the photos are %+v", stored)
	}
	if got := stored[1].Manipulations["*"]; !reflect.DeepEqual(got, crop(16, 12, 2, 2)) {
		t.Errorf("the crowd's crop is %+v", got)
	}
	for _, photo := range stored {
		client.Disk("public").AssertExists(photo.OriginalPath)
		if !photo.HasGeneratedConversion("thumb") {
			t.Errorf("%s has no thumbnail", photo.Name)
		}
	}

	page := editor.Get(record(m)+"/edit").AssertOK().AssertProp("record.photos.0.uuid", stored[0].UUID)
	if got := page.Prop[medialibrary.Crop]("record.photos.1.crop"); got != (medialibrary.Crop{X: 2, Y: 2, Width: 16, Height: 12}) {
		t.Errorf("the crowd's crop shows as %+v", got)
	}
	if url := page.Prop[string]("record.photos.0.url"); !strings.HasSuffix(url, "-thumb.jpg") {
		t.Errorf("the stage's preview is %s", url)
	}
}

func TestAnEditReordersRenamesCropsAndDeletes(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "stage.png", "crowd.png", "hall.png")
	before := media(t, client, m, "photos")
	stage, crowd, hall := before[0], before[1], before[2]
	renamed, cropped := kept(hall), kept(stage)
	renamed["name"] = "The hall"
	cropped["crop"] = map[string]any{"x": 0, "y": 0, "width": 10, "height": 10}

	writer(editor).PatchJSON(record(m), map[string]any{"title": "Rust meetup", "photos": []any{renamed, cropped}}).AssertFound()

	stored := media(t, client, m, "photos")
	if len(stored) != 2 || stored[0].UUID != hall.UUID || stored[0].Name != "The hall" || stored[1].UUID != stage.UUID || stored[1].Name != "stage.png" {
		t.Fatalf("the photos are %+v", stored)
	}
	if got := stored[1].Manipulations["*"]; !reflect.DeepEqual(got, crop(10, 10, 0, 0)) {
		t.Errorf("the stage's crop is %+v", got)
	}
	client.Disk("public").AssertMissing(crowd.OriginalPath)
}

func TestAMediaThatIsntTheRecordsIsTheFieldsErrorAtItsPlace(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	other := createWithPhotos(t, client, editor, "stage.png")
	foreign := kept(media(t, client, other, "photos")[0])

	writer(editor).PostJSON("/admin/meetups", map[string]any{"title": "Go meetup", "photos": []any{foreign}, "scans": []any{}}).
		AssertUnprocessable().AssertInvalid("photos.0")

	mine := newMeetup(t, client, "Go meetup")
	taking := map[string]any{"title": "Go meetup", "photos": []any{foreign}}
	writer(editor).WithPrecognition().PatchJSON(record(mine), taking).AssertUnprocessable().AssertInvalid("photos.0")
	writer(editor).PatchJSON(record(mine), taking).AssertUnprocessable().AssertInvalid("photos.0")
	if found := media(t, client, mine, "photos"); len(found) != 0 {
		t.Errorf("the meetup took %+v", found)
	}
	if found := media(t, client, other, "photos"); len(found) != 1 {
		t.Errorf("the other meetup has %d photos", len(found))
	}
}

func TestTheCountCountsTheKeptMediaAndTheNewFiles(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "stage.png", "crowd.png")
	var items []any
	for _, photo := range media(t, client, m, "photos") {
		items = append(items, kept(photo))
	}
	items = append(items, uploads(t, editor, "photos", m.ID, "hall.png", "bar.png")...)

	writer(editor).PatchJSON(record(m), map[string]any{"title": "Rust meetup", "photos": items}).
		AssertUnprocessable().AssertInvalidMessage("photos", "The gallery field holds at most 3 files.")
	if found := media(t, client, m, "photos"); len(found) != 2 {
		t.Errorf("the meetup has %d photos", len(found))
	}
}

// The photos write their file, then the meetup's resource refuses the save,
// which rolls it back.
func TestASaveThatRollsBackLeavesNoFile(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := newMeetup(t, client, "Rust meetup")
	photographed := uploads(t, editor, "photos", m.ID, "stage.png")
	refusal := editor.From(record(m)+"/edit").PatchJSON(record(m), map[string]any{"title": refused, "photos": photographed}).AssertOK()
	halogentest.AssertNotified(t, refusal, schema.StatusDanger, "Refused.")

	if found := media(t, client, m, "photos"); len(found) != 0 {
		t.Errorf("the meetup kept %+v", found)
	}
	if left := files(t, client, "public"); len(left) != 0 {
		t.Errorf("the rolled-back save left %v", left)
	}
}

func TestACopyHasCopiesOfTheMedia(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "stage.png")

	halogentest.CallAction(writer(editor), record(m), "replicate", nil)

	copied := latestMeetup(t, client)
	if copied.ID == m.ID {
		t.Fatal("the meetup has no copy")
	}
	original, copies := media(t, client, m, "photos"), media(t, client, copied, "photos")
	if len(copies) != 1 || copies[0].Name != original[0].Name || copies[0].UUID == original[0].UUID {
		t.Fatalf("the copy's photos are %+v", copies)
	}
	client.Disk("public").AssertExists(copies[0].OriginalPath)
}

func TestTheRecordsPolicyDecidesWhoChangesItsMedia(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := createWithPhotos(t, client, browser(client, &ada), "stage.png")

	// The panel answers a refused write with the list and a toast that says why.
	writer(browser(client, &cam)).PatchJSON(record(m), map[string]any{"title": "Rust meetup", "photos": []any{}}).AssertRedirect("/admin/meetups")
	if found := media(t, client, m, "photos"); len(found) != 1 {
		t.Errorf("the refused edit left the meetup %d photos", len(found))
	}
}

func TestAPrivateFilesLinkIsSignedAndExpires(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := newMeetup(t, client, "Rust meetup")
	writer(editor).PatchJSON(record(m), map[string]any{"title": "Rust meetup", "scans": uploads(t, editor, "scans", m.ID, "ticket.png")}).AssertFound()

	link := editor.Get(record(m) + "/edit").AssertOK().Prop[string]("record.scans.0.url")
	if !strings.Contains(link, "/media-library/files/") || !strings.Contains(link, "signature=") {
		t.Fatalf("the scan's link is %s", link)
	}

	stranger := client.Client.NewBrowser()
	stranger.Get(link).AssertOK()
	stranger.Get(strings.Replace(link, "signature=", "signature=0", 1)).AssertForbidden()
	client.Travel(31 * time.Minute)
	stranger.Get(link).AssertForbidden()
}

// Each read signs the scan's link again, which the edit page's version
// leaves out.
func TestAPrivateCollectionsEditPageSavesAfterItsLinksChange(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := newMeetup(t, client, "Rust meetup")
	writer(editor).PatchJSON(record(m), map[string]any{"title": "Rust meetup", "scans": uploads(t, editor, "scans", m.ID, "ticket.png")}).AssertFound()
	edit := record(m) + "/edit"

	opened := editor.Get(edit).AssertOK()
	client.Travel(time.Minute)
	reopened := editor.Get(edit).AssertOK()
	if opened.Prop[string]("record.scans.0.url") == reopened.Prop[string]("record.scans.0.url") {
		t.Fatal("the scan's link isn't signed again")
	}
	version := opened.Prop[any]("record.version")
	if again := reopened.Prop[any]("record.version"); again != version {
		t.Errorf("the version moved from %v to %v", version, again)
	}

	editor.From(edit).PatchJSON(record(m), map[string]any{"title": "Go meetup", "version": version}).AssertOK().AssertFlashMissing("conflict")
	if saved := latestMeetup(t, client); saved.Title != "Go meetup" {
		t.Errorf("the meetup is titled %q", saved.Title)
	}
}

func TestAPanelShowsTheFieldsWordsInItsLocaleOrElseInEnglish(t *testing.T) {
	for locale, want := range map[string]string{"vi": "Thả tệp vào đây, hoặc chọn tệp.", "fr": "Drop files here, or choose them."} {
		inLocale := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
			options.Packages[len(options.Packages)-1] = panel(medialibrary.New[user]()).Translations(locale, []byte("{}")).Locale(locale)
		})
		client := newApp(t, medialibrary.New[user](), inLocale)

		page := halogentest.ReadFormPage(t, browser(client, &ada).Get("/admin/meetups/create").AssertOK())
		labels, _ := page.Field("photos")["props"].(map[string]any)["labels"].(map[string]any)
		if labels["drop"] != want {
			t.Errorf("in %s, the field's words are %v", locale, labels)
		}
	}
}

func TestAPanelInVietnameseNamesTheFieldByItsLabelInItsLimitsMessage(t *testing.T) {
	inVietnamese := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages[len(options.Packages)-1] = panel(medialibrary.New[user]()).Translations("vi", []byte("{}")).Locale("vi")
	})
	client := newApp(t, medialibrary.New[user](), inVietnamese)
	editor := browser(client, &ada)
	items := uploads(t, editor, "photos", 0, "a.png", "b.png", "c.png", "d.png")

	writer(editor).PostJSON("/admin/meetups", map[string]any{"title": "Rust meetup", "photos": items, "scans": []any{}}).
		AssertUnprocessable().AssertInvalidMessage("photos", "Trường gallery chỉ chứa tối đa 3 tệp.")
}

func TestTheThumbnailsColumnReadsAPageWithOneQuery(t *testing.T) {
	var queries atomic.Int64
	counted := laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.QueryListener = func(_ context.Context, query db.ExecutedQuery) {
			if strings.Contains(query.SQL, "media") {
				queries.Add(1)
			}
		}
	})
	client := newApp(t, medialibrary.New[user](), counted)
	editor := browser(client, &ada)
	stage := createWithPhotos(t, client, editor, "stage.png")
	hall := createWithPhotos(t, client, editor, "hall.png")

	list := editor.Get("/admin/meetups").AssertOK()
	queries.Store(0)
	list.ReloadOnly("lazyStates").
		AssertProp("lazyStates."+strconv.FormatInt(stage.ID, 10)+".thumbnails.0.name", "stage.png").
		AssertProp("lazyStates."+strconv.FormatInt(hall.ID, 10)+".thumbnails.0.name", "hall.png")
	if got := queries.Load(); got != 1 {
		t.Errorf("the column read the media with %d queries", got)
	}
}

func TestTheViewPageShowsThePhotos(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "stage.png")

	page := editor.Get(record(m)).AssertOK().AssertProp("record.photos.0.name", "stage.png")
	halogentest.ReadInfolist(t, page).AssertInfolistEntryExists("photos")
}

func TestTheFieldsAndTheColumnsPropsAreWhatTheirSchemasDescribe(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	editor := browser(client, &ada)
	m := createWithPhotos(t, client, editor, "stage.png")
	described := func(name string) []byte {
		schema, err := os.ReadFile("resources/js/halogen/" + name + ".schema.json")
		if err != nil {
			t.Fatal(err)
		}
		return schema
	}

	page := editor.Get(record(m) + "/edit").AssertOK()
	halogentest.AssertCustomProps(t, "MediaUpload", described("media-upload"), page.Prop[any]("resource"))
	list := halogentest.LoadTable(t, editor.Get("/admin/meetups").AssertOK())
	halogentest.AssertCustomProps(t, "MediaThumbnails", described("media-thumbnails"), list.Prop[any]("resource"))
}
