package console

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const bootstrapSource = `// Package bootstrap configures the application.
package bootstrap

import (
	laravel "go.laravel.com"

	"halogenhq.dev/halogen/console"

	"app/commands" // The application's own.
	"app/models"
)

func Options() laravel.Options {
	return laravel.Options{
		Commands: commands.All,
		// Halogen's commands and its panels.
		Packages: []laravel.Package{console.New[models.User]()},
	}
}
`

const migrationsSource = `package migrations

import "go.laravel.com/db"

// All are the application's migrations.
var All = []db.Migration{
	// The framework's.
	{Name: "0001_create_users_table", Run: createUsersTable}, // First.
}
`

func put(t *testing.T, base, name, source string) {
	t.Helper()
	path := filepath.Join(base, name)
	if err := os.MkdirAll(filepath.Dir(path), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
}

func TestInstallListsThePanelAndItsMigrationsOnce(t *testing.T) {
	client, base := application(t)
	put(t, base, "bootstrap/app.go", bootstrapSource)
	put(t, base, "database/migrations/migrations.go", migrationsSource)

	const install = "halogen:install --renderer example.com/renderer --imports"
	client.Command(install).AssertSuccessful().
		AssertErrorOutputContains("Listed it in `bootstrap/app.go`.").
		AssertErrorOutputMissing("List it with").AssertErrorOutputMissing("to `All`")
	app, migrations := read(t, base, "bootstrap/app.go"), read(t, base, "database/migrations/migrations.go")
	want := strings.NewReplacer(
		"\t\"app/commands\"", "\t\"app/admin\"\n\t\"app/commands\"",
		"console.New[models.User]()}", "console.New[models.User](), admin.Panel()}",
	).Replace(bootstrapSource)
	if app != want {
		t.Errorf("bootstrap/app.go is\n%s\nnot\n%s", app, want)
	}
	assertHolds(t, migrations,
		"import (\n\t\"go.laravel.com/db\"\n\t\"go.laravel.com/workflow\"\n)",
		"\t// The framework's.\n\t{Name: \"0001_create_users_table\", Run: createUsersTable}, // First.\n\t{Name: \"",
		"_create_workflow_tables\", Run: workflow.CreateTables},\n",
		"_create_imported_rows_table\", Run: createImportedRowsTable},\n}\n",
	)

	client.Command(install).AssertSuccessful().AssertErrorOutputMissing("to `All`")
	if again := read(t, base, "bootstrap/app.go"); again != app {
		t.Errorf("a second run changed bootstrap/app.go:\n%s", again)
	}
	if again := read(t, base, "database/migrations/migrations.go"); again != migrations {
		t.Errorf("a second run changed migrations.go:\n%s", again)
	}
}

func TestMakePanelListsAnotherPanelInPackages(t *testing.T) {
	client, base := application(t)
	put(t, base, "bootstrap/app.go", strings.Replace(bootstrapSource, "{console.New[models.User]()}", "{\n\t\t\tconsole.New[models.User](), // The users' commands.\n\t\t}", 1))

	for range 2 {
		client.Command("make:halogen-panel Write --renderer example.com/renderer --force").AssertSuccessful()
	}
	app := read(t, base, "bootstrap/app.go")
	assertHolds(t, app, "\t\t\tconsole.New[models.User](), // The users' commands.\n\t\t\twrite.Panel(),\n\t\t},")
	if strings.Count(app, "write.Panel()") != 1 || strings.Count(app, `"app/write"`) != 1 {
		t.Errorf("the panel is listed more than once:\n%s", app)
	}
}

func TestMakeResourceListsTheResourceOnThePanel(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful()

	put(t, base, "models/blog_post.go", blogPost)
	put(t, base, "models/author.go", "package models\n\ntype Author struct {\n\tID int64\n}\n")
	client.Command("make:halogen-resource BlogPost").AssertSuccessful().
		AssertErrorOutputContains("Listed it in the panel's Resources in `admin/panel.go`.")
	assertHolds(t, read(t, base, "admin/panel.go"), "Renderer(renderer.New()).\n\t\tResources(BlogPosts())\n}")
	client.Command("make:halogen-resource Author").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/panel.go"), "Resources(BlogPosts(), Authors())\n}")
}

