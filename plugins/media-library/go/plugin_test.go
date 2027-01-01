package medialibrary_test

import (
	"bytes"
	"context"
	"fmt"
	"maps"
	"net/http"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-medialibrary-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/queuetest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"

	medialibrary "github.com/halogenhq/halogen-media-library/go"
)

// The plugin conforms to the panel's plugin contract, names its abilities as
// the Rust crate does and brings Spatie's library, and its Media page lists
// every collection's media, downloads, renames, regenerates and deletes them
// for a user who may, in a panel with tenants once the host lets it cross
// them.

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS("resources/js/halogen")
	conforming := func(plugin *medialibrary.Plugin[medialibrary.CheckUser]) *halogen.Panel[medialibrary.CheckUser] {
		everybody := func() auth.Ability[medialibrary.CheckUser] {
			return func(context.Context, *medialibrary.CheckUser) error { return nil }
		}
		return halogen.NewPanel("admin", everybody).Renderer(react.New()).Plugins(plugin)
	}
	halogentest.AssertPluginConforms(t, conforming(medialibrary.New[medialibrary.CheckUser]()), "media-library", schemas)
	halogentest.AssertPluginConforms(t, conforming(medialibrary.New[medialibrary.CheckUser]().
		NavigationGroup("Events").
		NavigationLabel("Meetup photos").
		Preview("thumb")), "media-library", schemas)
	halogentest.AssertPluginConforms(t, conforming(medialibrary.New[medialibrary.CheckUser]().Cluster(halogen.NewCluster("Events"))), "media-library", schemas)
}

// The abilities that a role grants, by the names that the Rust crate's test
// expects too.
func TestThePanelListsThePluginsAbilitiesByName(t *testing.T) {
	admin := panel(medialibrary.New[user]())
	// The list needs the panel booted, not the database that DATABASE_URL names.
	laraveltest.New(t, laravel.Options{Drivers: []db.Driver{sqlite.Driver}, Packages: []laravel.Package{library(), admin}},
		laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}))
	type listed struct {
		name        string
		takesRecord bool
	}
	abilities := map[string][]listed{}
	for _, ability := range admin.Abilities(t.Context()) {
		if ability.Subject != halogen.AbilitySubjectResource || ability.Slug == "media-library" && ability.Label != "media" {
			t.Errorf("%s guards %+v", ability.Name, ability)
		}
		abilities[ability.Slug] = append(abilities[ability.Slug], listed{ability.Name, ability.TakesRecord})
	}
	expected := map[string][]listed{
		"media-library": {
			{"MediaPolicy::view_any", false},
			{"MediaPolicy::create", false},
			{"MediaPolicy::view", true},
			{"MediaPolicy::update", true},
			{"MediaPolicy::delete", true},
			{"DownloadMedia::authorize", true},
			{"RenameMedia::authorize", true},
			{"RegenerateConversions::authorize", true},
		},
		// The meetups' own policy alone: the field and the image column check nothing of their own.
		"meetups": {
			{"MeetupPolicy::view_any", false},
			{"MeetupPolicy::create", false},
			{"MeetupPolicy::view", true},
			{"MeetupPolicy::update", true},
			{"MeetupPolicy::delete", true},
		},
	}
	if !maps.EqualFunc(abilities, expected, slices.Equal[[]listed]) {
		t.Errorf("the panel lists %v, want %v", abilities, expected)
	}
}

func TestThePanelServesThePluginsModule(t *testing.T) {
	newApp(t, medialibrary.New[user]()).Get("/vendor/media-library-panel/media-library.js").AssertOK()
}

// An application that lists no Spatie package of its own gets the plugin's,
// with its table and its commands. Each of Spatie's Go packages has a type
// of its own, so it registers beside any other.
func TestThePluginBringsSpatiesLibrary(t *testing.T) {
	client := laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages: []laravel.Package{panel(medialibrary.New[user]())},
	}, database, laraveltest.RefreshDatabase)

	if spatie.From(client.Context()) == nil {
		t.Fatal("the application has no media library")
	}
	client.Command("media-library:clear --force").AssertSuccessful()
}

