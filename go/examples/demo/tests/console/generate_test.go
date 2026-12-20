// Package console runs Halogen's generators on an application of their own,
// whose tables a database holds, as --generate reads them.
package console

import (
	"cmp"
	"context"
	"fmt"
	"os"
	"path/filepath"
	"strings"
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
	"halogenhq.dev/halogen/console"
	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func read(t *testing.T, base, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(base, path))
	if err != nil {
		t.Fatal(err)
	}

	return string(data)
}

func assertHolds(t *testing.T, source string, wants ...string) {
	t.Helper()
	for _, want := range wants {
		if !strings.Contains(source, want) {
			t.Errorf("the file doesn't hold %s:\n%s", want, source)
		}
	}
}

func write(t *testing.T, base, path, source string) {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(filepath.Join(base, path)), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, path), []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
}

func application(t *testing.T, base string, migrated []db.Migration) *laraveltest.Client {
	t.Helper()
	panel := halogen.NewPanel[models.User]("admin", func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())

	return laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: migrated,
		Packages:   []laravel.Package{console.New[models.User](), panel},
	}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base, "DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}), laraveltest.RefreshDatabase)
}

func TestMakeResourceWritesItsOptionsAndTheManagersOfItsRelations(t *testing.T) {
	base := t.TempDir()
	write(t, base, "go.mod", "module app\n\ngo 1.27\n")
	write(t, base, "models/models.go", "package models\n\ntype Author struct {\n\tID int64\n\tName string\n\tEmail string\n\tPosts []Post `model:\"has_many\"`\n}\n\n"+
		"type Post struct {\n\tID int64\n\tTitle string\n\tAuthorID int64\n}\n\ntype Tag struct {\n\tID int64\n\tName string\n}\n\ntype Draft struct {\n\tID int64\n\tAuthors []Author `model:\"has_many\"`\n\tTags []Tag `model:\"belongs_to_many\"`\n}\n\ntype Settings struct {\n\tTheme string\n}\n")
	write(t, base, "admin/posts.go", "package admin\n\nfunc Posts() {}\n")
	client := application(t, base, []db.Migration{{Name: "0001_create_authors_table", Run: func(ctx context.Context) error {
		if err := schema.Create(ctx, "authors", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.String("email").Unique()
		}); err != nil {
			return err
		}
		if err := schema.Create(ctx, "drafts", func(table *schema.Blueprint) { table.ID() }); err != nil {
			return err
		}

		return schema.Create(ctx, "posts", func(table *schema.Blueprint) {
			table.ID()
			table.String("title")
			table.BigInteger("author_id")
		})
	}}})

	client.Command("make:halogen-resource Author -G --simple --view").AssertSuccessful().
		AssertErrorOutputContains("Relation manager created at `admin/author_posts.go`.")
	assertHolds(t, read(t, base, "admin/authors.go"),
		"Simple().",
		"RecordTitleAttribute(func(p *models.Author) *string { return &p.Name }).",
		"View:    each,",
		"form.NewTextInput(&p.Email).Email()",
		"Required().Unique(),",
		"RelationManagers(AuthorPosts())",
	)
	posts := read(t, base, "admin/author_posts.go")
	assertHolds(t, posts, "func AuthorPosts() *halogen.RelationManager[models.Author, models.Post, models.User] {", "form.NewTextInput(&r.Title)")
	if strings.Contains(posts, "AuthorID") {
		t.Errorf("the manager writes the key that its relation fills in:\n%s", posts)
	}

	// The tags have no table, so the command stops before it writes the manager of the authors.
	client.Command("make:halogen-resource Draft --generate").AssertFailed().AssertErrorOutputContains("the database has no tags table: run the migrations first")
	for _, file := range []string{"admin/draft_authors.go", "admin/drafts.go"} {
		if _, err := os.Stat(filepath.Join(base, file)); err == nil {
			t.Errorf("the command left %s behind", file)
		}
	}
	client.Command("make:halogen-relation-manager Draft Tags").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/draft_tags.go"), "return form.New()", `table.NewTextColumn(&r.ID).Label("ID").Sortable(),`)

	client.Command("make:halogen-resource --all").AssertSuccessful().
		AssertErrorOutputContains("Resource created at `admin/tags.go`.").
		AssertErrorOutputMissing("posts.go")
	assertHolds(t, read(t, base, "admin/tags.go"), "RecordTitleAttribute(func(p *models.Tag) *string { return &p.Name }).")
	if _, err := os.Stat(filepath.Join(base, "admin/settings.go")); err == nil {
		t.Error("--all wrote a resource over a struct with no ID")
	}
	client.Command("make:halogen-resource --all").AssertSuccessful().AssertErrorOutputContains("Every model has a resource already.")
	client.Command("make:halogen-resource Post --record-title-attribute slug").AssertFailed().AssertErrorOutputContains("Post has no column slug")
	client.Command("make:halogen-resource Post --all").AssertFailed().AssertErrorOutputContains("takes no MODEL")
}

