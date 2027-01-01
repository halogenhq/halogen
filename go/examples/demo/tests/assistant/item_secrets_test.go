package assistant_test

import (
	"context"
	"encoding/json/v2"
	"slices"
	"strconv"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/assistant"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/mcp"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin"
	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The passwords that the tests write all start with it.
const aSecret = "s3cret"

type rekey struct{}

func (rekey) Definition(d *action.Definition[models.Meetup, struct{}]) *action.Definition[models.Meetup, struct{}] {
	return d.Undoable()
}

func (rekey) Authorize(context.Context, *models.User, *models.Meetup) error { return nil }

func (rekey) Handle(ctx context.Context, m *models.Meetup, _ *models.User, _ struct{}) (*action.Result, error) {
	return action.Success("Rekeyed."), model.Update(ctx, m, db.Values{"title": "Rekeyed", "speakers": speakersWith("s3cret-action")})
}

func speakersWith(key string) db.JSON[[]models.Speaker] {
	return db.NewJSON([]models.Speaker{{Name: "Lan", Email: &key}})
}

// secretDesk is a panel whose meetups' form takes a password in a column that the model serializes, in the items of a
// JSON list, in related records and in the one of a layout, which The Forge has no use for.
func secretDesk(t *testing.T) (*laraveltest.Client, *webtest.Client, *[]halogen.FieldChange) {
	t.Helper()
	told := &[]halogen.FieldChange{}
	open := func(any) auth.Ability[models.User] { return policies.CreateMeetup() }
	meetups := panels.NewResource[models.Meetup]().
		Restorable().
		Policy(Policy[models.Meetup]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: policies.UpdateMeetup, Delete: policies.DeleteMeetup}).
		AI(func(*models.Meetup) *ai.Access { return ai.NewReadAccess().Update() }).
		Form(func(m *models.Meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				form.NewTextInput(&m.Keywords).Password(),
				form.NewRepeater(&m.Speakers).Schema(func(s *models.Speaker) []form.Component {
					return []form.Component{form.NewTextInput(&s.Name), form.NewTextInput(&s.Email).Password()}
				}),
				form.NewHasManyRepeater(&m.AgendaItems).Schema(func(a *models.AgendaItem) []form.Component {
					return []form.Component{form.NewTextInput(&a.Title).Password().Required(), form.NewTextInput(&a.Minutes), form.NewTimePicker(&a.StartsAt).Required()}
				}),
				form.NewGroup().Relationship(&m.Venue, func(v *models.Venue) []form.Component {
					return []form.Component{form.NewTextInput(&v.City).Required(), form.NewTextInput(&v.Phone).Password(), form.NewTextInput(&v.Name).Required(), form.NewTextInput(&v.Address).Required(), form.NewTextInput(&v.CountryCode).Required(), form.NewTextInput(&v.Capacity).Required()}
				}),
			)
		}).
		Table(func(m *models.Meetup) *table.Table { return table.New(table.NewTextColumn(&m.Title)) }).
		RecordActions(action.NewRecordAction(rekey{}), action.NewDeleteAction())
	agenda := panels.NewResource[models.AgendaItem]().WithoutCreatePage().
		Policy(Policy[models.AgendaItem]{ViewAny: policies.ViewAnyMeetups, Create: policies.CreateMeetup, Update: func(a *models.AgendaItem) auth.Ability[models.User] { return open(a) }, Delete: func(a *models.AgendaItem) auth.Ability[models.User] { return open(a) }}).
		Table(func(a *models.AgendaItem) *table.Table { return table.New(table.NewTextColumn(&a.StartsAt)) })
	venues := panels.NewResource[models.Venue]().WithoutCreatePage().
		Policy(Policy[models.Venue]{ViewAny: policies.ViewAnyVenues, View: policies.ViewVenue, Create: policies.CreateVenue, Update: policies.UpdateVenue, Delete: policies.DeleteVenue}).
		Table(func(v *models.Venue) *table.Table { return table.New(table.NewTextColumn(&v.City)) })
	renderer := halogentest.NewFixtureRenderer()
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Listeners = append(options.Listeners,
			laravel.Listen(func(_ context.Context, e halogen.RecordUpdated) error {
				*told = append(*told, e.Changes...)
				return nil
			}),
			laravel.Listen(func(_ context.Context, e halogen.RecordDeleted) error {
				*told = append(*told, e.Changes...)
				return nil
			}),
			laravel.Listen(func(_ context.Context, e halogen.ActionRan) error { *told = append(*told, e.Changes...); return nil }),
		)
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("desk", policies.ViewPanel).
			Renderer(renderer).
			AccessTokens(admin.AccessTokens).
			Conversations(admin.Conversations).
			ActivityLog(admin.Activity).ActivityLogPage(policies.ViewActivity).
			Assistant(assistant.New()).
			MCP(mcp.New()).
			Resources(meetups, agenda, venues))
	}))

	return client, tests.As(t, client, models.RoleAdmin).WithoutRedirects(), told
}

