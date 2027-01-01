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

func TestTheGeneratorsListWhatTheyWriteOnThePanel(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful()
	for _, made := range [][2]string{
		{"page Reports", "Listed it in the panel's Pages in `admin/panel.go`."},
		{"page Status --read-only", "Listed it in the panel's Pages in `admin/panel.go`."},
		{"page Profile --profile", "Set it as the panel's Profile in `admin/panel.go`."},
		{"page Account --profile", "Set it with `.Profile(AccountPage())` on the panel."},
		{"page Calendar --custom --element", "Listed Calendar in the Pages of the panel's asset module in `admin/panel.go`."},
		{"component Notice --hook --element", "Listed Notice in the Components of the panel's asset module in `admin/panel.go`."},
		{"component Rating --element", "Listed Rating in the Components of the panel's asset module in `admin/panel.go`."},
		{"component MapPicker", "Listed MapPicker in the Components of the panel's asset module in `admin/panel.go`."},
		{"plugin Redirects --element", "Listed it in the panel's Plugins in `admin/panel.go`."},
		{"theme", "Set it as the panel's Theme in `admin/panel.go`."},
	} {
		client.Command("make:halogen-" + made[0]).AssertSuccessful().AssertErrorOutputContains(made[1])
	}
	assertHolds(t, read(t, base, "admin/panel.go"),
		"\t\"app/admin/plugins\"\n\t\"app/models\"\n",
		`"halogenhq.dev/halogen/halogentest"`,
		"Renderer(renderer.New()).\n\t\tPages(ReportsPage(), StatusPage()).\n\t\tProfile(ProfilePage()).\n\t\tCustomPages(halogen.NewCustomPage(CalendarPage{})).\n\t\tAssetModules(",
		`halogen.NewAssetModule(halogen.CustomElements{}, "/halogen/elements.js").Pages("Calendar").Components("Notice", "Rating")`,
		`halogen.NewAssetModule(halogentest.New(), "/build/halogen-extensions/extensions.js").Components("MapPicker")`,
		"Plugins(plugins.Redirects{}).\n\t\tTheme(\"/build/halogen/theme.css\")\n}",
	)
}

func TestAComponentGoesInTheModuleThatThePanelLoads(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful()
	module := func(components string) string {
		return "package admin\n\nimport \"halogenhq.dev/halogen\"\n\nfunc elements() *halogen.AssetModule {\n\treturn halogen.NewAssetModule(halogen.CustomElements{}, \"/halogen/elements.js\").Components(" + components + ")\n}\n"
	}
	put(t, base, "admin/elements.go", module(`"Rating"`))
	panel := read(t, base, "admin/panel.go")
	client.Command("make:halogen-component Notice --hook --element").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/elements.go"), `.Components("Rating", "Notice")`)

	put(t, base, "admin/elements.go", module("names()..."))
	client.Command("make:halogen-component Byline --entry --element").AssertSuccessful().
		AssertErrorOutputContains("List it with `.Components(\"Byline\")` on the asset module `/halogen/elements.js` in `admin/elements.go`.")
	if kept := read(t, base, "admin/elements.go"); kept != module("names()...") {
		t.Errorf("the module is\n%s", kept)
	}
	if kept := read(t, base, "admin/panel.go"); kept != panel {
		t.Errorf("the panel loads the module twice:\n%s", kept)
	}
}

const taggedPost = "package models\n\ntype Post struct {\n\tID int64\n\tTitle string\n\tTags []Tag `model:\"belongs_to_many\"`\n}\n\ntype Tag struct {\n\tID int64\n\tName string\n}\n"

