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

// read returns the file at path under base.
func read(t *testing.T, base, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(base, path))
	if err != nil {
		t.Fatal(err)
	}

	return string(data)
}

// assertHolds fails t unless source holds each of wants.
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
		"type Post struct {\n\tID int64\n\tTitle string\n\tAuthorID int64\n}\n\ntype Tag struct {\n\tID int64\n\tName string\n}\n\ntype Settings struct {\n\tTheme string\n}\n")
	write("admin/posts.go", "package admin\n\nfunc Posts() {}\n")
	migration := func(ctx context.Context) error {
		return schema.Create(ctx, "authors", func(table *schema.Blueprint) {
			table.ID()
			table.String("name")
			table.String("email").Unique()
		})
	}
	panel := halogen.NewPanel[models.User]("admin", func() auth.Ability[models.User] { return func(context.Context, *models.User) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())
	client := laraveltest.New(t, laravel.Options{
		Drivers:    []db.Driver{postgres.Driver, mysql.Driver, sqlite.Driver},
		Migrations: []db.Migration{{Name: "0001_create_authors_table", Run: migration}},
		Commands:   console.Commands(panel),
	}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base, "DATABASE_URL": cmp.Or(os.Getenv("DATABASE_URL"), "sqlite::memory:")}), laraveltest.RefreshDatabase)

	client.Command("make:halogen-resource Author --generate --simple --view").AssertSuccessful().
		AssertErrorOutputContains("Relation manager created at `admin/author_posts.go`.")
	assertHolds(t, read(t, base, "admin/authors.go"),
		"Simple().",
		"RecordTitleAttribute(func(p *models.Author) *string { return &p.Name }).",
		"View:    each,",
		"form.NewTextInput(&p.Email).Email()",
		"Required().Unique(),",
		"RelationManagers(AuthorPosts())",
	)
	assertHolds(t, read(t, base, "admin/author_posts.go"), "func AuthorPosts() *halogen.RelationManager[models.Author, models.Post, models.User] {")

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
