package translatable_test

import (
	"cmp"
	"context"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"

	spatie "github.com/spatie/laravel-translatable-go"
	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	translatable "github.com/halogenhq/halogen-translatable/go"
)

type organizer struct {
	ID int64 `json:"id"`
}

func (o organizer) AuthIdentifier() string  { return strconv.FormatInt(o.ID, 10) }
func (organizer) AuthPassword() string      { return "" }
func (organizer) AuthRememberToken() string { return "" }

var ada = organizer{ID: 1}

type meetup struct {
	ID    int64        `json:"id"`
	Title db.JSON[any] `json:"title"`
	City  string       `json:"city"`
}

func (*meetup) TranslatableAttributes() []string { return []string{"title"} }

func (m *meetup) TranslationAttribute(column string) (any, error) {
	if column != "title" {
		return nil, spatie.ErrNotTranslatable
	}

	return m.Title.V, nil
}

func (m *meetup) SetTranslationAttribute(column string, value any) error {
	if column != "title" {
		return spatie.ErrNotTranslatable
	}
	m.Title = db.NewJSON(value)

	return nil
}

// A meetup in Hanoi falls back to its Vietnamese title.
func (m *meetup) TranslationFallbackLocale() string {
	if m.City == "Hanoi" {
		return "vi"
	}

	return "en"
}

// Spaces typed twice are one.
func (*meetup) MutateTranslation(_ context.Context, _, _ string, value any) (any, error) {
	if text, ok := value.(string); ok {
		return strings.Join(strings.Fields(text), " "), nil
	}

	return value, nil
}

// The list and the View page show the title with its city.
func (m *meetup) AccessTranslation(_ string, value any) (any, error) {
	if text, ok := value.(string); ok {
		return text + " (" + m.City + ")", nil
	}

	return value, nil
}

// A meetup that names no translatable column.
type untranslated struct {
	ID    int64        `json:"id"`
	Title db.JSON[any] `json:"title"`
}

func (untranslated) TableName() string { return "meetups" }

func everyone() auth.Ability[organizer] {
	return func(context.Context, *organizer) error { return nil }
}

var panels = halogen.For[organizer]()

func meetups() *halogen.Resource[meetup, organizer] {
	return panels.NewResource[meetup]().
		Policy(halogen.Policy[meetup, organizer]{
			ViewAny: everyone,
			View:    func(*meetup) auth.Ability[organizer] { return everyone() },
			Create:  everyone,
			Update:  func(*meetup) auth.Ability[organizer] { return everyone() },
			Delete:  func(*meetup) auth.Ability[organizer] { return everyone() },
		}).
		Form(func(m *meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Translatable().Required(), form.NewTextInput(&m.City).Required())
		}).
		Table(func(m *meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title).Translatable().Searchable())
		}).
		Infolist(func(m *meetup) *entries.Infolist {
			return entries.New(entries.NewTextEntry(&m.Title).Translatable())
		})
}

func panel(resources ...halogen.PanelResource[organizer]) *halogen.Panel[organizer] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).
		ContentLocale("en", "English").
		ContentLocale("vi", "Tiếng Việt").
		Plugins(translatable.New[organizer]()).
		Resources(resources...)
}

var migrations = []db.Migration{
	{Name: "2026_12_18_000000_create_meetups_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "meetups", func(table *schema.Blueprint) {
			table.ID()
			table.JSON("title")
			table.String("city")
		})
	}},
	{Name: "2026_12_30_000000_create_talks_table", Run: createTalks},
	{Name: "2026_12_30_000001_create_organizers_table", Run: createOrganizers},
}

func newApp(t *testing.T) *laraveltest.Client {
	t.Helper()

	return newAppOf(t, meetups())
}

// newAppOf returns an application of a panel of resources on SQLite, or on
// the database that DATABASE_URL names, with their tables.
func newAppOf(t *testing.T, resources ...halogen.PanelResource[organizer]) *laraveltest.Client {
	t.Helper()

	return newAppOfPanel(t, panel(resources...))
}

func newAppOfPanel(t *testing.T, panel *halogen.Panel[organizer], options ...laraveltest.Option) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel},
		Migrations: migrations,
	}, append(options,
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)...)
}

func newMeetup(t *testing.T, ctx context.Context, title map[string]any, city string) meetup {
	t.Helper()
	held := meetup{Title: db.NewJSON[any](title), City: city}
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}

	return held
}

func stored(t *testing.T, ctx context.Context) any {
	t.Helper()
	saved, err := model.Query[meetup]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return saved.Title.V
}

func setLocales(events *eventtest.Fake) []string {
	var locales []string
	for _, set := range events.Dispatched[spatie.TranslationHasBeenSetEvent]() {
		locales = append(locales, set.Locale)
	}

	return locales
}

func TestThePluginConforms(t *testing.T) {
	schemas := os.DirFS(t.TempDir())
	halogentest.AssertPluginConforms(t, panel(), "translatable", schemas)
	halogentest.AssertPluginConforms(t, panel(meetups()), "translatable", schemas)
}