// keyedMeetup is a meetup at a venue, with a programme and a password in each place of the form.
func keyedMeetup(t *testing.T, client *laraveltest.Client) models.Meetup {
	t.Helper()
	ctx := client.Context()
	meetup, err := model.Query[models.Meetup]().WhereNotNull("venue_id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	if err := model.Update(ctx, &meetup, db.Values{"keywords": new("s3cret-old"), "speakers": speakersWith("s3cret-old")}); err != nil {
		t.Fatal(err)
	}

	return meetup
}

func encoded(t *testing.T, value any) string {
	t.Helper()
	text, err := json.Marshal(value)
	if err != nil {
		t.Fatal(err)
	}

	return string(text)
}

func assertNoSecret(t *testing.T, of string, value any) {
	t.Helper()
	if text := encoded(t, value); strings.Contains(text, aSecret) {
		t.Errorf("%s: %s", of, text)
	}
}

func changeOf(t *testing.T, changes []schema.ActivityChange, field string) schema.ActivityChange {
	t.Helper()
	at := slices.IndexFunc(changes, func(c schema.ActivityChange) bool { return c.Field == field })
	if at < 0 {
		t.Fatalf("no change of %s among %s", field, encoded(t, changes))
	}

	return changes[at]
}

func isMasked(change schema.ActivityChange) bool { return change.Masked != nil && *change.Masked }

func desksTimeline(browser *webtest.Client, path string) []schema.ActivityEntry {
	return browser.Get(path).AssertOK().ReloadOnly("activity").AssertOK().Prop[[]schema.ActivityEntry]("activity.data")
}

// saveSecrets saves values beside the venue that the edit page holds.
func saveSecrets(browser *webtest.Client, path string, values map[string]any) {
	values["venue"] = browser.Get(path + "/edit").AssertOK().Prop[map[string]any]("record")["venue"]
	browser.WithHeader("If-Match", "*").PatchJSON(path, values).AssertFound()
}

func TestWhatASaveTellsOfAPasswordIsThatItChanged(t *testing.T) {
	client, browser, told := secretDesk(t)
	path := "/desk/meetups/" + strconv.FormatInt(keyedMeetup(t, client).ID, 10)

	saveSecrets(browser, path, map[string]any{"title": "Keys", "keywords": "s3cret-new", "speakers": []any{map[string]any{"name": "Mai", "email": "s3cret-new"}}})

	for _, field := range []string{"title", "keywords", "speakers"} {
		if !slices.ContainsFunc(*told, func(c halogen.FieldChange) bool { return c.Field == field }) {
			t.Errorf("the save tells %s", encoded(t, *told))
		}
	}
	assertNoSecret(t, "a listener", *told)
	entries := desksTimeline(browser, path)
	assertNoSecret(t, "the timeline", entries)
	assertNoSecret(t, "the Activity page", browser.Get("/desk/activity").AssertOK().Prop[any]("records"))
	for _, field := range []string{"keywords", "speakers"} {
		if change := changeOf(t, entries[0].Changes, field); !isMasked(change) || change.Restorable != nil {
			t.Errorf("the entry shows %s", encoded(t, change))
		}
	}

	*told = nil
	if _, err := db.Table("agenda_items").Update(client.Context(), db.Values{"confirmed": false}); err != nil {
		t.Fatal(err)
	}
	halogentest.CallAction(browser.From("/desk/meetups"), path, "delete", nil).AssertFound()
	if len(*told) == 0 {
		t.Error("the delete tells nothing")
	}
	assertNoSecret(t, "a delete's listener", *told)
}

