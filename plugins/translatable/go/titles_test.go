package translatable_test

import (
	"context"
	"errors"
	"strconv"
	"testing"

	spatie "github.com/spatie/laravel-translatable-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"
)

type title struct {
	Title db.JSON[any] `json:"title" db:",default"`
}

func (*title) TranslatableAttributes() []string { return []string{"title"} }

func (t *title) TranslationAttribute(string) (any, error) { return t.Title.V, nil }

func (t *title) SetTranslationAttribute(_ string, value any) error {
	t.Title = db.NewJSON(value)

	return nil
}

type track struct {
	model.Model
	title

	ID int64 `json:"id"`

	Talks []talk `json:"talks,omitzero" model:"has_many"`
}

type talk struct {
	model.Model
	title

	ID      int64  `json:"id"`
	TrackID int64  `json:"track_id" db:",default"`
	Room    string `json:"room" db:",default"`

	Track *track `json:"track,omitzero" model:"belongs_to"`
}

var _ spatie.Model = (*talk)(nil)

func open[M any]() halogen.Policy[M, organizer] {
	each := func(*M) auth.Ability[organizer] { return everyone() }

	return halogen.Policy[M, organizer]{ViewAny: everyone, Create: everyone, View: each, Update: each, Delete: each}
}

func tracks() *halogen.Resource[track, organizer] {
	return panels.NewResource[track]().
		Policy(open[track]()).
		RecordTitleAttribute(func(t *track) *db.JSON[any] { return &t.Title }).
		Form(func(t *track) *form.Form { return form.New(form.NewTextInput(&t.Title).Translatable()) }).
		Table(func(t *track) *table.Table { return table.New(table.NewTextColumn(&t.Title).Translatable()) }).
		RelationManagers(panels.NewRelationManager(func(t *track) *[]talk { return &t.Talks }).
			RecordTitleAttribute(func(t *talk) *db.JSON[any] { return &t.Title }).
			Form(func(t *talk) *form.Form {
				return form.New(form.NewTextInput(&t.Title).Translatable(), form.NewTextInput(&t.Room))
			}).
			Table(func(t *talk) *table.Table { return table.New(table.NewTextColumn(&t.Room)) }))
}

func talks() *halogen.Resource[talk, organizer] {
	return panels.NewResource[talk]().
		Policy(open[talk]()).
		RecordTitleAttribute(func(t *talk) *db.JSON[any] { return &t.Title }).
		GloballySearchableAttributes(func(t *talk) []any { return []any{&t.Room} }).
		Form(func(t *talk) *form.Form {
			return form.New(
				form.NewTextInput(&t.Title).Translatable(),
				form.NewTextInput(&t.Room),
				form.NewSelect(&t.TrackID).Relationship(&t.Track, &t.Track.Title),
			)
		}).
		Table(func(t *talk) *table.Table { return table.New(table.NewTextColumn(&t.Room)) })
}

func titledApp(t *testing.T, resources ...halogen.PanelResource[organizer]) *laraveltest.Client {
	t.Helper()
	client := laraveltest.New(t, laravel.Options{
		Drivers:  []db.Driver{sqlite.Driver},
		Packages: []laravel.Package{panel(resources...)},
		Migrations: []db.Migration{{Name: "2026_12_30_000000_create_talks_table", Run: func(ctx context.Context) error {
			return errors.Join(
				schema.Create(ctx, "tracks", func(table *schema.Blueprint) {
					table.ID()
					table.JSON("title")
				}),
				schema.Create(ctx, "talks", func(table *schema.Blueprint) {
					table.ID()
					table.BigInteger("track_id")
					table.JSON("title")
					table.String("room")
				}),
			)
		}}},
	}, laraveltest.Env(map[string]string{"DATABASE_URL": "sqlite::memory:"}), laraveltest.RefreshDatabase)

	return client.ActingAs(&ada)
}

func newTalk(t *testing.T, client *laraveltest.Client, named map[string]any) (trackID, talkID string) {
	t.Helper()
	of := track{title: title{Title: db.NewJSON[any](map[string]any{"en": "Backend", "vi": "Máy chủ"})}}
	if err := model.Create(client.Context(), &of); err != nil {
		t.Fatal(err)
	}
	held := talk{title: title{Title: db.NewJSON[any](named)}, TrackID: of.ID, Room: "Lotus"}
	if err := model.Create(client.Context(), &held); err != nil {
		t.Fatal(err)
	}

	return strconv.FormatInt(of.ID, 10), strconv.FormatInt(held.ID, 10)
}

