package translatable_test

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"net/url"
	"reflect"
	"slices"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-translatable-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/queue"
	"go.laravel.com/queuetest"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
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

	ID    int64         `json:"id"`
	Notes *db.JSON[any] `json:"notes"`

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

type topic struct {
	model.Model
	title

	ID       int64  `json:"id"`
	ParentID *int64 `json:"parent_id"`

	Parent *topic `json:"parent,omitzero" model:"belongs_to"`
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

	return newAppOf(t, resources...).ActingAs(&ada)
}

func createTalks(ctx context.Context) error {
	// The search folds accents with it.
	if db.From(ctx).Dialect() == db.Postgres {
		if _, err := db.Exec(ctx, "CREATE EXTENSION IF NOT EXISTS unaccent"); err != nil {
			return err
		}
	}

	return errors.Join(
		schema.Create(ctx, "tracks", func(table *schema.Blueprint) {
			table.ID()
			table.JSON("title")
			table.JSON("notes").Nullable()
		}),
		schema.Create(ctx, "talks", func(table *schema.Blueprint) {
			table.ID()
			table.BigInteger("track_id")
			table.JSON("title")
			table.String("room")
		}),
		schema.Create(ctx, "topics", func(table *schema.Blueprint) {
			table.ID()
			table.JSON("title")
			table.BigInteger("parent_id").Nullable()
		}),
	)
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

func topics() *halogen.Resource[topic, organizer] {
	return panels.NewResource[topic]().
		Policy(open[topic]()).
		RecordTitleAttribute(func(t *topic) *db.JSON[any] { return &t.Title }).
		GloballySearchableAttributes(func(t *topic) []any { return []any{&t.Title} }).
		Form(func(t *topic) *form.Form {
			return form.New(
				form.NewTextInput(&t.Title).Translatable(),
				form.NewTreeSelect(&t.ParentID, &t.Parent, &t.Parent.Title, &t.Parent.ParentID),
			)
		}).
		Table(func(t *topic) *table.Table { return table.New(table.NewTextColumn(&t.ID)) })
}

func TestATranslatedTitleSortsAndSearchesAsATranslatedColumnOfTheList(t *testing.T) {
	client := titledApp(t, tracks(), talks().Table(func(t *talk) *table.Table {
		return table.New(table.NewTextColumn(&t.Room)).
			Groups(table.NewGroup(&t.Track.Title)).
			Filters(table.NewRelationshipSelectFilter(&t.Track, &t.Track.Title))
	}), topics())
	for _, named := range []map[string]any{
		{"en": "Alpha", "vi": "Zebra"},
		{"en": "Zulu", "vi": "bộ", "fr": "Trait"},
		{"en": "Beta"},
	} {
		of := track{title: title{Title: db.NewJSON[any](named)}}
		if err := errors.Join(model.Create(client.Context(), &of), model.Create(client.Context(), &topic{title: of.title})); err != nil {
			t.Fatal(err)
		}
		if err := model.Create(client.Context(), &talk{title: of.title, TrackID: of.ID, Room: "Lotus"}); err != nil {
			t.Fatal(err)
		}
	}

	for _, options := range []string{"/admin/talks/fields/track_id/options?locale=vi", "/admin/topics/fields/parent_id/options?locale=vi"} {
		assertLabels(t, client.GetJSON(options), "bộ", "Zebra", "Beta")
	}
	for search, want := range map[string][]string{"ZEB": {"Zebra"}, "bộ": {"bộ"}, "beta": {"Beta"}, "trait": {}} {
		assertLabels(t, client.GetJSON("/admin/talks/fields/track_id/options?locale=vi&search="+url.QueryEscape(search)), want...)
	}
	assertLabels(t, client.GetJSON("/admin/global-search?locale=vi&search=trait"))
	client.GetJSON("/admin/global-search?locale=vi&search=beta").AssertOK().AssertJSONPath("0.results.0.title", "Beta")

	grouped := client.Get("/admin/talks?group=track__title&locale=vi").AssertOK()
	for i, want := range []string{"bộ", "Zebra", "Beta"} {
		grouped.AssertProp("groups."+strconv.Itoa(i)+".title", want)
	}
}

func TestTheBootRefusesARelatedColumnThatTheListCantRead(t *testing.T) {
	for want, resource := range map[string]*halogen.Resource[talk, organizer]{
		"can't sort by the track__title column, which may hold NULL": talks().Table(func(t *talk) *table.Table {
			return table.New(table.NewTextColumn(&t.Track.Title).Sortable()).CursorPaginate()
		}),
		"searches the JSON column track__notes, which the panel's translation driver doesn't translate": talks().Table(func(t *talk) *table.Table {
			return table.New(table.NewTextColumn(&t.Track.Notes).Searchable())
		}),
	} {
		_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel(tracks(), resource)}})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("the boot says %v, not %q", err, want)
		}
	}
}

