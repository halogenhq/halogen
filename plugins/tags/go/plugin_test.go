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
	"go.laravel.com/lang"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/schema"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/imports"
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

func (user) Tenants(ctx context.Context) ([]publication, error) {
	return model.Query[publication]().OrderBy("id").Get(ctx)
}

func (user) CanAccessTenant(context.Context, *publication) (bool, error) { return true, nil }

// A publication of the meetups, whose organizers keep its topics apart from
// another's.
type publication struct {
	ID   int64  `json:"id"`
	Slug string `json:"slug"`
	Name string `json:"name"`
}

func (publication) RouteKeyName() string { return "slug" }

func (p publication) TenantName() string { return p.Name }

type meetup struct {
	ID        int64    `json:"id"`
	Title     string   `json:"title"`
	Topics    []string `json:"topics" db:"-"`
	Languages []string `json:"languages" db:"-"`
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
	return tags.OfType[meetup]("topic")
}

func languages() *tags.Tags[meetup] {
	return tags.OfType[meetup]("language")
}

var panels = halogen.For[user]()

func plugin() *tags.Plugin[user] {
	return tags.New[user]().Page(tags.NewPage("topic").PluralModelLabel("topics").NavigationLabel("Topics")).Owner[meetup]()
}

func panel() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin()).Resources(meetupsResource())
}

// Each publication's organizers under /admin/{publication}, who share the
// meetups' languages.
func panelWithTenants() *halogen.Panel[user] {
	return halogen.NewPanel("admin", everyone).Renderer(react.New()).Tenant[publication]().
		Plugins(plugin().SharedType("language")).Resources(meetupsResource())
}

func meetupsResource() *halogen.Resource[meetup, user] {
	return panels.NewResource[meetup]().
		WithoutTenantScope().
		Policy(halogen.Policy[meetup, user]{
			ViewAny: everyone,
			View:    func(*meetup) auth.Ability[user] { return everyone() },
			Create:  everyone,
			Update:  func(*meetup) auth.Ability[user] { return everyone() },
			Delete:  func(*meetup) auth.Ability[user] { return everyone() },
		}).
		Form(func(m *meetup) *form.Form {
			return form.New(
				form.NewTextInput(&m.Title).Required(),
				topics().Input(&m.Topics).NewTagsFor(createTopics),
				languages().Input(&m.Languages).NewTagsFor(createTopics),
			)
		}).
		Table(func(m *meetup) *table.Table {
			return table.New(table.NewTextColumn(&m.Title), topics().Column("topic_names")).
				Filters(topics().Filter[user]("topics"), topics().FilterMatchingAll[user]("every_topic"))
		}).
		Infolist(func(*meetup) *entries.Infolist { return entries.New(topics().Entry("topic_names")) })
}

var migrations = []db.Migration{
	{Name: "2026_12_17_000001_create_meetups_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "meetups", func(table *schema.Blueprint) {
			table.ID()
			table.String("title")
		})
	}},
	{Name: "2026_12_18_000000_create_publications_table", Run: func(ctx context.Context) error {
		return schema.Create(ctx, "publications", func(table *schema.Blueprint) {
			table.ID()
			table.String("slug").Unique()
			table.String("name")
		})
	}},
}

// newApp returns an application of panel on SQLite, or on the database that
// DATABASE_URL names, with Spatie's tables, the meetups' and the
// publications'.
func newApp(t *testing.T, panel *halogen.Panel[user]) *laraveltest.Client {
	t.Helper()
	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{sqlite.Driver, postgres.Driver, mysql.Driver},
		Packages:   []laravel.Package{panel},
		Migrations: migrations,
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
	schemas := os.DirFS(t.TempDir())
	conforms := func(plugin *tags.Plugin[user]) {
		t.Helper()
		panel := halogen.NewPanel("admin", everyone).Renderer(react.New()).Plugins(plugin).Resources(meetupsResource())
		halogentest.AssertPluginConforms(t, panel, "tags", schemas)
	}
	conforms(tags.New[user]())
	conforms(plugin())
	conforms(tags.New[user]().
		Page(tags.NewPage("topic").NavigationGroup("Community").NavigationSort(2)).
		Page(tags.NewUntypedPage().Cluster(halogen.NewCluster("Community")).Slug("labels")).
		SharedUntyped())
	checked := halogen.NewPanel("admin", func() auth.Ability[tags.CheckUser] {
		return func(context.Context, *tags.CheckUser) error { return nil }
	}).Renderer(react.New()).Plugins(tags.New[tags.CheckUser]())
	halogentest.AssertPluginConforms(t, checked, "tags", schemas)
}