func TestAnEntryOfAnEarlierReleaseShowsAndRestoresNoPassword(t *testing.T) {
	client, browser, _ := secretDesk(t)
	ctx := client.Context()
	path := "/desk/meetups/" + strconv.FormatInt(keyedMeetup(t, client).ID, 10)
	saveSecrets(browser, path, map[string]any{"title": "Keys", "keywords": "s3cret-new", "speakers": []any{map[string]any{"name": "Mai", "email": "s3cret-new"}}})
	entries := desksTimeline(browser, path)
	stored := []halogen.FieldChange{
		{Field: "title", Old: []byte(`"Earlier"`), New: []byte(`"Keys"`)},
		{Field: "keywords", Old: []byte(`"s3cret-old"`), New: []byte(`"s3cret-new"`)},
		{Field: "speakers", Old: []byte(`[{"name":"Lan","email":"s3cret-old"}]`), New: []byte(`[{"name":"Mai","email":"s3cret-new"}]`)},
	}
	if _, err := db.Table("activity_log").WhereEq("id", entries[0].ID).Update(ctx, db.Values{"changes": db.NewJSON(stored)}); err != nil {
		t.Fatal(err)
	}

	entries = desksTimeline(browser, path)
	assertNoSecret(t, "the timeline", entries)
	assertNoSecret(t, "the Activity page", browser.Get("/desk/activity").AssertOK().Prop[any]("records"))
	restore := strings.TrimPrefix(*entries[0].RestoreURL, "http://example.com")
	preview := browser.GetJSON(restore).AssertOK().JSON[schema.ActivityRestorePreview]()
	if len(preview.Changes) != 1 || preview.Changes[0].Field != "title" {
		t.Errorf("the restore offers %s", encoded(t, preview))
	}
	browser = browser.WithHeader("If-Match", string(*preview.Version))
	browser.PostJSON(restore, map[string]any{"fields": []string{"keywords", "speakers"}}).AssertInvalid("keywords", "speakers")
	browser.PostJSON(restore, map[string]any{"fields": []string{"title"}}).AssertFound()

	if meetup, err := model.Query[models.Meetup]().WhereEq("title", "Earlier").First(ctx); err != nil || *meetup.Keywords != "s3cret-new" || *meetup.Speakers.V[0].Email != "s3cret-new" {
		t.Errorf("the restore left %s: %v", encoded(t, meetup), err)
	}
}

func TestAnUndoKeepsTheListWhosePasswordTheActionChanged(t *testing.T) {
	client, browser, told := secretDesk(t)
	meetup := keyedMeetup(t, client)
	const list = "/desk/meetups"

	halogentest.CallAction(browser.From(list), list+"/"+strconv.FormatInt(meetup.ID, 10), "rekey", nil).AssertFound()
	assertNoSecret(t, "a listener", *told)
	browser.From(list).PostJSON(halogentest.UndoURL(t, browser.Get(list).AssertOK()), map[string]any{}).AssertFound()

	undone := client.Find[models.Meetup](meetup.ID)
	if undone.Title != meetup.Title || *undone.Speakers.V[0].Email != "s3cret-action" {
		t.Errorf("the undo left %q and %s", undone.Title, encoded(t, undone.Speakers))
	}

	// A run that changes the list alone leaves nothing to undo.
	if err := model.Update(client.Context(), &undone, db.Values{"title": "Rekeyed", "speakers": speakersWith("s3cret-old")}); err != nil {
		t.Fatal(err)
	}
	halogentest.CallAction(browser.From(list), list+"/"+strconv.FormatInt(meetup.ID, 10), "rekey", nil).AssertFound()
	shown := browser.Get(list).AssertOK()
	if len(halogentest.Toasts(t, shown)) != 1 {
		t.Error("the second run shows no toast")
	}
	halogentest.AssertNoToastAction(t, shown, "undo")
}