func TestARecordIsNamedByItsTitleInTheShownLocale(t *testing.T) {
	for name, test := range map[string]struct {
		named map[string]any
		want  string
	}{
		"the shown locale": {map[string]any{"en": "Queues", "vi": "Hàng đợi"}, "Hàng đợi"},
		"the fallback":     {map[string]any{"en": "Queues"}, "Queues"},
		"neither":          {map[string]any{"fr": "Files"}, ""},
	} {
		t.Run(name, func(t *testing.T) {
			client := titledApp(t, tracks(), talks())
			trackID, talkID := newTalk(t, client, test.named)

			client.Get("/admin/talks?locale=vi").AssertOK().AssertProp("records.data.0.$title", test.want)
			for _, page := range []string{"/admin/talks/" + talkID, "/admin/talks/" + talkID + "/edit"} {
				client.Get(page+"?locale=vi").AssertOK().AssertProp("record.$title", test.want)
			}
			client.GetJSON("/admin/tracks/"+trackID+"/relations/talks/"+talkID+"?locale=vi").AssertOK().
				AssertJSONPath("record.$title", test.want)
			client.Get("/admin/tracks/"+trackID+"/edit?locale=vi").AssertOK().
				AssertProp("record.$title", "Máy chủ")
		})
	}
}

func TestTheRestOfThePanelNamesARecordByTheSameTitle(t *testing.T) {
	client := titledApp(t, tracks(), talks())
	trackID, talkID := newTalk(t, client, map[string]any{"en": "Queues", "vi": "Hàng đợi"})

	client.GetJSON("/admin/global-search?search=Lotus&locale=vi").AssertOK().
		AssertJSONPath("0.results.0.title", "Hàng đợi")
	client.Get("/admin/talks/"+talkID+"/edit?locale=vi").AssertOK().
		AssertProp("optionLabels.track_id", "Máy chủ")
	client.GetJSON("/admin/talks/fields/track_id/options?locale=vi").AssertOK().
		AssertJSON([]any{map[string]any{"value": trackID, "label": "Máy chủ"}})
}

func TestATitleThatTheUserMayNotSeeStaysOut(t *testing.T) {
	nobody := func() auth.Ability[organizer] {
		return func(context.Context, *organizer) error { return auth.Deny("") }
	}
	client := titledApp(t, tracks(), talks().Form(func(t *talk) *form.Form {
		return form.New(form.NewTextInput(&t.Title).Translatable().VisibleFor(nobody), form.NewTextInput(&t.Room))
	}))
	_, talkID := newTalk(t, client, map[string]any{"en": "Queues"})

	client.Get("/admin/talks/" + talkID + "/edit").AssertOK().AssertPropMissing("record.title").AssertPropMissing("record.$title")
}

func TestAHookThatChangesTheTitleNamesTheRecord(t *testing.T) {
	client := titledApp(t, tracks(), talks().MutateBeforeFill(func(_ context.Context, data *form.FormData[talk], _ *talk) error {
		data.Set(&data.Record().Title, db.NewJSON[any](map[string]any{"en": "Changed"}))

		return nil
	}))
	_, talkID := newTalk(t, client, map[string]any{"en": "Queues", "vi": "Hàng đợi"})

	client.Get("/admin/talks/"+talkID+"/edit?locale=vi").AssertOK().AssertProp("record.$title", "Changed")
}

func TestAnEntryOfTheTitleNamesTheViewPage(t *testing.T) {
	client := titledApp(t, tracks(), talks().Infolist(func(t *talk) *entries.Infolist {
		return entries.New(entries.NewTextEntry(&t.Title).Translatable())
	}))
	_, talkID := newTalk(t, client, map[string]any{"vi": "Hàng đợi"})

	client.Get("/admin/talks/"+talkID+"?locale=vi").AssertOK().
		AssertProp("record.title", "Hàng đợi").AssertPropMissing("record.$title")
}
