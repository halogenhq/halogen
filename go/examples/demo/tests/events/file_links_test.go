package events

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strings"
	"testing"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/storage"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/ability"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

type rehearsal struct {
	ID        int64            `json:"id"`
	Title     string           `json:"title"`
	StreamURL *string          `json:"stream_url"`
	Speakers  []models.Speaker `json:"speakers"`
}

type stage struct {
	Photos  []string    `json:"photos"`
	Meetups []rehearsal `json:"meetups"`
}

// A script reads a file as an address, and sends it back in a list to keep the file. The Forge has no private file in
// a list, so the resources and the policy are this test's.
func TestAScriptReadsAFileAsAnAddressAndSendsItBack(t *testing.T) {
	view := ability.NewRecord("RehearsalPolicy", "view", func(_ context.Context, _ *models.User, meetup *models.Meetup) error {
		return auth.Allow(!strings.HasPrefix(meetup.Title, "Closed"))
	})
	private := func(m *models.Meetup) []form.Component {
		return []form.Component{
			form.NewTextInput(&m.Title),
			form.NewFileUpload(&m.StreamURL).Disk("local"),
			form.NewRepeater(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
				return []form.Component{form.NewTextInput(&s.Name), form.NewFileUpload(&s.Headshot).Disk("local")}
			}),
		}
	}
	client := feed(t,
		panels.NewResource[models.Meetup]().Slug("rehearsals").
			Policy(Policy[models.Meetup]{Owner: "RehearsalPolicy", ViewAny: policies.ViewAnyMeetups, View: view, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
			WithoutCreatePage().
			Form(func(m *models.Meetup) *form.Form { return form.New(private(m)...) }).
			Table(func(m *models.Meetup) *table.Table {
				return table.New(table.NewTextColumn(&m.Title), table.NewImageColumn(&m.CancellationReason).Alt("Contract").Disk("local"))
			}).
			API(func(*models.Meetup) *api.Access { return api.NewReadAccess().Update() }),
		panels.NewResource[models.Venue]().Slug("stages").
			Policy(Policy[models.Venue]{ViewAny: policies.ViewAnyVenues, View: policies.ViewVenue, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue}).
			WithoutCreatePage().
			Form(func(v *models.Venue) *form.Form {
				return form.New(
					form.NewTextInput(&v.Name).Required(),
					form.NewFileUpload(&v.Photos).Disk("public"),
					form.NewHasManyRepeater(&v.Meetups).Schema(private),
				)
			}).
			Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.Name)) }).
			API(func(*models.Venue) *api.Access { return api.NewReadAccess().Update() }),
	)
	ctx := client.Context()
	kept := func(path string) string {
		if err := storage.Use("local").Put(ctx, path, []byte(path)); err != nil {
			t.Fatal(err)
		}
		return path
	}
	venue := &models.Venue{Name: "Town Hall", City: "Hanoi", CountryCode: "VN", Photos: db.NewJSON([]string{"halls/a.png"})}
	if err := model.Create(ctx, venue); err != nil {
		t.Fatal(err)
	}
	created := map[string]*models.Meetup{}
	for _, title := range []string{"Open", "Closed"} {
		meetup := &models.Meetup{
			Title: title, StartsAt: time.Now().Add(time.Hour), VenueID: &venue.ID, StreamURL: new(kept(title + "/plan.png")), CancellationReason: new(kept(title + "/contract.png")),
			Speakers: db.NewJSON([]models.Speaker{{Name: "Lan", Headshot: new(kept(title + "/lan.png"))}, {Name: "Minh", Headshot: new(kept(title + "/minh.png"))}}),
		}
		if err := model.Create(ctx, meetup); err != nil {
			t.Fatal(err)
		}
		created[title] = meetup
	}
	held := func(title string) string {
		meetup := client.Find[models.Meetup](created[title].ID)
		files := []string{"none"}
		if meetup.StreamURL != nil {
			files[0] = *meetup.StreamURL
		}
		for _, speaker := range meetup.Speakers.V {
			files = append(files, speaker.Name+" "+*speaker.Headshot)
		}
		return strings.Join(files, ", ")
	}
	open, closed := held("Open"), held("Closed")
	script := halogentest.NewAPI(t, client, "feed", "/feed/api", tests.Staff(t, ctx, models.RoleEditor)).Scopes(ai.ScopeRead, ai.ScopeWrite)
	bytes := func(link string) string {
		_, path, ok := strings.Cut(link, "/feed/api")
		if !ok || !strings.HasPrefix(link, "http") {
			t.Fatalf("%q is no address of the API", link)
		}
		client.Get("/feed/api" + path).AssertUnauthorized()
		return script.Request(http.MethodGet, path, nil).AssertOK().Body
	}
	send := func(resource string, key int64, body any) *webtest.Response {
		return script.WithHeader("If-Match", script.Get(resource, key).AssertOK().Header.Get("ETag")).Patch(resource, key, body)
	}

	type listed struct {
		Title              string  `json:"title"`
		CancellationReason *string `json:"cancellation_reason"`
	}
	rows := script.Index("rehearsals?per_page=100").AssertOK().JSON[struct {
		Data []listed `json:"data"`
	}]().Data
	if !slices.ContainsFunc(rows, func(row listed) bool { return row.Title == "Open" }) {
		t.Fatalf("the list lacks the open meetup: %v", rows)
	}
	for _, row := range rows {
		if row.Title != "Open" {
			if row.CancellationReason != nil {
				t.Errorf("the list shows %s of a record that the script may not view", *row.CancellationReason)
			}
		} else if got := bytes(*row.CancellationReason); got != "Open/contract.png" {
			t.Errorf("the list's link gives %q", got)
		}
	}

	read := script.Get("stages", venue.ID).AssertOK().JSON[stage]()
	if len(read.Photos) != 1 || !strings.HasSuffix(read.Photos[0], "/storage/halls/a.png") {
		t.Errorf("the public photos read as %v", read.Photos)
	}
	at := slices.IndexFunc(read.Meetups, func(meetup rehearsal) bool { return meetup.Title == "Open" })
	shown, hidden := read.Meetups[at], read.Meetups[1-at]
	if got := bytes(*shown.StreamURL); got != "Open/plan.png" {
		t.Errorf("the related record's link gives %q", got)
	}
	if got := bytes(*shown.Speakers[1].Headshot); got != "Open/minh.png" {
		t.Errorf("the speaker's link gives %q", got)
	}
	if hidden.StreamURL != nil || hidden.Speakers[0].Headshot != nil {
		t.Errorf("a related record that the script may not view shows its files: %+v", hidden)
	}
	script.Request(http.MethodGet, "/stages/"+itoa(venue.ID)+"/files/meetups."+itoa(int64(1-at))+".stream_url", nil).AssertNotFound()

	// The hidden record's own list can't say which speaker keeps which photo, and the rest of what was read comes back.
	send("stages", venue.ID, read).AssertUnprocessable()
	back := func(meetups ...rehearsal) map[string]any {
		var sent []map[string]any
		for _, meetup := range meetups {
			encoded, err := json.Marshal(meetup)
			if err != nil {
				t.Fatal(err)
			}
			var item map[string]any
			if err := json.Unmarshal(encoded, &item); err != nil {
				t.Fatal(err)
			}
			if meetup.Title != "Open" {
				delete(item, "speakers")
			}
			sent = append(sent, item)
		}
		return map[string]any{"meetups": sent}
	}
	send("stages", venue.ID, back(hidden, shown)).AssertOK()
	if got := held("Open"); got != open {
		t.Errorf("the open meetup holds %s", got)
	}
	if got := held("Closed"); got != closed {
		t.Errorf("the closed meetup holds %s", got)
	}

	// An address stands for its file in any item of its field, and in no other.
	own := script.Get("rehearsals", created["Open"].ID).AssertOK().JSON[rehearsal]()
	list := func(first, second *string) map[string]any {
		return map[string]any{"speakers": []map[string]any{{"name": "Minh", "headshot": first}, {"name": "Lan", "headshot": second}}}
	}
	send("rehearsals", created["Open"].ID, list(own.Speakers[1].Headshot, own.Speakers[0].Headshot)).AssertOK()
	if got := held("Open"); got != "Open/plan.png, Minh Open/minh.png, Lan Open/lan.png" {
		t.Errorf("the open meetup holds %s", got)
	}
	for name, link := range map[string]*string{
		"another field":  own.StreamURL,
		"another record": shown.Speakers[0].Headshot,
		"a path past it": new(*own.Speakers[0].Headshot + ".0"),
	} {
		if errors := send("rehearsals", created["Open"].ID, list(own.Speakers[1].Headshot, link)).AssertUnprocessable().Body; !strings.Contains(errors, "headshot") {
			t.Errorf("the link of %s answers %s", name, errors)
		}
	}
	document := script.OpenAPI().AssertOK().JSON[struct {
		Components struct {
			Schemas map[string]struct {
				Properties map[string]any `json:"properties"`
			} `json:"schemas"`
		} `json:"components"`
	}]().Components.Schemas
	address := func(property any) string {
		described, _ := property.(map[string]any)
		format, _ := described["format"].(string)
		return format
	}
	record := document["rehearsals.record"].Properties
	for place, property := range map[string]any{
		"cancellation_reason of a row": document["rehearsals.row"].Properties["cancellation_reason"],
		"stream_url":                   record["stream_url"],
	} {
		if address(property) != "uri" {
			t.Errorf("the document describes %s as %v", place, property)
		}
	}
}