func TestAFieldWritesItsOwnTypeAndCreatesATagForWhomItLets(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	if _, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "admin"}, new("role")); err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&ada).WithoutRedirects().
		PostJSON("/admin/meetups", map[string]any{"title": "Rust Hanoi", "topics": []string{" Rust "}}).AssertFound()
	saved, err := model.Query[meetup]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	attached, err := spatie.From(ctx).Query(spatie.Selection{Type: new("topic")}).Get(ctx)
	if err != nil || len(attached) != 1 || attached[0].Name.V["en"] != "Rust" {
		t.Fatalf("the topics are %+v: %v", attached, err)
	}

	url := "/admin/meetups/" + key(saved.ID)
	client.ActingAs(&bao).Get(url+"/edit").AssertOK().
		AssertProp("record.topics", []string{"Rust"})
	// Bao chooses among the topics that exist, and no field attaches a tag of another type.
	for _, topics := range [][]string{{"Rust", "Go"}, {"Rust", "admin"}} {
		client.ActingAs(&bao).WithHeader("If-Match", "*").PatchJSON(url, map[string]any{"title": "Rust Hanoi", "topics": topics}).
			AssertInvalid("topics.1")
	}
	held, err := spatie.For(ctx, &saved)
	if err != nil {
		t.Fatal(err)
	}
	if roles, err := held.Query(spatie.Selection{Type: new("role")}).Get(ctx); err != nil || len(roles) != 0 {
		t.Errorf("the meetup carries the roles %+v: %v", roles, err)
	}
}

func TestTheFieldFindsItsTypesTagsAndTheListAndViewPageShowTheirNames(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	rust, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rust", "vi": "Rust"}, new("topic"))
	if err != nil {
		t.Fatal(err)
	}
	if _, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rusty admin"}, new("role")); err != nil {
		t.Fatal(err)
	}
	held := newMeetup(t, ctx, "Rust Hanoi", rust)

	option := []map[string]any{{"value": "Rust", "label": "Rust"}}
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?search=Rus").AssertOK().AssertJSON(option)
	client.ActingAs(&bao).GetJSON("/admin/meetups/fields/topics/options?values[]=Rust&values[]=Rusty+admin").AssertOK().AssertJSON(option)
	client.ActingAs(&bao).Get("/admin/meetups/"+key(held.ID)).AssertOK().AssertProp("record.topic_names", []any{"Rust"})
}

