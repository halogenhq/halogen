package tags_test

import (
	"cmp"
	"context"
	"os"
	"strconv"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/db/mysql"
	"go.laravel.com/db/postgres"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/react"
	"halogenhq.dev/halogen/table"

	tags "github.com/halogenhq/halogen-tags/go"

	spatie "github.com/spatie/laravel-tags-go"
)

type user struct {
	ID int64 `json:"id"`
}

func (u user) AuthIdentifier() string  { return strconv.FormatInt(u.ID, 10) }
func (user) AuthPassword() string      { return "" }
func (user) AuthRememberToken() string { return "" }

var ada, bao = user{ID: 1}, user{ID: 2}

type meetup struct {
	ID     int64         `json:"id"`
	Title  string        `json:"title"`
	Topics []tags.Choice `json:"topics" db:"-"`
}

func (meetup) MorphName() string { return "meetup" }

func everyone() auth.Ability[user] {
	return func(context.Context, *user) error { return nil }
}

// Ada names new topics, and the others choose among those that exist.
func createTopics() auth.Ability[user] {
	return func(_ context.Context, u *user) error {
		if u.ID == ada.ID {
			return nil
		}
		return auth.Deny("Ada names the topics")
	}
}

func topics() *tags.Tags[meetup] {
	return tags.OfType[meetup]("topic").CreatesTagsFor(createTopics)
}

var panels = halogen.For[user]()

func panel() *halogen.Panel[user] {
	meetups := panels.NewResource[meetup]().
		Policy(halogen.Policy[meetup, user]{
			ViewAny: everyone,
			View:    func(*meetup) auth.Ability[user] { return everyone() },
			Create:  everyone,
			Update:  func(*meetup) auth.Ability[user] { return everyone() },
		}).
		Form(func(m *meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), topics().Input(&m.Topics))
		}).
		Table(func(m *meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title), topics().Column("topic_names"))
		}).
		Infolist(func(*meetup) *entries.Infolist { return entries.New(topics().Entry("topic_names")) })

	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(tags.New[user]()).Resources(meetups)
}

var meetups = db.Migration{Name: "2026_12_17_000001_create_meetups_table", Run: func(ctx context.Context) error {
	return schema.Create(ctx, "meetups", func(table *schema.Blueprint) {
		table.ID()
		table.String("title")
	})
}}

// newApp returns an application on SQLite, or on the database that
// DATABASE_URL names, with Spatie's tables and the meetups'.
func newApp(t *testing.T) *laraveltest.Client {
	t.Helper()
	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel()},
		Migrations: []db.Migration{meetups},
	},
		laraveltest.Env(map[string]string{"DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}),
		laraveltest.RefreshDatabase,
	)
}

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(tags.New[user]()), "halogen-tags", os.DirFS("dist"))
}

func TestAFieldWritesItsOwnTypeAndCreatesATagForWhomItLets(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	role, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "admin"}, new("role"))
	if err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&ada).PostJSON("/admin/meetups", map[string]any{"title": "Rust Hanoi", "topics": []map[string]any{{"name": "Rust"}}}).AssertRedirect("/admin/meetups/1/edit")
	attached, err := spatie.From(ctx).Query(spatie.Selection{Type: new("topic")}).Get(ctx)
	if err != nil || len(attached) != 1 || attached[0].Name.V["en"] != "Rust" {
		t.Fatalf("the topics are %+v: %v", attached, err)
	}

	client.ActingAs(&bao).Get("/admin/meetups/1/edit").AssertOK().
		AssertProp("record.topics", []map[string]any{{"id": attached[0].ID, "name": "Rust"}})
	// Bao chooses among the topics that exist, and no field attaches a tag of another type.
	for _, topics := range [][]map[string]any{{{"name": "Go"}}, {{"id": role.ID, "name": "admin"}}} {
		client.ActingAs(&bao).PatchJSON("/admin/meetups/1", map[string]any{"title": "Rust Hanoi", "topics": topics}).
			AssertInvalid("topics.0")
	}
	held, err := spatie.For(ctx, &meetup{ID: 1})
	if err != nil {
		t.Fatal(err)
	}
	if roles, err := held.Query(spatie.Selection{Type: new("role")}).Get(ctx); err != nil || len(roles) != 0 {
		t.Errorf("the meetup carries the roles %+v: %v", roles, err)
	}
}

func TestTheFieldFindsItsTypesTagsAndTheListAndViewPageShowTheirNames(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	rust, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rust", "vi": "Rust"}, new("topic"))
	if err != nil {
		t.Fatal(err)
	}
	if _, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rusty admin"}, new("role")); err != nil {
		t.Fatal(err)
	}
	if err := db.Table("meetups").Insert(ctx, db.Values{"id": 1, "title": "Rust Hanoi"}); err != nil {
		t.Fatal(err)
	}
	if err := spatie.SyncWithType(ctx, &meetup{ID: 1}, []spatie.Ref{{ID: rust.ID}}, spatie.Selection{Type: new("topic")}); err != nil {
		t.Fatal(err)
	}

	option := []map[string]any{{"value": strconv.FormatInt(rust.ID, 10), "label": "Rust"}}
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?search=Rus").AssertOK().AssertJSON(option)
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?values[]=" + strconv.FormatInt(rust.ID, 10)).AssertOK().AssertJSON(option)
	client.ActingAs(&bao).Get("/admin/meetups/1").AssertOK().AssertProp("record.topic_names", []any{"Rust"})
}