func TestACardSaysThatAPasswordInAListChanges(t *testing.T) {
	client, browser, _ := secretDesk(t)
	ctx := client.Context()
	manager := tests.Staff(t, ctx, models.RoleAdmin)
	meetup := keyedMeetup(t, client)
	record := browser.Get("/desk/meetups/" + strconv.FormatInt(meetup.ID, 10) + "/edit").AssertOK().Prop[map[string]any]("record")
	items := func(change func(item map[string]any)) []any {
		var changed []any
		stored, err := model.Query[models.AgendaItem]().WhereEq("meetup_id", meetup.ID).OrderBy("id").Get(ctx)
		if err != nil || len(stored) == 0 {
			t.Fatalf("the meetup has %d slots: %v", len(stored), err)
		}
		for _, slot := range stored {
			// MariaDB adds a fraction to a time, which no picker sends.
			startsAt, _, _ := strings.Cut(slot.StartsAt, ".")
			item := map[string]any{"id": slot.ID, "title": slot.Title, "minutes": slot.Minutes, "starts_at": startsAt}
			change(item)
			changed = append(changed, item)
		}
		return changed
	}
	card := func(values map[string]any) []schema.ActivityChange {
		t.Helper()
		return asksFor(t, client, manager, "update-record", map[string]any{
			"resource": "meetups", "key": meetup.ID, "version": versionOf(t, client, manager, "meetups", meetup.ID), "values": values,
		}).Changes
	}

	shown := card(map[string]any{"keywords": "s3cret-new", "speakers": []any{map[string]any{"name": "Mai", "email": "s3cret-new"}}})
	if text := encoded(t, shown); strings.Contains(text, "s3cret-old") {
		t.Errorf("the card shows %s", text)
	}
	if change := changeOf(t, shown, "speakers"); !isMasked(change) || string(change.Old) != "null" || !strings.Contains(string(change.New), "s3cret-new") {
		t.Errorf("the card shows %s", encoded(t, change))
	}

	if change := changeOf(t, card(map[string]any{"agenda_items": items(func(item map[string]any) { item["title"] = "s3cret-new" })}), "agenda_items"); !isMasked(change) {
		t.Errorf("the card of the programme's passwords shows %s", encoded(t, change))
	}
	if change := changeOf(t, card(map[string]any{"agenda_items": items(func(item map[string]any) { item["minutes"] = 7 })}), "agenda_items"); isMasked(change) || !strings.Contains(string(change.New), `"minutes":7`) {
		t.Errorf("the card of the programme's minutes shows %s", encoded(t, change))
	}

	venue, _ := record["venue"].(map[string]any)
	venue["phone"], venue["city"] = "s3cret-new", "Huế"
	shown = card(map[string]any{"venue": venue})
	if change := changeOf(t, shown, "venue.phone"); !isMasked(change) || len(shown) != 2 || string(changeOf(t, shown, "venue.city").New) != `"Huế"` {
		t.Errorf("the card of the venue shows %s", encoded(t, shown))
	}
}

func TestNoReadReturnsAPasswordsColumn(t *testing.T) {
	client, browser, _ := secretDesk(t)
	manager := tests.Staff(t, client.Context(), models.RoleAdmin)
	meetup := keyedMeetup(t, client)
	path := "/desk/meetups/" + strconv.FormatInt(meetup.ID, 10)

	for _, page := range []string{path, path + "/edit"} {
		if record := browser.Get(page).AssertOK().Prop[map[string]any]("record"); record["title"] != meetup.Title || record["keywords"] != nil {
			t.Errorf("%s shows %v", page, record["keywords"])
		}
	}
	if read := halogentest.NewMCP(t, client, "desk", "/desk/mcp", manager).Tool("get-record", map[string]any{"resource": "meetups", "key": meetup.ID}).AssertOK().
		Structured[struct {
		Attributes map[string]any `json:"attributes"`
	}](); read.Attributes["title"] != meetup.Title || read.Attributes["keywords"] != nil {
		t.Errorf("get-record answers %v", read.Attributes["keywords"])
	}

	version := func() string { return string(versionOf(t, client, manager, "meetups", meetup.ID)) }
	before := version()
	saveSecrets(browser, path, map[string]any{"title": "Kept", "keywords": ""})
	if kept := client.Find[models.Meetup](meetup.ID); *kept.Keywords != "s3cret-old" {
		t.Errorf("a blank password left %q", *kept.Keywords)
	}
	saved := version()
	// A write that moves no column but the password's.
	if _, err := db.Table("meetups").WhereEq("id", meetup.ID).Update(client.Context(), db.Values{"keywords": "s3cret-other"}); err != nil {
		t.Fatal(err)
	}
	if before == saved || saved == version() {
		t.Errorf("the versions are %s, %s and %s", before, saved, version())
	}
}

