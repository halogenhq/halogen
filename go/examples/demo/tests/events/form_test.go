package events

import (
	"context"
	"maps"
	"net/http"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/eventtest"
	"go.laravel.com/httpclienttest"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// input is a save of a meetup called title that runs from 11:00 to 14:00
// UTC on the tests' day, with fields besides.
func input(title string, fields map[string]any) map[string]any {
	body := map[string]any{"title": title, "starts_at": "2027-03-04T11:00:00Z", "ends_at": "2027-03-04T14:00:00Z"}
	maps.Copy(body, fields)

	return body
}

func saved(t *testing.T, ctx context.Context, title string) models.Meetup {
	t.Helper()
	meetup, err := model.Query[models.Meetup]().WhereEq("title", title).First(ctx)
	if err != nil {
		t.Fatalf("the meetup %q isn't saved: %v", title, err)
	}

	return meetup
}

func TestTestStreamSaysWhetherAnOnlineMeetupsStreamAnswers(t *testing.T) {
	client := tests.New(t)
	moderator := tests.As(t, client, models.RoleModerator)
	stream := httpclienttest.New(client).Respond("live.theforge.example/*", httpclienttest.NewSequence(httpclienttest.Status(200), httpclienttest.Status(503)))
	meetups := halogentest.ResourceAt("/admin/forge/meetups")
	online := map[string]any{"online": true, "stream_url": "https://live.theforge.example/rust"}

	meetups.FormAction("test-stream", online).Send(t, moderator).
		AssertNotification(schema.StatusSuccess, "Buổi phát trực tiếp có phản hồi.")
	meetups.FormAction("test-stream", online).Send(t, moderator).
		AssertNotification(schema.StatusWarning, "Buổi phát trực tiếp không phản hồi. Hãy kiểm tra địa chỉ, hoặc bắt đầu phát.")
	stream.AssertSent(func(req *httpclienttest.Request) bool {
		return req.Method == http.MethodHead && req.URL == "https://live.theforge.example/rust"
	})

	meetups.FormAction("test-stream", map[string]any{"online": true}).Send(t, moderator).Response.AssertUnprocessable()
	stream.AssertSentCount(2)
}

func TestTheFormGroupsTheLevelsAndOrdersTheLanguages(t *testing.T) {
	page := halogentest.ReadFormPage(t, tests.As(t, tests.New(t), models.RoleModerator).Get("/admin/forge/meetups/create").AssertOK())
	level := page.Field("level")
	var groups []string
	for _, group := range level["optionGroups"].([]any) {
		groups = append(groups, group.(map[string]any)["label"].(string))
	}
	// The seeded moderator reads the magazine's catalog in Vietnamese.
	if !slices.Equal(groups, []string{"Thực hành", "Chuyên sâu"}) {
		t.Errorf("the levels are grouped under %v", groups)
	}
	// Masterclasses are by invitation.
	if disabled, _ := level["disabledOptions"].([]any); len(disabled) != 1 || disabled[0] != "masterclass" {
		t.Errorf("the levels that the form shows and doesn't offer are %v", level["disabledOptions"])
	}
	if languages := page.Field("languages"); languages["reorderable"] != true || languages["minItems"] != float64(1) || languages["maxItems"] != float64(3) {
		t.Errorf("the languages are %v", languages)
	}
	if audiences := page.Field("audiences"); audiences["bulkToggleable"] != true {
		t.Errorf("the audiences are %v", audiences)
	}
}

func TestEachInputWritesItsColumnAndTheEditPageShowsItBack(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Defaults", nil)).AssertFound()
	defaults := saved(t, ctx, "Defaults")
	if defaults.Kind != models.MeetupKindTalk || defaults.Level != models.LevelOpen || !slices.Equal(defaults.Languages.V, []string{"vi"}) {
		t.Errorf("a meetup of the defaults is a %s %s in %v", defaults.Level, defaults.Kind, defaults.Languages.V)
	}
	if defaults.Online || defaults.Paid || len(defaults.Hashtags.V) != 0 || len(defaults.Audiences.V) != 0 || defaults.Keywords != nil {
		t.Errorf("a meetup of the defaults is %+v", defaults)
	}

	// A separated tags input sends a list, which its text column joins.
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("RustConf Hanoi", map[string]any{
		"kind":                   "workshop",
		"level":                  "advanced",
		"hashtags":               []string{"rust", "async"},
		"keywords":               []string{"systems", "async rust"},
		"languages":              []string{"en", "vi"},
		"audiences":              []string{"experts", "teams"},
		"registration_closes_at": "2027-03-03T17:00:00Z",
	})).AssertFound()
	written := saved(t, ctx, "RustConf Hanoi")
	if written.Kind != models.MeetupKindWorkshop || written.Level != models.LevelAdvanced {
		t.Errorf("the meetup is a %s %s", written.Level, written.Kind)
	}
	if !slices.Equal(written.Hashtags.V, []string{"rust", "async"}) || written.Keywords == nil || *written.Keywords != "systems,async rust" {
		t.Errorf("the meetup's hashtags are %v and its keywords %v", written.Hashtags.V, written.Keywords)
	}
	if !slices.Equal(written.Languages.V, []string{"en", "vi"}) || !slices.Equal(written.Audiences.V, []models.Audience{models.AudienceExperts, models.AudienceTeams}) {
		t.Errorf("the meetup is in %v, for %v", written.Languages.V, written.Audiences.V)
	}

	moderator.Get(meetupURL(written)+"/edit").AssertOK().
		AssertProp("record.kind", "workshop").
		AssertProp("record.hashtags", []string{"rust", "async"}).
		AssertProp("record.keywords", []string{"systems", "async rust"}).
		AssertProp("record.audiences", []string{"experts", "teams"})

	moderator.WithoutRedirects().PatchJSON(meetupURL(written), input("RustConf Hanoi", map[string]any{"keywords": []string{}})).
		AssertRedirect(meetupURL(written) + "/edit")
	cleared := client.Find[models.Meetup](written.ID)
	if cleared.Keywords != nil {
		t.Errorf("the cleared keywords are %q", *cleared.Keywords)
	}
	if !slices.Equal(cleared.Hashtags.V, []string{"rust", "async"}) {
		t.Errorf("an update that leaves the hashtags out left %v", cleared.Hashtags.V)
	}
}

