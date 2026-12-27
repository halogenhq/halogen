// Package console runs Halogen's generators on an application of their own,
// whose tables a database holds, as --generate reads them.
package console

import (
	"cmp"
	"context"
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

func TestMakeResourceWritesItsOptionsAndTheManagersOfItsRelations(t *testing.T) {
	base := t.TempDir()
	write := func(path, source string) {
		t.Helper()
		if err := os.MkdirAll(filepath.Dir(filepath.Join(base, path)), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(base, path), []byte(source), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	write("go.mod", "module app\n\ngo 1.27\n")
	write("models/models.go", "package models\n\ntype Author struct {\n\tID int64\n\tName string\n\tEmail string\n\tPosts []Post `model:\"has_many\"`\n}\n\n"+
		"type Post struct {\n\tID int64\n\tTitle string\n\tAuthorID int64\n}\n\ntype Tag struct {\n\tID int64\n\tName string\n}\n\ntype Draft struct {\n\tID int64\n\tAuthors []Author `model:\"has_many\"`\n\tTags []Tag `model:\"belongs_to_many\"`\n}\n\ntype Settings struct {\n\tTheme string\n}\n")
	write("admin/posts.go", "package admin\n\nfunc Posts() { panels.NewResource[models.Post]() }\n\nfunc Labels() { panels.NewResource[models.Tag]() }\n")
	migration := func(ctx context.Context) error {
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
	}
	panel := halogen.NewPanel[models.User]("admin", func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())
	client := laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: []db.Migration{{Name: "0001_create_authors_table", Run: migration}},
		Packages:   []laravel.Package{console.New[models.User](), panel},
	}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base, "DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}), laraveltest.RefreshDatabase)

	client.Command("make:halogen-resource Author -G --simple --view").AssertSuccessful().
		AssertErrorOutputContains("Relation manager created at `admin/author_posts.go`.")
	assertHolds(t, read(t, base, "admin/authors.go"),
		"Simple().",
		"RecordTitleAttribute(func(p *models.Author) *string { return &p.Name }).",
		"View:    policies.ViewAuthor,",
		"form.NewTextInput(&p.Email).Email()",
		"Required().Unique(),",
		"RelationManagers(AuthorPosts())",
	)
	posts := read(t, base, "admin/author_posts.go")
	assertHolds(t, posts, "func AuthorPosts() *halogen.RelationManager[models.Author, models.Post, models.User] {", "form.NewTextInput(&r.Title)")
	if strings.Contains(posts, "AuthorID") {
		t.Errorf("the manager writes the key that its relation fills in:\n%s", posts)
	}

	client.Command("make:halogen-relation-manager Author Posts --dir desk").AssertFailed().
		AssertErrorOutputContains("the panel has no resource of Post, whose policy and scope bound the manager's records: run `laravel make:halogen-resource Post --dir desk` first")
	client.Command("make:halogen-resource Author -G --dir desk").AssertSuccessful().
		AssertErrorOutputContains("The panel has no resource of Post, so the resource has no manager of Posts. Run `laravel make:halogen-resource Post --dir desk`, then `laravel make:halogen-relation-manager Author Posts --dir desk`.")
	if source := read(t, base, "desk/authors.go"); strings.Contains(source, "RelationManagers(") {
		t.Errorf("the resource lists a manager that the panel can't boot with:\n%s", source)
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
