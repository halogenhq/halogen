// Package events tests the events desk of The Forge in Go: a meetup's guest
// speakers, a JSON list that a repeater writes, each item validated with its
// own form's rules, GitHub accounts distinct across the items, headshots that
// upload inside their item, and the cap on the items that a save processes;
// the speakers' decks; the venues, and the venue select's option forms.
package events

import (
	"context"
	"encoding/json/v2"
	"maps"
	"net/http"
	"net/url"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"

	"demo/admin"
	"demo/models"
	"demo/tests"
)

// staff returns the seeded staff member who first took role.
func staff(t *testing.T, client *laraveltest.Client, role models.Role) *models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("role", role).OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return &user
}

// moderator returns a browser of the seeded moderator, who runs the
// meetups.
func moderator(t *testing.T, client *laraveltest.Client) *webtest.Client {
	return halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "moderator")
}

// meetup returns the input of a meetup titled Rust Hanoi with speakers.
func meetup(speakers any) map[string]any {
	return map[string]any{
		"title":     "Rust Hanoi",
		"starts_at": "2027-03-04T11:00:00Z",
		"ends_at":   "2027-03-04T14:00:00Z",
		"speakers":  speakers,
	}
}

// speaker returns the input of a speaker named name.
func speaker(name string) map[string]any {
	return map[string]any{"name": name, "topic": "Async Rust", "minutes": 30, "keynote": false}
}

// errors returns a 422's errors, by field.
func errors(t *testing.T, response *webtest.Response) map[string][]string {
	t.Helper()
	response.AssertUnprocessable()

	return response.JSON[struct {
		Errors map[string][]string `json:"errors"`
	}]().Errors
}

// errorNames returns the fields of a 422's errors, sorted.
func errorNames(t *testing.T, response *webtest.Response) []string {
	t.Helper()

	return slices.Sorted(maps.Keys(errors(t, response)))
}

func meetups(t *testing.T, ctx context.Context) int {
	t.Helper()
	count, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return count
}

func TestARepeaterDescribesItsItemFormToThePage(t *testing.T) {
	client := tests.New(t)
	page := halogentest.ReadFormPage(t, moderator(t, client).Get("/admin/forge/meetups/create").AssertOK())
	speakers := page.Field("speakers")
	if speakers["component"] != "Repeater" || speakers["itemNumbers"] != true || speakers["itemLabel"] != "name" {
		t.Errorf("the speakers are %v", speakers)
	}
	children, _ := speakers["children"].([]any)
	if len(children) != 7 {
		t.Fatalf("a speaker's form has %d fields", len(children))
	}
	if github, _ := children[3].(map[string]any); github["prefix"] != "github.com/" || github["label"] != "GitHub" {
		t.Errorf("a speaker's GitHub account is %v", github)
	}
	if actions, _ := speakers["extraItemActions"].([]any); len(actions) != 1 {
		t.Errorf("an item's extra actions are %v", speakers["extraItemActions"])
	}
}