func TestAFilterKeepsTheMeetupsWithAnyOrEveryChosenTopic(t *testing.T) {
	client := newApp(t, panel())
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
	client := newApp(t, panel())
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

	page := client.ActingAs(&ada).Get("/admin/topic-tags").AssertOK().
		AssertProp("resource.pluralModelLabel", "topics").AssertProp("resource.navigationLabel", "Topics")
	halogentest.ReadList(t, page).
		AssertCountTableRecords(2).AssertCanSeeTableRecords(rust.ID, golang.ID)
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/topic-tags?search=ru").AssertOK()).
		AssertCountTableRecords(1).AssertCanSeeTableRecords(rust.ID)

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

func TestTheTopicsPageAddsATagOfItsType(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	if _, err := spatie.From(ctx).Create(ctx, map[string]string{"en": "Rust"}, new("role")); err != nil {
		t.Fatal(err)
	}
	add := func(name string) *webtest.Response {
		return client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/topic-tags", map[string]any{"tag_name": name})
	}
	add(" Rust ").AssertFound()
	added, err := spatie.From(ctx).Query(spatie.Selection{Type: new("topic")}).Get(ctx)
	if err != nil || len(added) != 1 || added[0].Name.V["en"] != "Rust" || added[0].Slug.V["en"] != "rust" {
		t.Errorf("the topics are %+v: %v", added, err)
	}
	add("Rust").AssertInvalid("tag_name")
	add("").AssertInvalid("tag_name")
	client.ActingAs(&bao).WithoutRedirects().PostJSON("/admin/topic-tags", map[string]any{"tag_name": "Go"}).AssertFound()
	if count, err := spatie.From(ctx).Query(spatie.Selection{Type: new("topic")}).Count(ctx); err != nil || count != 1 {
		t.Errorf("a user who can't manage the tags added one: %d topics, %v", count, err)
	}
}

func TestTheTopicsPageIsForWhomTagsUserLets(t *testing.T) {
	client := newApp(t, panel())
	ctx := client.Context()
	rust := topic(t, ctx, "Rust")
	client.ActingAs(&bao).Get("/admin/topic-tags").AssertForbidden()
	client.ActingAs(&bao).PostJSON("/admin/topic-tags/"+key(rust.ID)+"/actions/rename-tag",
		map[string]any{"names": map[string]string{"en": "Rust lang"}}).AssertForbidden()
	if kept, err := model.Find[spatie.Tag](ctx, rust.ID); err != nil || kept.Name.V["en"] != "Rust" {
		t.Errorf("the tag is named %v: %v", kept.Name.V, err)
	}
}

func TestEachPublicationKeepsItsOwnTopicsAndSharesTheLanguages(t *testing.T) {
	client := newApp(t, panelWithTenants())
	ctx := client.Context()
	forge, anvil := publication{Slug: "forge", Name: "The Forge"}, publication{Slug: "anvil", Name: "The Anvil"}
	for _, held := range []*publication{&forge, &anvil} {
		if err := model.Create(ctx, held); err != nil {
			t.Fatal(err)
		}
	}
	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/forge/meetups", map[string]any{
		"title":     "Rust Hanoi",
		"topics":    []string{"Rust"},
		"languages": []string{"Vietnamese"},
	}).AssertFound()
	client.ActingAs(&ada).WithoutRedirects().PostJSON("/admin/anvil/topic-tags", map[string]any{"tag_name": "Rust"}).AssertFound()
	if deleted, err := db.Table("tags").WhereEq("type", "topic:publication:"+key(anvil.ID)).Delete(ctx); err != nil || deleted != 1 {
		t.Errorf("The Anvil had %d topics: %v", deleted, err)
	}
	rust, err := spatie.From(ctx).Query(spatie.Selection{Type: new("topic:publication:" + key(forge.ID))}).Get(ctx)
	if err != nil || len(rust) != 1 {
		t.Fatalf("The Forge's topics are %+v: %v", rust, err)
	}
	vietnamese, err := spatie.From(ctx).Query(spatie.Selection{Type: new("language")}).Get(ctx)
	if err != nil || len(vietnamese) != 1 {
		t.Fatalf("the languages are %+v: %v", vietnamese, err)
	}

	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/forge/topic-tags").AssertOK()).
		AssertCountTableRecords(1).AssertCanSeeTableRecords(rust[0].ID)
	halogentest.ReadList(t, client.ActingAs(&ada).Get("/admin/anvil/topic-tags").AssertOK()).
		AssertCountTableRecords(0)
	client.ActingAs(&ada).GetJSON("/admin/anvil/meetups/fields/topics/options?search=Rust").AssertOK().
		AssertJSON([]map[string]any{})
	client.ActingAs(&ada).GetJSON("/admin/anvil/meetups/fields/languages/options?search=Viet").AssertOK().
		AssertJSON([]map[string]any{{"value": "Vietnamese", "label": "Vietnamese"}})
}

func TestAnImportReadsTheNamesOfACell(t *testing.T) {
	importing := meetupsResource().Import(func(m *meetup) *imports.Importer {
		return imports.New(imports.NewColumn(&m.Title), imports.NewColumn(&m.Topics))
	})
	client := newApp(t, halogen.NewPanel("admin", everyone).Renderer(react.New()).
		DatabaseNotifications(databasenotifications.New("notifications")).
		Plugins(plugin()).Resources(importing))
	ctx := client.Context()
	topic(t, ctx, "Rust")
	row := [][2]string{{"Title", "Rust Hanoi"}, {"Topics", `rust, Go,, Go, "Tea, coffee"`}}

	// Bao names no new topic.
	refused, err := halogentest.ImportRow(t, ctx, "admin", "", "meetups", &bao, row, nil)
	if err != nil || refused == halogentest.ImportOutcomeImported() {
		t.Fatalf("Bao's row is %s: %v", refused, err)
	}
	client.AssertDatabaseCount("meetups", 0)

	imported, err := halogentest.ImportRow(t, ctx, "admin", "", "meetups", &ada, row, nil)
	if err != nil || imported != halogentest.ImportOutcomeImported() {
		t.Fatalf("Ada's row is %s: %v", imported, err)
	}
	saved, err := model.Query[meetup]().First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	client.ActingAs(&bao).Get("/admin/meetups/"+key(saved.ID)+"/edit").AssertOK().
		AssertProp("record.topics", []string{"Rust", "Go", "Tea, coffee"})
}

func TestADeletedMeetupLeavesNoAssignmentBehind(t *testing.T) {
	client := newApp(t, panel())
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

func TestThePluginBringsItsVietnamese(t *testing.T) {
	ctx := lang.WithLocale(newApp(t, panel()).Context(), "vi")
	if label := lang.Get(ctx, "tags"); label != "thẻ" {
		t.Errorf("the label is %q", label)
	}
}