// spoken is a meetup with a password for each of its speakers.
func spoken(t *testing.T, client *laraveltest.Client) models.Meetup {
	t.Helper()
	meetup := keyedMeetup(t, client)
	speakers := []models.Speaker{{Name: "Lan", Email: new("s3cret-lan")}, {Name: "Mai", Email: new("s3cret-mai")}}
	if err := model.Update(client.Context(), &meetup, db.Values{"speakers": db.NewJSON(speakers)}); err != nil {
		t.Fatal(err)
	}

	return meetup
}

func passwordsLeft(client *laraveltest.Client, key int64) string {
	var left []string
	for _, speaker := range client.Find[models.Meetup](key).Speakers.V {
		password := "none"
		if speaker.Email != nil {
			password = *speaker.Email
		}
		left = append(left, speaker.Name+" "+password)
	}

	return strings.Join(left, ", ")
}

func TestNoReadReturnsAPasswordInAList(t *testing.T) {
	client, browser, _ := secretDesk(t)
	manager := tests.Staff(t, client.Context(), models.RoleAdmin)
	meetup := spoken(t, client)
	path := "/desk/meetups/" + strconv.FormatInt(meetup.ID, 10)

	for _, page := range []string{path, path + "/edit"} {
		record := browser.Get(page).AssertOK().Prop[map[string]any]("record")
		assertNoSecret(t, page, record)
		if speakers, _ := record["speakers"].([]any); len(speakers) != 2 {
			t.Errorf("%s shows %v", page, record["speakers"])
		}
	}
	read := halogentest.NewMCP(t, client, "desk", "/desk/mcp", manager).Tool("get-record", map[string]any{"resource": "meetups", "key": meetup.ID}).AssertOK().Structured[any]()
	assertNoSecret(t, "get-record", read)
}

func TestASaveKeepsThePasswordThatAnItemLeavesBlank(t *testing.T) {
	client, browser, _ := secretDesk(t)
	meetup := spoken(t, client)
	path := "/desk/meetups/" + strconv.FormatInt(meetup.ID, 10)
	speakers := func() []map[string]any {
		var items []map[string]any
		for _, item := range browser.Get(path + "/edit").AssertOK().Prop[map[string]any]("record")["speakers"].([]any) {
			items = append(items, item.(map[string]any))
		}
		return items
	}

	shown := speakers()
	shown[0]["name"], shown[0]["email"], shown[1]["email"] = "Lan Anh", nil, ""
	added := map[string]any{"name": "Hoa", "email": ""}
	saveSecrets(browser, path, map[string]any{"title": "Moved", "speakers": []any{shown[1], added, shown[0]}})
	if left := passwordsLeft(client, meetup.ID); left != "Mai s3cret-mai, Hoa none, Lan Anh s3cret-lan" {
		t.Errorf("the save left %s", left)
	}
	if text := encoded(t, client.Find[models.Meetup](meetup.ID).Speakers); strings.Contains(text, "_key") {
		t.Errorf("the column holds %s", text)
	}

	shown = speakers()
	shown[2]["email"] = "s3cret-new"
	saveSecrets(browser, path, map[string]any{"title": "Changed", "speakers": []any{shown[0], shown[2]}})
	if left := passwordsLeft(client, meetup.ID); left != "Mai s3cret-mai, Lan Anh s3cret-new" {
		t.Errorf("the save left %s", left)
	}

	// An item without its key, or with one of an item that changed since, loses its password only once it says so.
	venue := browser.Get(path + "/edit").AssertOK().Prop[map[string]any]("record")["venue"]
	save := func(items ...any) *webtest.Response {
		return browser.WithHeader("If-Match", "*").PatchJSON(path, map[string]any{"title": "Lost", "venue": venue, "speakers": items})
	}
	save(map[string]any{"name": "Mai"}).AssertInvalid("speakers")
	save(map[string]any{"name": "Mai", "email": nil, "_key": "another"}).AssertInvalid("speakers")
	if left := passwordsLeft(client, meetup.ID); left != "Mai s3cret-mai, Lan Anh s3cret-new" {
		t.Errorf("the refused saves left %s", left)
	}
	save(map[string]any{"name": "Mai", "email": nil}).AssertFound()
	if left := passwordsLeft(client, meetup.ID); left != "Mai none" {
		t.Errorf("the save left %s", left)
	}
}