func TestEachInputRejectsWhatItsColumnDoesntTake(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	meetup, _ := programme(t, ctx, "Rust Hanoi")
	for _, invalid := range []struct {
		field string
		value any
	}{
		{"kind", "party"},
		{"level", "masterclass"},
		{"hashtags", "rust"},
		{"languages", []string{}},
		{"languages", []string{"vi", "en", "fr", "ja"}},
		{"languages", []string{"tlh"}},
		{"audiences", []string{"managers"}},
		{"starts_at", "next Tuesday"},
		{"ends_at", "2027-03-04T10:00:00Z"},
		{"registration_closes_at", "2027-03-04T12:00:00Z"},
	} {
		refused := moderator.PatchJSON(meetupURL(meetup), input("Rust Hanoi", map[string]any{invalid.field: invalid.value}))
		if got := errorNames(t, refused); !slices.Contains(got, invalid.field) {
			t.Errorf("%s %v fails %v", invalid.field, invalid.value, got)
		}
	}
	if unchanged := client.Find[models.Meetup](meetup.ID); unchanged.Kind != models.MeetupKindTalk || unchanged.Level != models.LevelOpen || !unchanged.StartsAt.Equal(meetup.StartsAt) {
		t.Errorf("a refused save changed the meetup: %+v", unchanged)
	}
}

func TestAGroupThatItsExpressionHidesWritesNoneOfItsFields(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("In person", map[string]any{
		"online": false, "stream_url": "not a url", "stream_key": "live_123",
	})).AssertFound()
	if inPerson := saved(t, ctx, "In person"); inPerson.StreamURL != nil || inPerson.StreamKey != nil {
		t.Errorf("the hidden group wrote the stream %v with the key %v", inPerson.StreamURL, inPerson.StreamKey)
	}

	// Streams are HTTPS links, which the error names by their validation
	// attribute.
	for _, url := range []any{nil, "http://example.com/live"} {
		refused := moderator.PostJSON("/admin/forge/meetups", input("Online", map[string]any{"online": true, "stream_url": url}))
		if got := errorNames(t, refused); !slices.Contains(got, "stream_url") {
			t.Errorf("the stream %v fails %v", url, got)
		}
	}
	insecure := fieldErrors(t, moderator.PostJSON("/admin/forge/meetups", input("Online", map[string]any{"online": true, "stream_url": "http://example.com/live"})))
	if messages := insecure["stream_url"]; len(messages) == 0 || !strings.Contains(messages[0], "địa chỉ phát trực tiếp") {
		t.Errorf("an insecure stream fails with %v", messages)
	}

	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Online", map[string]any{
		"online": true, "stream_url": "https://live.theforge.example/rust", "stream_key": "live_123",
	})).AssertFound()
	online := saved(t, ctx, "Online")
	if online.StreamURL == nil || *online.StreamURL != "https://live.theforge.example/rust" || online.StreamKey == nil || *online.StreamKey != "live_123" {
		t.Errorf("the online meetup streams at %v with the key %v", online.StreamURL, online.StreamKey)
	}
}