// A PNG image of one transparent pixel.
var pixel = []byte{
	0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
	0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49,
	0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00,
	0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
}

// photo adds a photo to a meetup, as an application's own code adds one.
func photo(t *testing.T, client *laraveltest.Client, m *meetup, name string) spatie.Media {
	t.Helper()
	added, err := spatie.AddMediaFromStream(client.Context(), m, name, bytes.NewReader(pixel)).ToMediaCollection(client.Context(), "photos")
	if err != nil {
		t.Fatal(err)
	}

	return added
}

func mediaRecord(m spatie.Media) string {
	return "/admin/media-library/" + strconv.FormatInt(m.ID, 10)
}

func TestTheMediaPageListsEveryCollectionForWhoeverMaySeeIt(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := newMeetup(t, client, "Rust meetup")
	photo(t, client, &m, "stage.png")
	photo(t, client, &m, "crowd.png")

	list := halogentest.LoadTable(t, browser(client, &bao).Get("/admin/media-library").AssertOK())
	list.AssertProp("records.data.0.name", "crowd").
		AssertProp("records.data.0.owner", "Rust meetup").
		AssertProp("records.data.0.collection", "photos").
		AssertProp("records.data.0.kind", "image").
		AssertProp("records.data.1.name", "stage")
}

func TestTheMediaPageNamesAndLinksTheOwnerForWhoeverMayReadIt(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	open, secret := newMeetup(t, client, "Rust meetup"), newMeetup(t, client, "Secret meetup")
	photo(t, client, &open, "stage.png")
	photo(t, client, &secret, "crowd.png")
	page := func(m meetup) string { return "http://example.com/admin/meetups/" + strconv.FormatInt(m.ID, 10) }

	halogentest.LoadTable(t, browser(client, &bao).Get("/admin/media-library").AssertOK()).
		AssertProp("records.data.0.owner", "Secret meetup").
		AssertProp("records.data.0.$cells.owner.description", "meetup").
		AssertProp("records.data.0.$cells.owner.url", page(secret)+"/edit").
		AssertProp("records.data.1.owner", "Rust meetup").
		AssertProp("records.data.1.$cells.owner.url", page(open)+"/edit")

	halogentest.LoadTable(t, browser(client, &cam).Get("/admin/media-library").AssertOK()).
		AssertProp("records.data.0.owner", "meetup").
		AssertProp("records.data.0.$cells.owner.description", strconv.FormatInt(secret.ID, 10)).
		AssertPropMissing("records.data.0.$cells.owner.url").
		AssertProp("records.data.1.owner", "Rust meetup").
		AssertProp("records.data.1.$cells.owner.url", page(open))
}

// poster adds a poster to a meetup, in a collection of its own.
func poster(t *testing.T, client *laraveltest.Client, m *meetup, name string) {
	t.Helper()
	if _, err := spatie.AddMediaFromStream(client.Context(), m, name, bytes.NewReader(pixel)).ToMediaCollection(client.Context(), "posters"); err != nil {
		t.Fatal(err)
	}
}

func TestTheMediaPageFiltersByTheOwnerTypesAndCollectionsThatItsMediaHave(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := newMeetup(t, client, "Rust meetup")
	photo(t, client, &m, "stage.png")
	poster(t, client, &m, "poster.png")

	page := browser(client, &bao).Get("/admin/media-library").AssertOK()
	options := map[string]map[string]string{}
	for _, filter := range page.Prop[[]struct {
		Name    string            `json:"name"`
		Options map[string]string `json:"options"`
	}]("filters") {
		options[filter.Name] = filter.Options
	}
	if got := fmt.Sprint(options["owner_type"]); got != "map[meetup:meetup]" {
		t.Errorf("the owner types offered are %s", got)
	}
	if got := fmt.Sprint(options["collection"]); got != "map[photos:photos posters:posters]" {
		t.Errorf("the collections offered are %s", got)
	}

	list := halogentest.LoadTable(t, browser(client, &bao).Get("/admin/media-library?filter[collection]=posters").AssertOK())
	list.AssertProp("records.data.0.name", "poster").AssertPropCount("records.data", 1)
}