func TestARepeaterWritesItsItemsInOrderAndTheEditPageShowsThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	organiser := moderator(t, client)
	keynote := map[string]any{"name": "Linh", "topic": "Async Rust", "minutes": 30, "keynote": true, "email": "linh@example.com", "github": "linh-tran"}
	organiser.WithoutRedirects().PostJSON("/admin/forge/meetups", meetup([]any{keynote, speaker("Grace")})).AssertFound()
	saved, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if got := saved.Speakers.V; len(got) != 2 || got[0].Name != "Linh" || *got[0].GitHub != "linh-tran" || got[1].Name != "Grace" || got[1].GitHub != nil {
		t.Errorf("the meetup holds %+v", got)
	}

	edit := "/admin/forge/meetups/" + itoa(saved.ID)
	organiser.Get(edit+"/edit").AssertOK().
		AssertProp("record.speakers.0.name", "Linh").
		AssertProp("record.speakers.0.github", "linh-tran").
		AssertProp("record.speakers.1.name", "Grace")

	// A reordered list, whose items send a key their form doesn't hold and a
	// number as text.
	organiser.WithoutRedirects().PatchJSON(edit, meetup([]any{
		map[string]any{"name": "Grace", "topic": "Compilers", "minutes": "45", "keynote": false, "admin": true},
		map[string]any{"name": "Linh", "topic": "Engines", "minutes": 20, "keynote": true, "email": "linh@example.com"},
	})).AssertRedirect(edit + "/edit")
	reordered, err := model.Find[models.Meetup](ctx, saved.ID)
	if err != nil {
		t.Fatal(err)
	}
	var order []string
	for _, s := range reordered.Speakers.V {
		order = append(order, s.Name+" "+itoa(int64(s.Minutes)))
	}
	if !slices.Equal(order, []string{"Grace 45", "Linh 20"}) {
		t.Errorf("the speakers are %v", order)
	}
	var stored []map[string]any
	if err := json.Unmarshal(must(json.Marshal(reordered.Speakers.V)), &stored); err != nil || stored[0]["admin"] != nil {
		t.Errorf("a key that no field of the item holds reached the record: %v", stored)
	}
}

func TestEachItemIsValidatedOnItsOwnAndItsErrorsNameIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	organiser := moderator(t, client)
	invalid := organiser.PostJSON("/admin/forge/meetups", meetup([]any{
		map[string]any{"name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false},
		map[string]any{"name": "", "topic": "Compilers", "minutes": 45, "keynote": true},
		map[string]any{"name": "Minh", "topic": "Kernels", "minutes": 500, "keynote": false, "github": "minh.nguyen"},
	}))
	if got := errorNames(t, invalid); !slices.Equal(got, []string{"speakers.1.email", "speakers.1.name", "speakers.2.github", "speakers.2.minutes"}) {
		t.Errorf("the errors name %v", got)
	}
	if got := errors(t, invalid)["speakers.1.name"]; !slices.Equal(got, []string{"The name field is required."}) {
		t.Errorf("the second speaker's name fails %v", got)
	}
	if meetups(t, ctx) != 0 {
		t.Error("an invalid speaker wrote the meetup")
	}

	// The list's own rules, and an item that isn't an object.
	nine := make([]any, 9)
	for i := range nine {
		nine[i] = speaker("Linh")
	}
	if got := errorNames(t, organiser.PostJSON("/admin/forge/meetups", meetup(nine))); !slices.Equal(got, []string{"speakers"}) {
		t.Errorf("nine speakers fail %v", got)
	}
	if got := errorNames(t, organiser.PostJSON("/admin/forge/meetups", meetup([]any{"Linh"}))); !slices.Equal(got, []string{"speakers.0"}) {
		t.Errorf("a speaker that isn't an object fails %v", got)
	}
}

func TestMoreSpeakersThanTheRequestCarriesAreA413(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	list := make([]any, 501)
	for i := range list {
		list[i] = speaker("Linh")
	}
	// Laravel's limit of a request's fields answers before the repeater's
	// own cap of 500 items, which a list of four fields an item passes.
	moderator(t, client).PostJSON("/admin/forge/meetups", meetup(list)).AssertStatus(http.StatusRequestEntityTooLarge)
	if meetups(t, ctx) != 0 {
		t.Error("a list past the limit wrote the meetup")
	}
}