func TestTheBootRefusesAModelThatDoesntTranslateTheColumn(t *testing.T) {
	resource := panels.NewResource[untranslated]().
		Policy(halogen.Policy[untranslated, organizer]{
			ViewAny: everyone,
			View:    func(*untranslated) auth.Ability[organizer] { return everyone() },
			Create:  everyone,
			Update:  func(*untranslated) auth.Ability[organizer] { return everyone() },
			Delete:  func(*untranslated) auth.Ability[organizer] { return everyone() },
		}).
		Form(func(m *untranslated) *form.Form { return form.New(form.NewTextInput(&m.Title).Translatable()) }).
		Table(func(*untranslated) *table.Table { return table.New() })
	_, err := laravel.New(laravel.Options{Packages: []laravel.Package{panel(resource)}})
	if err == nil || !strings.Contains(err.Error(), "the panel's translation driver doesn't translate the column") {
		t.Errorf("the boot says %v", err)
	}
}

func TestACreateSetsEachLocaleThroughTheMutatorAndSpatiesEvent(t *testing.T) {
	client := newApp(t)
	events := eventtest.New(client, eventtest.Only(spatie.TranslationHasBeenSetEvent{}, model.Created[meetup]{}))
	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/meetups", map[string]any{
		"title": map[string]any{"en": "Rust  meetup", "vi": "Gặp mặt  Rust"}, "city": "Hanoi",
	}).AssertFound()

	want := map[string]any{"en": "Rust meetup", "vi": "Gặp mặt Rust"}
	if got := stored(t, client.Context()); !reflect.DeepEqual(got, want) {
		t.Errorf("the title is %v", got)
	}
	if locales := setLocales(events); strings.Join(locales, ",") != "en,vi" {
		t.Errorf("Spatie's event came for %v", locales)
	}
	// The model is set before the insert, so its create's events see the translations.
	events.AssertDispatched(func(created model.Created[meetup]) bool {
		return reflect.DeepEqual(created.Model.Title.V, want)
	})
}

func TestAnEditSetsOnlyTheChangedLocalesAndKeepsOneThatThePanelDoesntList(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	held := newMeetup(t, ctx, map[string]any{"en": "Rust meetup", "vi": "Gặp mặt Rust", "fr": "Rencontre Rust"}, "Hanoi")
	url := "/admin/meetups/" + strconv.FormatInt(held.ID, 10)

	events := eventtest.New(client, eventtest.Only(spatie.TranslationHasBeenSetEvent{}))
	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{
		"title": map[string]any{"en": "Rust meetup", "vi": " "}, "city": "Hanoi",
	}).AssertFound()
	if got := stored(t, ctx); !reflect.DeepEqual(got, map[string]any{"en": "Rust meetup", "fr": "Rencontre Rust"}) {
		t.Errorf("the title is %v", got)
	}
	// The package forgets a locale by setting the ones that stay again.
	if locales := setLocales(events); strings.Join(locales, ",") != "en,fr" {
		t.Errorf("Spatie's event came for %v", locales)
	}

	client.ActingAs(&ada).WithoutRedirects().WithHeader("If-Match", "*").PatchJSON(url, map[string]any{
		"title": map[string]any{"en": "Rust meetup"}, "city": "Hanoi",
	}).AssertFound()
	if locales := setLocales(events); len(locales) != 2 {
		t.Errorf("an unchanged locale was set again: %v", locales)
	}
}

func TestTheListAndTheViewPageFallBackToTheModelsOwnLocaleThroughTheAccessor(t *testing.T) {
	client := newApp(t)
	held := newMeetup(t, client.Context(), map[string]any{"vi": "Gặp mặt Rust"}, "Hanoi")

	client.ActingAs(&ada).Get("/admin/meetups?locale=en").AssertOK().
		AssertProp("records.data.0.title", "Gặp mặt Rust (Hanoi)").
		AssertProp("records.data.0.$locales", map[string]any{"title": "vi"})
	client.ActingAs(&ada).Get("/admin/meetups/"+strconv.FormatInt(held.ID, 10)+"?locale=en").AssertOK().
		AssertProp("record.title", "Gặp mặt Rust (Hanoi)")
}

func TestTheEditFormShowsWhatTheColumnStores(t *testing.T) {
	client := newApp(t)
	held := newMeetup(t, client.Context(), map[string]any{"en": "Rust meetup"}, "Berlin")

	client.ActingAs(&ada).Get("/admin/meetups?locale=vi").AssertOK().
		AssertProp("records.data.0.title", "Rust meetup (Berlin)").
		AssertProp("records.data.0.$locales", map[string]any{"title": "en"})
	client.ActingAs(&ada).Get("/admin/meetups/"+strconv.FormatInt(held.ID, 10)+"/edit").AssertOK().
		AssertProp("record.title", map[string]any{"en": "Rust meetup"})
}
