// Package events tests the events desk of The Forge in Go: a meetup's guest
// speakers, a JSON list that a repeater writes, each item validated with its
// own form's rules, GitHub accounts distinct across the items, headshots
// that upload inside their item, and the View page's running order; the
// speakers' decks; the meetups' form and list; the venues, their actions, and
// the venue select's option forms.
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

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func meetup(speakers any) map[string]any {
	return map[string]any{
		"title":     "Rust Hanoi",
		"starts_at": "2027-03-04T11:00:00Z",
		"ends_at":   "2027-03-04T14:00:00Z",
		"speakers":  speakers,
	}
}

func speaker(name string) map[string]any {
	return map[string]any{"name": name, "topic": "Async Rust", "minutes": 30, "keynote": false}
}

func fieldErrors(t *testing.T, response *webtest.Response) map[string][]string {
	t.Helper()
	response.AssertUnprocessable()

	return response.JSON[struct {
		Errors map[string][]string `json:"errors"`
	}]().Errors
}

func errorNames(t *testing.T, response *webtest.Response) []string {
	t.Helper()

	return slices.Sorted(maps.Keys(fieldErrors(t, response)))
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
	page := halogentest.ReadFormPage(t, tests.As(t, client, models.RoleModerator).Get("/admin/forge/meetups/create").AssertOK())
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
	keynote, _ := children[4].(map[string]any)
	if hidden, _ := keynote["hiddenWhen"].(map[string]any); hidden["field"] != "../kind" || hidden["value"] != "social" {
		t.Errorf("a speaker's keynote is hidden when %v", keynote["hiddenWhen"])
	}
	// An icon alone on a phone, so that the speaker's name keeps the item's header.
	if actions, _ := speakers["extraItemActions"].([]any); len(actions) != 1 || actions[0].(map[string]any)["icon"] != "mail" {
		t.Errorf("an item's extra actions are %v", speakers["extraItemActions"])
	}
}

func TestARepeaterWritesItsItemsInOrderAndTheEditPageShowsThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	organiser := tests.As(t, client, models.RoleModerator)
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
	reordered := client.Find[models.Meetup](saved.ID)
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

func TestTheListOfSpeakersIsValidatedBesideItsItems(t *testing.T) {
	organiser := tests.As(t, tests.New(t), models.RoleModerator)
	// The list's own rules, and an item that isn't an object.
	nine := make([]any, 9)
	for i := range nine {
		nine[i] = speaker("Linh")
	}
	if got := errorNames(t, organiser.PostJSON("/admin/forge/meetups", meetup(nine))); !slices.Equal(got, []string{"speakers"}) {
		t.Errorf("nine speakers fail %v", got)
	}
	// Far more fields than Laravel's own limit of 1,000, up to the items that the repeater processes.
	long := slices.Repeat([]any{speaker("Linh")}, 500)
	if got := errorNames(t, organiser.PostJSON("/admin/forge/meetups", meetup(long))); !slices.Equal(got, []string{"speakers"}) {
		t.Errorf("500 speakers fail %v", got)
	}
	crowded, create := meetup(append(long, speaker("Minh"))), "/admin/forge/meetups/create"
	organiser.WithPrecognition().PostJSON("/admin/forge/meetups", crowded).AssertStatus(http.StatusRequestEntityTooLarge).AssertSee("processes at most 500 items")
	// A save goes back to its form with the error, as any write that fails for the user does.
	organiser.WithoutRedirects().From(create).PostJSON("/admin/forge/meetups", crowded).AssertRedirect(create)
	halogentest.AssertNotified(t, organiser.Get(create).AssertOK(), schema.StatusDanger, "The `speakers` field processes at most 500 items.")
	if got := errorNames(t, organiser.PostJSON("/admin/forge/meetups", meetup([]any{"Linh"}))); !slices.Equal(got, []string{"speakers.0"}) {
		t.Errorf("a speaker that isn't an object fails %v", got)
	}
}

func TestTwoSpeakersCanNotShareAGitHubAccount(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	invalid := tests.As(t, client, models.RoleModerator).PostJSON("/admin/forge/meetups", meetup([]any{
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
	if got := fieldErrors(t, invalid)["speakers.3.github"]; !slices.Equal(got, []string{"Trường tài khoản GitHub có giá trị trùng lặp."}) {
		t.Errorf("the fourth speaker's account fails %v", got)
	}
	if meetups(t, ctx) != 0 {
		t.Error("a duplicate account wrote the meetup")
	}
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

func portrait(browser *webtest.Client, resource, path string) string {
	return browser.WithHeader("Accept", "application/json").
		Upload("/admin/forge/uploads?"+url.Values{"resource": {resource}, "field": {path}}.Encode(), nil, webtest.FakeImage("file", "portrait.png", 64, 64)).
		AssertOK().
		JSON[map[string]string]()["token"]
}

func TestASpeakersHeadshotUploadsInsideItsItem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	admin := tests.As(t, client, models.RoleAdmin)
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
	unchanged := client.Find[models.Meetup](saved.ID)
	if unchanged.Speakers.V[1].Headshot != nil {
		t.Errorf("a forged headshot reached Grace: %v", *unchanged.Speakers.V[1].Headshot)
	}
}

func TestTheViewPageShowsTheSpeakersAsARunningOrder(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	meetup, _ := programme(t, ctx, "Rust Hanoi")
	lineup := []models.Speaker{
		{Name: "Linh", Topic: "Async Rust", Minutes: 30, Keynote: true, Email: new("linh@example.com")},
		{Name: "Grace", Topic: "Async Rust", Minutes: 30},
	}
	if err := model.Update(ctx, &meetup, db.Values{"speakers": db.NewJSON(lineup)}); err != nil {
		t.Fatal(err)
	}

	tests.As(t, client, models.RoleModerator).Get(meetupURL(meetup)).AssertOK().
		AssertProp("resource.infolist.components.14.component", "RepeatableEntry").
		AssertProp("resource.infolist.components.14.name", "speakers").
		AssertProp("resource.infolist.components.14.table.0.label", "Diễn giả").
		AssertProp("resource.infolist.components.14.table.3.hiddenHeaderLabel", true).
		AssertProp("resource.infolist.components.14.children.3.iconOnly", true).
		AssertProp("record.speakers.0.values.name", "Linh").
		AssertProp("record.speakers.0.values.keynote", true).
		AssertProp("record.speakers.1.values.name", "Grace").
		AssertProp("record.speakers.1.values.minutes", 30).
		// A row holds what its cells show, never the speaker's email.
		AssertPropMissing("record.speakers.0.values.email")
}