func TestWhoeverManagesTheLibraryRenamesAndDeletes(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := newMeetup(t, client, "Rust meetup")
	stage := photo(t, client, &m, "stage.png")
	viewer, manager := writer(browser(client, &bao)), writer(browser(client, &ada))
	rename := map[string]any{"name": "The stage"}

	halogentest.CallAction(viewer, mediaRecord(stage), "rename-media", rename).AssertForbidden()
	halogentest.CallAction(viewer, mediaRecord(stage), "delete", nil).AssertForbidden()

	halogentest.CallAction(manager, mediaRecord(stage), "rename-media", rename)
	renamed, err := spatie.From(client.Context()).Find(client.Context(), stage.ID)
	if err != nil || renamed.Name != "The stage" {
		t.Fatalf("the stage is %+v: %v", renamed, err)
	}

	halogentest.CallAction(manager, mediaRecord(stage), "delete", nil)
	if _, err := spatie.From(client.Context()).Find(client.Context(), stage.ID); !db.IsNotFound(err) {
		t.Errorf("the stage is still there: %v", err)
	}
	client.Disk("public").AssertMissing(stage.OriginalPath)
}

func TestAnOriginalDownloadsAndItsConversionsRegenerateOnTheQueue(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := newMeetup(t, client, "Rust meetup")
	stage := photo(t, client, &m, "stage.png")
	viewer := browser(client, &bao)

	link := halogentest.CallAction(viewer.WithHeader("X-Inertia", "true"), mediaRecord(stage), "download-media", nil).
		AssertConflict().Header.Get("X-Inertia-Location")
	if link == "" {
		t.Fatal("the run has no link to the file")
	}
	viewer.Get(link).AssertOK().AssertDownload("stage.png")

	queue := queuetest.New(client)
	halogentest.CallAction(writer(viewer), mediaRecord(stage), "regenerate-conversions", nil).AssertForbidden()
	halogentest.CallAction(writer(browser(client, &ada)), mediaRecord(stage), "regenerate-conversions", nil)
	queue.AssertPushedTimes[spatie.PerformConversions](1)
}

func TestAUserRegeneratesAMediasConversionsThreeTimesAnHour(t *testing.T) {
	client := newApp(t, medialibrary.New[user]())
	m := newMeetup(t, client, "Rust meetup")
	stage := photo(t, client, &m, "stage.png")
	manager := writer(browser(client, &ada))
	regenerate := func() *webtest.Response {
		return halogentest.CallAction(manager, mediaRecord(stage), "regenerate-conversions", nil)
	}

	queue := queuetest.New(client)
	for range 3 {
		regenerate()
	}
	regenerate().AssertStatus(http.StatusTooManyRequests)
	queue.AssertPushedTimes[spatie.PerformConversions](3)
}

// team is a team of a panel's tenants, whose media Spatie's table doesn't
// tell apart.
type team struct {
	ID   int64  `json:"id"`
	Name string `json:"name"`
}

func TestAPanelWithTenantsBootsTheMediaPageOnceTheHostLetsItCrossThem(t *testing.T) {
	tenanted := halogen.NewPanel("admin", everyone).Tenant[team]().Info()

	err := medialibrary.New[user]().Boot(nil, tenanted)
	if err == nil || !strings.Contains(err.Error(), "call AcrossTenants on the plugin") {
		t.Errorf("a panel with tenants boots the Media page: %v", err)
	}
	if err := medialibrary.New[user]().AcrossTenants().Boot(nil, tenanted); err != nil {
		t.Errorf("the host lets the Media page cross the tenants, and its boot fails: %v", err)
	}
	if err := medialibrary.New[user]().WithoutMediaPage().Boot(nil, tenanted); err != nil {
		t.Errorf("the panel has no Media page, and its boot fails: %v", err)
	}
}