func TestGenerateReadsTheMagazinesOwnModelsAndTables(t *testing.T) {
	base := t.TempDir()
	write(t, base, "go.mod", "module demo\n\ngo 1.27\n")
	if err := os.CopyFS(filepath.Join(base, "models"), os.DirFS("../../models")); err != nil {
		t.Fatal(err)
	}
	public, err := filepath.Abs("../../public")
	if err != nil {
		t.Fatal(err)
	}
	// The panels refuse to boot without their theme and their asset module.
	if err := os.Symlink(public, filepath.Join(base, "public")); err != nil {
		t.Fatal(err)
	}
	client := tests.New(t, laraveltest.Env(map[string]string{"APP_BASE_PATH": base}))
	// SQLite's varchar keeps no length.
	maxLength := func(length int) string {
		if db.From(client.Context()).Dialect() == db.SQLite {
			return ""
		}

		return fmt.Sprintf(".MaxLength(%d)", length)
	}

	client.Command("make:halogen-resource Venue --generate").AssertSuccessful().
		AssertErrorOutputContains("The location column of Venue is left out: the generator writes no field for JSON of the type Location, so add one by hand.")
	assertHolds(t, read(t, base, "admin/venues.go"),
		"form.NewTextInput(&p.Name)"+maxLength(255)+".Required(),",
		"form.NewTextInput(&p.CountryCode)"+maxLength(2)+".Required(),",
		"form.NewCheckboxList(&p.Amenities).EnumOptions(",
		"form.NewKeyValue(&p.Details),",
		"table.NewTextColumn(&p.Capacity).Numeric(0).Sortable(),",
	)

	client.Command("make:halogen-resource Meetup --generate").AssertSuccessful().
		AssertErrorOutputContains("The speakers column of Meetup is left out: the generator writes no field for a list of Speaker, so add one by hand, such as a Repeater of its fields.")
	meetups := read(t, base, "admin/meetups.go")
	assertHolds(t, meetups,
		`form.NewSelect(&p.VenueID).Relationship(&p.Venue, "name").Searchable(),`,
		"form.NewSelect(&p.Kind).EnumOptions(models.MeetupKindTalk, models.MeetupKindWorkshop, models.MeetupKindSocial),",
		"form.NewCheckboxList(&p.Audiences).EnumOptions(",
		"form.NewTagsInput(&p.Languages),",
		"form.NewRichEditor(&p.Description),",
		"form.NewKeyValue(&p.SlideNames),",
		"form.NewTextarea(&p.CancellationReason),",
		"table.ValueLabel(models.MeetupKindTalk, models.MeetupKindTalk.Label()),",
		`table.NewRelationshipSelectFilter(&p.Venue, "name").Searchable(),`,
		"table.NewSelectFilter(&p.Kind).EnumOptions(",
		"table.NewTernaryFilter(&p.Online),",
	)
	if strings.Contains(meetups, "table.NewTextColumn(&p.CancellationReason)") {
		t.Errorf("the list shows long text:\n%s", meetups)
	}
	// The agenda's manager reads its own table, whose time of day is text in Go.
	assertHolds(t, read(t, base, "admin/meetup_agenda_items.go"),
		"form.NewTextInput(&r.Title)"+maxLength(255)+".Required(),",
		"form.NewTimePicker(&r.StartsAt).Required(),",
	)
}
