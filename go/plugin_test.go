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
	"go.laravel.com/model"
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
func (u user) CanManageTags() bool     { return u.ID == ada.ID }

// Ada names new topics and keeps the topics' list, and Bao chooses among the
// topics that exist.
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

func plugin() *tags.Plugin[user] {
	return tags.New[user]().Page(tags.NewPage("topic").PluralModelLabel("Topics")).Owner[meetup]()
}

func panel() *halogen.Panel[user] {
	meetups := panels.NewResource[meetup]().
		Policy(halogen.Policy[meetup, user]{
			ViewAny: everyone,
			View:    func(*meetup) auth.Ability[user] { return everyone() },
			Create:  everyone,
			Update:  func(*meetup) auth.Ability[user] { return everyone() },
			Delete:  func(*meetup) auth.Ability[user] { return everyone() },
		}).
		Form(func(m *meetup) *form.Form {
			return form.New(form.NewTextInput(&m.Title).Required(), topics().Input(&m.Topics))
		}).
		Table(func(m *meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title), topics().Column("topic_names")).
				Filters(topics().Filter[user]("topics"), topics().FilterMatchingAll[user]("every_topic"))
		}).
		Infolist(func(*meetup) *entries.Infolist { return entries.New(topics().Entry("topic_names")) })

	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin()).Resources(meetups)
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

func topic(t *testing.T, ctx context.Context, name string) spatie.Tag {
	t.Helper()
	tag, err := spatie.From(ctx).Create(ctx, map[string]string{"en": name}, new("topic"))
	if err != nil {
		t.Fatal(err)
	}
	return tag
}

func newMeetup(t *testing.T, ctx context.Context, title string, carried ...spatie.Tag) meetup {
	t.Helper()
	held := meetup{Title: title}
	if err := model.Create(ctx, &held); err != nil {
		t.Fatal(err)
	}
	refs := make([]spatie.Ref, len(carried))
	for i, tag := range carried {
		refs[i] = spatie.Ref{ID: tag.ID}
	}
	if err := spatie.Attach(ctx, &held, refs, spatie.Selection{AnyType: true}); err != nil {
		t.Fatal(err)
	}
	return held
}

func key(id int64) string { return strconv.FormatInt(id, 10) }