func TestTwoSpeakersCanNotShareAGitHubAccount(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	invalid := moderator(t, client).PostJSON("/admin/forge/meetups", meetup([]any{
		map[string]any{"name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "github": "linh-tran"},
		map[string]any{"name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "github": nil},
		map[string]any{"name": "Minh", "topic": "Kernels", "minutes": 30, "keynote": false, "github": ""},
		map[string]any{"name": "Lan", "topic": "Parsers", "minutes": 30, "keynote": false, "github": "linh-tran"},
	}))
	// The later speaker holds the duplicate; speakers without an account
	// don't count.
	if got := errorNames(t, invalid); !slices.Equal(got, []string{"speakers.3.github"}) {
		t.Errorf("the errors name %v", got)
	}
	if got := errors(t, invalid)["speakers.3.github"]; !slices.Equal(got, []string{"The GitHub account field has a duplicate value."}) {
		t.Errorf("the fourth speaker's account fails %v", got)
	}
	if meetups(t, ctx) != 0 {
		t.Error("a duplicate account wrote the meetup")
	}
}

func TestTheCommunityTeamRunsTheMeetupsThatTheNewsroomReads(t *testing.T) {
	client := tests.New(t)
	halogentest.AssertResourceSmoke(t, client, "admin", admin.Meetups(), staff(t, client, models.RoleModerator), func(ctx context.Context) (*models.Meetup, error) {
		starts := time.Now().Add(72 * time.Hour).Truncate(time.Hour)
		meetup := models.Meetup{Title: "Smoke", StartsAt: starts, EndsAt: new(starts.Add(2 * time.Hour))}
		return &meetup, model.Create(ctx, &meetup)
	}, staff(t, client, models.RoleAuthor), staff(t, client, models.RoleViewer))
}

func itoa(n int64) string {
	return string(must(json.Marshal(n)))
}

func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}

	return value
}

// portrait uploads a portrait for the field at path of the resource's
// create form, as browser, and returns its token.
func portrait(browser *webtest.Client, resource, path string) string {
	return browser.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads", url.Values{"resource": {resource}, "field": {path}}, webtest.FakeImage("file", "portrait.png", 64, 64)).
		AssertOK().
		JSON[map[string]string]()["token"]
}

func TestASpeakersHeadshotUploadsInsideItsItem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "admin")
	headshot := portrait(admin, "meetups", "speakers.headshot")
	linh := map[string]any{"name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "headshot": headshot}
	grace := map[string]any{"name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "headshot": nil}
	admin.WithoutRedirects().PostJSON("/admin/forge/meetups", meetup([]any{linh, grace})).AssertFound()

	saved, err := model.Query[models.Meetup]().WhereEq("title", "Rust Hanoi").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	path := saved.Speakers.V[0].Headshot
	if path == nil || !strings.HasPrefix(*path, "speakers/") || !strings.HasSuffix(*path, ".png") {
		t.Fatalf("Linh's headshot is %v", path)
	}
	client.Disk("public").AssertExists(*path)
	if saved.Speakers.V[1].Headshot != nil {
		t.Errorf("Grace's headshot is %v", *saved.Speakers.V[1].Headshot)
	}

	// The edit page previews it from its public URL, under the item field's
	// path.
	edit := "/admin/forge/meetups/" + itoa(saved.ID)
	urls := admin.Get(edit + "/edit").AssertOK().Prop[map[string]map[string]string]("fileUrls")
	if preview := urls["speakers.headshot"][*path]; !strings.HasSuffix(preview, *path) {
		t.Errorf("the headshot's URL is %q, of %v", preview, urls)
	}

	// A token uploaded for the items of another list, or a path the record
	// doesn't hold, fills no headshot.
	logo := portrait(admin, "issues", "sections.sponsor.logo")
	for _, forged := range []string{logo, "speakers/someone-else.png"} {
		linh["headshot"], grace["headshot"] = *path, forged
		if names := errorNames(t, admin.PatchJSON(edit, meetup([]any{linh, grace}))); !slices.Equal(names, []string{"speakers.1.headshot"}) {
			t.Errorf("a forged headshot %s fails %v", forged, names)
		}
	}
	unchanged, err := model.Find[models.Meetup](ctx, saved.ID)
	if err != nil {
		t.Fatal(err)
	}
	if unchanged.Speakers.V[1].Headshot != nil {
		t.Errorf("a forged headshot reached Grace: %v", *unchanged.Speakers.V[1].Headshot)
	}
}