func assertLabels(t *testing.T, response *webtest.Response, want ...string) {
	t.Helper()
	var items []map[string]any
	if err := json.Unmarshal([]byte(response.AssertOK().Body), &items); err != nil {
		t.Fatal(err)
	}
	labels := make([]string, len(items))
	for i, item := range items {
		labels[i] = fmt.Sprint(item["label"])
	}
	if !slices.Equal(labels, want) {
		t.Errorf("the labels are %q, not %q", labels, want)
	}
}

func TestATranslatedColumnOfARelatedRecordShowsSortsAndSearchesInTheShownLocale(t *testing.T) {
	client := titledApp(t,
		panels.NewResource[track]().
			Policy(open[track]()).
			Table(func(t *track) *table.Table {
				return table.New(table.NewTextColumn(&t.ID), table.NewRelationshipTextColumn(&t.Talks, func(t *talk) *db.JSON[any] { return &t.Title }).Searchable())
			}).
			Infolist(func(t *track) *entries.Infolist {
				return entries.New(entries.NewRelationshipTextEntry(&t.Talks, func(t *talk) *db.JSON[any] { return &t.Title }))
			}),
		panels.NewResource[talk]().
			Policy(open[talk]()).
			GloballySearchableAttributes(func(t *talk) []any { return []any{&t.Track.Title} }).
			Form(func(t *talk) *form.Form { return form.New(form.NewTextInput(&t.Title).Translatable()) }).
			Table(func(t *talk) *table.Table {
				return table.New(table.NewTextColumn(&t.Track.Title).Sortable().Searchable().SearchableIndividually())
			}).
			Infolist(func(t *talk) *entries.Infolist { return entries.New(entries.NewTextEntry(&t.Track.Title)) }),
	)
	var last, lastTrack string
	for _, named := range []map[string]any{
		{"en": "Alpha", "vi": "Zebra"},
		{"en": "Zulu", "vi": "bộ", "fr": "Trait"},
		{"en": "Beta"},
	} {
		of := track{title: title{Title: db.NewJSON[any](named)}}
		if err := model.Create(client.Context(), &of); err != nil {
			t.Fatal(err)
		}
		held := talk{title: title{Title: db.NewJSON[any](map[string]any{"en": "Talk"})}, TrackID: of.ID, Room: "Lotus"}
		if err := model.Create(client.Context(), &held); err != nil {
			t.Fatal(err)
		}
		last, lastTrack = strconv.FormatInt(held.ID, 10), strconv.FormatInt(of.ID, 10)
	}

	for query, want := range map[string][]any{
		"&sort=track__title":  {"bộ", "Zebra", "Beta"},
		"&sort=-track__title": {"Zebra", "bộ", "Beta"},
		"&search=ZEB":         {"Zebra"},
		"&search=beta":        {"Beta"},
		"&search=trait":       {},
		"&search_columns[track__title]=" + url.QueryEscape("bộ"): {"bộ"},
	} {
		t.Run(query, func(t *testing.T) {
			list := client.Get("/admin/talks?locale=vi"+query).AssertOK().AssertPropCount("records.data", len(want))
			for i, title := range want {
				list.AssertProp("records.data."+strconv.Itoa(i)+".track__title", title)
			}
		})
	}
	client.Get("/admin/talks/"+last+"?locale=vi").AssertOK().AssertProp("record.track__title", "Beta")
	client.GetJSON("/admin/global-search?locale=vi&search=zebra").AssertOK().AssertJSONCount("0.results", 1)
	client.Get("/admin/tracks?locale=vi&search=talk").AssertOK().
		AssertPropCount("records.data", 3).AssertProp("records.data.0.talks__title", []any{"Talk"})
	client.Get("/admin/tracks/"+lastTrack+"?locale=vi").AssertOK().AssertProp("record.talks__title", []any{"Talk"})
}

// A panel whose list of talks, and whose infolists, translate no column of their own.
func relatedApp(t *testing.T, exporter func() *export.Exporter) *laraveltest.Client {
	t.Helper()

	return newAppOfPanel(t, panel(
		panels.NewResource[track]().
			Policy(open[track]()).
			Table(func(t *track) *table.Table {
				return table.New(table.NewTextColumn(&t.ID), table.NewRelationshipTextColumn(&t.Talks, func(t *talk) *db.JSON[any] { return &t.Title }))
			}).
			Infolist(func(t *track) *entries.Infolist {
				return entries.New(entries.NewRelationshipTextEntry(&t.Talks, func(t *talk) *db.JSON[any] { return &t.Title }))
			}),
		panels.NewResource[talk]().
			Policy(open[talk]()).
			Table(func(t *talk) *table.Table {
				return table.New(table.NewTextColumn(&t.Room), table.NewTextColumn(&t.Track.Title).Sortable())
			}).
			Export(func(*talk) *export.Exporter { return exporter() }),
	).DatabaseNotifications(databasenotifications.New("notifications")), laraveltest.FakeDisk("local")).ActingAs(&ada)
}