func TestAPriceIsOnlyForPaidEntry(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	// None, under the least, and not in whole thousands.
	for _, price := range []any{nil, 5_000, 15_500} {
		refused := moderator.PostJSON("/admin/forge/meetups", input("Workshop", map[string]any{"paid": true, "price": price}))
		if got := errorNames(t, refused); !slices.Contains(got, "price") {
			t.Errorf("the price %v fails %v", price, got)
		}
	}
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Workshop", map[string]any{"paid": true, "price": 150_000})).AssertFound()
	if workshop := saved(t, ctx, "Workshop"); workshop.Price == nil || *workshop.Price != 150_000 {
		t.Errorf("the workshop costs %v", workshop.Price)
	}

	// Free entry disables the price, which then sends nothing and writes
	// nothing.
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Social", map[string]any{"paid": false, "price": 150_000})).AssertFound()
	if social := saved(t, ctx, "Social"); social.Price != nil {
		t.Errorf("the free social costs %d", *social.Price)
	}
}

func TestSponsorsSeatsFitTheRoom(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	crowded := moderator.PostJSON("/admin/forge/meetups", input("Crowded", map[string]any{"capacity": 40, "reserved_seats": 41}))
	if got := errorNames(t, crowded); !slices.Contains(got, "reserved_seats") {
		t.Errorf("more seats for sponsors than the room holds fail %v", got)
	}
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Sponsored", map[string]any{"capacity": 40, "reserved_seats": 10})).AssertFound()
	if sponsored := saved(t, ctx, "Sponsored"); sponsored.Capacity == nil || *sponsored.Capacity != 40 || sponsored.ReservedSeats != 10 {
		t.Errorf("the sponsored meetup holds %v seats, %d for sponsors", sponsored.Capacity, sponsored.ReservedSeats)
	}

	// An unlimited meetup keeps no seats, so the field is hidden and not
	// compared.
	moderator.WithoutRedirects().PostJSON("/admin/forge/meetups", input("Open doors", map[string]any{"capacity": nil, "reserved_seats": 10})).AssertFound()
	if open := saved(t, ctx, "Open doors"); open.Capacity != nil || open.ReservedSeats != 0 {
		t.Errorf("the unlimited meetup holds %v seats, %d for sponsors", open.Capacity, open.ReservedSeats)
	}
}

func TestTheStreamKeyNeverReachesTheBrowser(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	moderator := tests.As(t, client, models.RoleModerator)
	live, _ := programme(t, ctx, "Live")
	if err := model.Update(ctx, &live, db.Values{"online": true, "stream_url": "https://live.theforge.example/live", "stream_key": "live_secret"}); err != nil {
		t.Fatal(err)
	}

	edit := moderator.Get(meetupURL(live) + "/edit").AssertOK()
	if key := halogentest.ReadFormPage(t, edit).Field("stream_key"); key["type"] != "password" {
		t.Errorf("the stream key is %v", key)
	}
	edit.AssertProp("record.stream_url", "https://live.theforge.example/live").AssertPropMissing("record.stream_key")

	events := eventtest.New(client)
	update := func(key string) {
		moderator.WithoutRedirects().PatchJSON(meetupURL(live), input("Live", map[string]any{
			"online": true, "stream_url": "https://live.theforge.example/live", "stream_key": key,
		})).AssertRedirect(meetupURL(live) + "/edit")
	}
	// A blank key keeps the secret, and a filled one replaces it.
	update("")
	if kept := client.Find[models.Meetup](live.ID); kept.StreamKey == nil || *kept.StreamKey != "live_secret" {
		t.Errorf("a blank key left %v", kept.StreamKey)
	}
	update("live_rotated")
	if rotated := client.Find[models.Meetup](live.ID); rotated.StreamKey == nil || *rotated.StreamKey != "live_rotated" {
		t.Errorf("a new key left %v", rotated.StreamKey)
	}
	halogentest.AssertWriteEvent(t, events, func(e halogen.RecordUpdated) bool {
		change, ok := e.Change("stream_key")
		return ok && string(change.Old) == `"[redacted]"` && string(change.New) == `"[redacted]"`
	})
}