func TestThePluginConforms(t *testing.T) {
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(tags.New[user]()), "tags", os.DirFS("dist"))
	halogentest.AssertPluginConforms(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin()), "tags", os.DirFS("dist"))
	checked := halogen.NewPanel("admin", func() auth.Ability[tags.CheckUser] {
		return func(context.Context, *tags.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(tags.New[tags.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "tags", os.DirFS("dist"))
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
	held := newMeetup(t, ctx, "Rust Hanoi", rust)

	option := []map[string]any{{"value": key(rust.ID), "label": "Rust"}}
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?search=Rus").AssertOK().AssertJSON(option)
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?values[]=" + key(rust.ID)).AssertOK().AssertJSON(option)
	client.ActingAs(&bao).Get("/admin/meetups/"+key(held.ID)).AssertOK().AssertProp("record.topic_names", []any{"Rust"})
}

func TestAFilterKeepsTheMeetupsWithAnyOrEveryChosenTopic(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	rust, golang := topic(t, ctx, "Rust"), topic(t, ctx, "Go")
	admin, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rusty admin"}, new("role"))
	if err != nil {
		t.Fatal(err)
	}
	rustOnly := newMeetup(t, ctx, "Rust Hanoi", rust)
	both := newMeetup(t, ctx, "Systems night", rust, golang)
	none := newMeetup(t, ctx, "Hiring fair", admin)

	list := func(query string) *halogentest.ListPage {
		return halogentest.ReadList(t, client.ActingAs(&bao).Get("/admin/meetups?"+query).AssertOK())
	}
	list("filter[topics][]="+key(rust.ID)+"&filter[topics][]="+key(golang.ID)).
		AssertCountTableRecords(2).AssertCanSeeTableRecords(rustOnly.ID, both.ID)
	list("filter[every_topic][]=" + key(rust.ID) + "&filter[every_topic][]=" + key(golang.ID)).
		AssertCountTableRecords(1).AssertCanSeeTableRecords(both.ID)
	// A tag of another type isn't one of the filter's, so the list ignores it.
	list("filter[topics][]="+key(admin.ID)).
		AssertCountTableRecords(3).AssertCanSeeTableRecords(rustOnly.ID, both.ID, none.ID)

	client.ActingAs(&bao).GetJSON("/admin/meetups/filters/topics/options?search=Ru").AssertOK().
		AssertJSON([]map[string]any{{"value": key(rust.ID), "label": "Rust"}})
	client.ActingAs(&bao).GetJSON("/admin/meetups/filters/topics/options?values[]=" + key(golang.ID) + "&values[]=" + key(admin.ID)).AssertOK().
		AssertJSON([]map[string]any{{"value": key(golang.ID), "label": "Go"}})
}

func TestTheTopicsPageRenamesOrdersAndDeletesTheTypesTags(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	rust, golang := topic(t, ctx, "Rust"), topic(t, ctx, "Go")
	if _, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rusty admin"}, new("role")); err != nil {
		t.Fatal(err)
	}
	held := newMeetup(t, ctx, "Rust Hanoi", rust)
	find := func(id int64) spatie.Tag {
		t.Helper()
		tag, err := model.Find[spatie.Tag](ctx, id)
		if err != nil {
			t.Fatal(err)
		}
		return tag
	}

	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/topic-tags").AssertOK()).
		AssertCountTableRecords(2).AssertCanSeeTableRecords(rust.ID, golang.ID)

	client.ActingAs(&ada).PostJSON("/admin/topic-tags/"+key(rust.ID)+"/actions/rename-tag",
		map[string]any{"names": map[string]string{"en": "Rust lang", "vi": "Rust (tiếng Việt)"}})
	if renamed := find(rust.ID); renamed.Name.V["en"] != "Rust lang" || renamed.Name.V["vi"] != "Rust (tiếng Việt)" {
		t.Errorf("the tag is named %v", renamed.Name.V)
	}
	// Another topic is named Go in English.
	client.ActingAs(&ada).PostJSON("/admin/topic-tags/"+key(rust.ID)+"/actions/rename-tag",
		map[string]any{"names": map[string]string{"en": "Go"}}).AssertInvalid("names")

	halogentest.Reorder(client.ActingAs(&ada).WithoutRedirects().From("/admin/topic-tags").Client, "/admin/topic-tags", golang.ID, rust.ID).AssertFound()
	if first, second := find(golang.ID), find(rust.ID); first.OrderColumn == nil || *first.OrderColumn != 1 || second.OrderColumn == nil || *second.OrderColumn != 2 {
		t.Errorf("the topics are in the order %v, %v", first.OrderColumn, second.OrderColumn)
	}

	client.ActingAs(&ada).PostJSON("/admin/topic-tags/"+key(rust.ID)+"/actions/delete", map[string]any{})
	if _, err := model.Find[spatie.Tag](ctx, rust.ID); err == nil {
		t.Error("the deleted topic stays")
	}
	tagged, err := spatie.For(ctx, &held)
	if err != nil {
		t.Fatal(err)
	}
	if left, err := tagged.Query().Get(ctx); err != nil || len(left) != 0 {
		t.Errorf("the meetup carries %+v: %v", left, err)
	}
}

func TestADeletedMeetupLeavesNoAssignmentBehind(t *testing.T) {
	client := newApp(t)
	ctx := client.Context()
	held := newMeetup(t, ctx, "Rust Hanoi", topic(t, ctx, "Rust"))
	if err := model.Delete(ctx, &held); err != nil {
		t.Fatal(err)
	}
	left, err := db.Table("taggables").WhereEq("taggable_type", "meetup").WhereEq("taggable_id", held.ID).Count(ctx)
	if err != nil || left != 0 {
		t.Errorf("%d assignments of the deleted meetup are left: %v", left, err)
	}
}

func TestAFieldRefusesAModelWithoutAnIntegerKey(t *testing.T) {
	type guide struct {
		ID    string `json:"id"`
		Title string `json:"title"`
	}
	if problems := tags.OfType[guide]("topic").Problems(); len(problems) != 1 {
		t.Errorf("a field over a text key boots with %v", problems)
	}
	if problems := topics().Problems(); len(problems) != 0 {
		t.Errorf("a field over an integer key fails with %v", problems)
	}
}