func createOrganizers(ctx context.Context) error {
	if err := schema.Create(ctx, "organizers", func(table *schema.Blueprint) { table.ID() }); err != nil {
		return err
	}
	if _, err := db.Exec(ctx, "INSERT INTO organizers (id) VALUES (1)"); err != nil {
		return err
	}

	return schema.Create(ctx, "notifications", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.BigInteger("user_id")
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")
	})
}

func TestAListAndAnInfolistOfRelatedTranslationsOfferTheContentLocales(t *testing.T) {
	client := relatedApp(t, func() *export.Exporter { return export.New() })
	trackID, _ := newTalk(t, client, map[string]any{"vi": "Bài nói"})

	client.Get("/admin/talks?locale=vi").AssertOK().
		AssertProp("resource.table.locales.available.1.code", "vi").AssertProp("query.locale", "vi").
		AssertPropMissing("resource.infolist.locales")
	client.Get("/admin/tracks/"+trackID+"?locale=vi").AssertOK().AssertProp("resource.infolist.locales.available.1.code", "vi")
}

func TestAnExportWritesTheTextsOfRelatedRecordsInTheLocaleOfTheList(t *testing.T) {
	choice := halogentest.ExportChoice{Query: "locale=vi&sort=track__title", Columns: []string{"room", "track__title"}}
	want := [][]string{{"Lotus", "anh"}, {"Orchid", "Zebra"}}
	program := func(t *testing.T, client *laraveltest.Client) {
		t.Helper()
		for room, named := range map[string]map[string]any{"Orchid": {"en": "Alpha", "vi": "Zebra"}, "Lotus": {"en": "Zulu", "vi": "anh"}} {
			of := track{title: title{Title: db.NewJSON[any](named)}}
			if err := model.Create(client.Context(), &of); err != nil {
				t.Fatal(err)
			}
			held := talk{title: title{Title: db.NewJSON[any](map[string]any{"en": "Talk"})}, TrackID: of.ID, Room: room}
			if err := model.Create(client.Context(), &held); err != nil {
				t.Fatal(err)
			}
		}
	}

	t.Run("streamed", func(t *testing.T) {
		client := relatedApp(t, func() *export.Exporter { return export.New() })
		program(t, client)
		if rows := halogentest.ExportRows(t, client.Client, "/admin/talks", choice); !reflect.DeepEqual(rows[1:], want) {
			t.Errorf("the file holds %q, not %q", rows[1:], want)
		}
	})
	t.Run("queued", func(t *testing.T) {
		client := relatedApp(t, func() *export.Exporter { return export.New().Queued() })
		program(t, client)
		fake := queuetest.New(client)
		halogentest.Export(client.From("/admin/talks").Client, "/admin/talks", choice)
		client.Attempt(halogentest.QueuedExportPlan(t, fake, "talks")).AssertSucceeded()
		batch := halogentest.AssertExportQueued(t, fake, "talks", 1)
		for _, job := range batch.Jobs {
			client.Attempt(job.(queue.Job)).AssertSucceeded()
		}
		halogentest.RunBatchThen(t, client.Context(), batch)
		client.Attempt(halogentest.QueuedExportFinish(t, fake, "talks")).AssertSucceeded()
		disk := client.Disk("local")
		for path, err := range disk.AllFiles(client.Context(), "halogen-files") {
			if err != nil {
				t.Fatal(err)
			}
			file, err := disk.Get(client.Context(), path)
			if err != nil {
				t.Fatal(err)
			}
			if rows := halogentest.ReadCSV(t, file); !reflect.DeepEqual(rows[1:], want) {
				t.Errorf("the file holds %q, not %q", rows[1:], want)
			}
			return
		}
		t.Error("the queue wrote no file")
	})
}

func TestAListOfRelatedTextsLeavesOutARecordWithoutOne(t *testing.T) {
	client := relatedApp(t, func() *export.Exporter { return export.New() })
	trackID, _ := newTalk(t, client, map[string]any{"vi": "Bài nói"})
	id, _ := strconv.ParseInt(trackID, 10, 64)
	untitled := talk{title: title{Title: db.NewJSON[any](map[string]any{"fr": "Exposé"})}, TrackID: id, Room: "Lotus"}
	if err := model.Create(client.Context(), &untitled); err != nil {
		t.Fatal(err)
	}

	client.Get("/admin/tracks?locale=vi").AssertOK().AssertProp("records.data.0.talks__title", []any{"Bài nói"})
}