func TestTheGeneratorsAddWhatTheyWriteToTheResource(t *testing.T) {
	client, base := application(t)
	put(t, base, "models/post.go", taggedPost)
	put(t, base, "admin/tags.go", "package admin\n\nfunc Tags() *Resource[models.Tag] {\n\treturn panels.NewResource[models.Tag]()\n}\n")
	put(t, base, "admin/posts.go", postResource)

	for _, made := range [][2]string{
		{"relation-manager Post Tags", "Listed it in the post resource's RelationManagers in `admin/posts.go`."},
		{"exporter Post", "Set it as the post resource's Export in `admin/posts.go`."},
		{"importer Post", "Set it as the post resource's Import in `admin/posts.go`."},
	} {
		client.Command("make:halogen-" + made[0]).AssertSuccessful().AssertErrorOutputContains(made[1])
	}
	assertHolds(t, read(t, base, "admin/posts.go"), "\t\t}).\n\t\tRelationManagers(PostTags()).\n\t\tExport(PostExport).\n\t\tImport(PostImport)\n}")

	for name, source := range map[string]string{
		"its own export": strings.Replace(postResource, "\n\t\tForm(", "\n\t\tExport(posts).\n\t\tForm(", 1),
		"two resources":  postResource + "\nfunc Drafts() *Resource[models.Post] {\n\treturn panels.NewResource[models.Post]()\n}\n",
	} {
		put(t, base, "admin/posts.go", source)
		if err := os.Remove(filepath.Join(base, "admin/post_export.go")); err != nil {
			t.Fatal(err)
		}
		client.Command("make:halogen-exporter Post").AssertSuccessful().AssertErrorOutputContains("Set it with `.Export(PostExport)` on the post resource.")
		if kept := read(t, base, "admin/posts.go"); kept != source {
			t.Errorf("%s: the file is\n%s", name, kept)
		}
	}
}

func TestACallApartFromTheResourcesChainKeepsItsPlace(t *testing.T) {
	const tags = "package admin\n\nfunc Tags() *Resource[models.Tag] {\n\treturn panels.NewResource[models.Tag]().Export(tagExport)\n}\n"
	statement := strings.Replace(postResource, "\treturn panels", "\tposts := panels", 1)
	statement = strings.Replace(statement, "\t\t})\n}\n\nfunc publishing", "\t\t})\n\tposts.%s\n\n\treturn posts\n}\n\nfunc publishing", 1)
	const panel = "package admin\n\nfunc list(posts *Resource[models.Post]) {\n\tposts.%s\n}\n"
	managers, imported := ".RelationManagers(PostTags())", ".Import(PostImport)"
	for name, made := range map[string]struct{ posts, panel, command, line string }{
		"managers in a statement":   {strings.Replace(statement, "%s", "RelationManagers(comments())", 1), "", "relation-manager Post Tags", managers},
		"managers in another file":  {postResource, strings.Replace(panel, "%s", "RelationManagers(comments())", 1), "relation-manager Post Tags", managers},
		"an import in another file": {postResource, strings.Replace(panel, "%s", "Import(rows)", 1), "importer Post", imported},
		"an import with extra":      {strings.Replace(postResource, "\n\t\tForm(", "\n\t\tImportWithExtra(rows).\n\t\tForm(", 1), "", "importer Post", imported},
	} {
		t.Run(name, func(t *testing.T) {
			client, base := application(t)
			put(t, base, "models/post.go", taggedPost)
			put(t, base, "admin/tags.go", tags)
			put(t, base, "admin/posts.go", made.posts)
			if made.panel != "" {
				put(t, base, "admin/list.go", made.panel)
			}
			client.Command("make:halogen-" + made.command).AssertSuccessful().
				AssertErrorOutputContains("with `" + made.line + "` on the post resource.")
			if kept := read(t, base, "admin/posts.go"); kept != made.posts {
				t.Errorf("the file is\n%s", kept)
			}
			// The chain of another resource has an export of its own.
			client.Command("make:halogen-exporter Post").AssertSuccessful().
				AssertErrorOutputContains("Set it as the post resource's Export in `admin/posts.go`.")
		})
	}
}

func lists(n line) func(*listing) bool {
	return func(l *listing) bool { return l.list(isNewPanel, n) }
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
		if listed, err := register(base, "admin/panel.go", lists(line{method: "Resources", item: "Posts()"})); listed || err != nil {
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
	put(t, base, "admin/panel.go", strings.Replace(panel, "%s", "Pages(SettingsPage()).Tenant[models.Shop]().Resources()", 1))
	if listed, err := register(base, "admin/panel.go", lists(line{method: "Pages", item: "ReportsPage()"})); !listed || err != nil {
		t.Fatalf("listed %t, %v", listed, err)
	}
	assertHolds(t, read(t, base, "admin/panel.go"), ".Pages(SettingsPage(), ReportsPage()).Tenant[models.Shop]().Resources()")

	base = t.TempDir()
	put(t, base, "admin/panel.go", strings.Replace(panel, "%s", "\n\t\tResources(\n\t\t\tUsers(), // The team.\n\t\t).\n\t\tPages(SettingsPage())", 1))
	if listed, err := register(base, "admin/panel.go", lists(line{method: "Resources", item: "Posts()"})); !listed || err != nil {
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