func TestARegistrationKeepsAFileThatIsLaidOutAnotherWay(t *testing.T) {
	const panel = "package admin\n\nfunc Panel() *halogen.Panel[models.User] {\n\treturn halogen.NewPanel(\"admin\", viewPanel).%s\n}\n"
	for name, source := range map[string]string{
		"no panel":          "package admin\n",
		"a list":            strings.Replace(panel, "%s", "Resources(resources()...)", 1),
		"another panel":     strings.Replace(panel, "%s", "Resources()", 1) + "\nvar other = halogen.NewPanel(\"other\", viewPanel)\n",
		"a file that fails": "package admin\n\nfunc {",
	} {
		base := t.TempDir()
		put(t, base, "admin/panel.go", source)
		if listed, err := registerOnPanel(base, "admin", "Resources", "Posts"); listed || err != nil {
			t.Errorf("%s: listed %t, %v", name, listed, err)
		}
		if kept := read(t, base, "admin/panel.go"); kept != source {
			t.Errorf("%s: the file is\n%s", name, kept)
		}
	}
	for name, source := range map[string]string{
		"a function":     strings.Replace(bootstrapSource, "[]laravel.Package{console.New[models.User]()}", "packages()", 1),
		"another admin":  strings.Replace(bootstrapSource, "app/commands", "example.com/admin", 1),
		"two of options": bootstrapSource + "\nvar other = laravel.Options{Packages: []laravel.Package{}}\n",
	} {
		base := t.TempDir()
		put(t, base, "bootstrap/app.go", source)
		if listed, err := registerPanel(base, "app/admin"); listed || err != nil {
			t.Errorf("%s: listed %t, %v", name, listed, err)
		}
		if kept := read(t, base, "bootstrap/app.go"); kept != source {
			t.Errorf("%s: the file is\n%s", name, kept)
		}
	}

	base := t.TempDir()
	put(t, base, "admin/panel.go", strings.Replace(panel, "%s", "\n\t\tResources(\n\t\t\tUsers(), // The team.\n\t\t).\n\t\tPages(SettingsPage())", 1))
	if listed, err := registerOnPanel(base, "admin", "Resources", "Posts"); !listed || err != nil {
		t.Fatalf("listed %t, %v", listed, err)
	}
	assertHolds(t, read(t, base, "admin/panel.go"), "\t\tResources(\n\t\t\tUsers(), // The team.\n\t\t\tPosts(),\n\t\t).\n\t\tPages(SettingsPage())")
}

func TestAPolicyThatImportsOnePackageTakesTheRest(t *testing.T) {
	client, base := application(t)
	put(t, base, "policies/tag.go", "package policies\n\nimport \"app/models\"\n\nfunc isPinned(tag *models.Tag) bool { return tag.ID == 1 }\n")
	client.Command("make:halogen-action Publish --model Tag").AssertSuccessful().
		AssertErrorOutputContains("Policy written to `policies/tag.go`.")
	assertHolds(t, read(t, base, "policies/tag.go"),
		"import (\n\t\"app/models\"\n\t\"context\"\n\t\"go.laravel.com/auth\"\n)",
		"func isPinned(",
		"func UpdateTag(*models.Tag) auth.Ability[models.User] {",
	)

	put(t, base, "policies/post.go", "package policies\n\nimport \"app/auth\"\n\nvar post = auth.Rule\n")
	client.Command("make:halogen-action Archive --model Post").AssertFailed().
		AssertErrorOutputContains("the imports of `policies/post.go` leave no place for those of `UpdatePost`")
	put(t, base, "models/post.go", "package models\n\ntype Post struct {\n\tID int64\n}\n")
	client.Command("make:halogen-resource Post").AssertFailed().AssertErrorOutputContains("leave no place for those of")
	for _, file := range []string{"admin/archive.go", "admin/posts.go"} {
		if _, err := os.Stat(filepath.Join(base, file)); err == nil {
			t.Errorf("%s calls an ability that no file declares", file)
		}
	}
}
