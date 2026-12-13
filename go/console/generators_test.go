package console

import (
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com"
	"go.laravel.com/laraveltest"
)

// operator is the user type of the generators' application.
type operator struct{}

func (operator) AuthIdentifier() string    { return "" }
func (operator) AuthPassword() string      { return "" }
func (operator) AuthRememberToken() string { return "" }

// application returns a client of an application whose base path is a new
// module, app, and the path.
func application(t *testing.T) (*laraveltest.Client, string) {
	t.Helper()
	base := t.TempDir()
	if err := os.WriteFile(filepath.Join(base, "go.mod"), []byte("module app\n\ngo 1.27\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client := laraveltest.New(t, laravel.Options{Commands: Commands[operator]()}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base}))

	return client, base
}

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

func TestInstallWritesTheTestThatThePanelBootsOnce(t *testing.T) {
	client, base := application(t)

	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/panel_test.go`, whose TestThePanelBoots fails on what would stop the panel from booting.")
	assertHolds(t, read(t, base, "admin/panel_test.go"),
		"package admin_test",
		`"app/admin"`,
		"halogentest.AssertPanelBoots(t, admin.Panel())",
	)

	if err := os.WriteFile(filepath.Join(base, "admin/panel_test.go"), []byte("package admin_test\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("The panel is at `admin/panel.go` already.").
		AssertErrorOutputMissing("panel_test.go")
	if test := read(t, base, "admin/panel_test.go"); test != "package admin_test\n" {
		t.Errorf("the panel's test was written again:\n%s", test)
	}
}

func TestStubsCopiesTheTemplatesThatTheGeneratorsPrefer(t *testing.T) {
	client, base := application(t)
	names, err := stubs.ReadDir("stubs")
	if err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:stubs").AssertSuccessful().
		AssertErrorOutputContains("Copied " + strconv.Itoa(len(names)) + " templates to stubs/halogen. The `make:halogen-*` commands write from them.")
	client.Command("halogen:stubs").AssertSuccessful().
		AssertErrorOutputContains("stubs/halogen has every template already. Pass --force to replace them with Halogen's.")

	stub := filepath.Join(base, "stubs/halogen/plugin.go.stub")
	if err := os.WriteFile(stub, []byte("// The application's own.\n"+read(t, base, "stubs/halogen/plugin.go.stub")), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-plugin Redirects").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/plugins/redirects.go"), "// The application's own.")

	client.Command("halogen:stubs -F").AssertSuccessful().AssertErrorOutputContains("Copied " + strconv.Itoa(len(names)) + " templates")
	if strings.Contains(read(t, base, "stubs/halogen/plugin.go.stub"), "The application's own.") {
		t.Error("--force kept the application's template")
	}
}

func TestMakePageWritesACustomPageAndItsPropsSchema(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-page ReportsPage --custom").AssertSuccessful().
		AssertErrorOutputContains("Page created at `admin/reports.go`.").
		AssertErrorOutputContains("Its props' schema created at `resources/js/halogen/reports.schema.json`.").
		AssertErrorOutputContains("List it with `.CustomPages(halogen.NewCustomPage(ReportsPage{}))` on the panel.")
	assertHolds(t, read(t, base, "admin/reports.go"),
		"type ReportsProps struct{}",
		`func (ReportsPage) Component() string { return "Reports" }`,
		`func (ReportsPage) Slug() string { return "reports" }`,
		"return viewPanel()(ctx, user)",
		"func (ReportsPage) Props(context.Context, *models.User, struct{}) (ReportsProps, error) {",
	)
	assertHolds(t, read(t, base, "resources/js/halogen/reports.schema.json"), `"title": "ReportsProps"`, "What the `Reports` component receives")

	client.Command("make:halogen-page Reports --custom").AssertFailed().AssertErrorOutputContains("`admin/reports.go` is there already")
	client.Command("make:halogen-page Settings").AssertFailed().AssertErrorOutputContains("make:halogen-page writes a custom page: pass --custom")
}

func TestMakeComponentWritesAnEntryOrARenderHook(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-component rating-stars --entry").AssertSuccessful().
		AssertErrorOutputContains("Use it as `RatingStars(&p.Field)` in an infolist.")
	assertHolds(t, read(t, base, "admin/rating_stars.go"),
		`"halogenhq.dev/halogen/entries"`,
		"func RatingStars[V any](field *V) *entries.CustomEntry {",
		`entries.NewCustomEntry(field, "RatingStars").Props(RatingStarsProps{})`,
	)
	client.Command("make:halogen-component DeadlineBanner --hook").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/deadline_banner.go"),
		`"app/models"`,
		"func DeadlineBanner(hook schema.RenderHook) *halogen.RenderHook[models.User] {",
	)
	assertHolds(t, read(t, base, "resources/js/halogen/deadline-banner.schema.json"), `"title": "DeadlineBannerProps"`)

	client.Command("make:halogen-component MapPicker").AssertFailed().AssertErrorOutputContains("pass --entry or --hook")
}

func TestMakePluginWritesAPluginBuiltForThisSchema(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-plugin seo-tools").AssertSuccessful().
		AssertErrorOutputContains("List it with `.Plugins(plugins.SeoTools{})` on the panel.")
	assertHolds(t, read(t, base, "admin/plugins/seo_tools.go"),
		"package plugins",
		`func (SeoTools) ID() string { return "seo-tools" }`,
		"func (SeoTools) Schema() int { return 1 }",
		"func (SeoTools) Register(*halogen.Panel[models.User]) {}",
	)
}

func TestInstallKeepsTheUsersNotificationsWithNotifications(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "models/user.go"), []byte("package models\n\ntype User struct {\n\tID int64\n\tEmail string\n}\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:install --renderer example.com/renderer --notifications").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/database_notifications.go`.").
		AssertErrorOutputContains("to `All` in `database/migrations/migrations.go`, then run `migrate`.").
		AssertErrorOutputContains("`Packages: []laravel.Package{renderer.New(), admin.Notifications, admin.Panel()}`")
	assertHolds(t, read(t, base, "admin/panel.go"), "DatabaseNotifications(Notifications)")
	assertHolds(t, read(t, base, "admin/database_notifications.go"), `var Notifications = databasenotifications.New("notifications")`)
	migrations, err := filepath.Glob(filepath.Join(base, "database/migrations/*_create_notifications_table.go"))
	if err != nil || len(migrations) != 1 {
		t.Fatalf("the migrations are %v", migrations)
	}
	migration, err := os.ReadFile(migrations[0])
	if err != nil {
		t.Fatal(err)
	}
	assertHolds(t, string(migration), "func createNotificationsTable(ctx context.Context) error", `table.ForeignID("user_id").Constrained().CascadeOnDelete()`)

	client.Command("halogen:install --renderer example.com/renderer --notifications").AssertSuccessful().
		AssertErrorOutputContains("Show the notifications with `.DatabaseNotifications(Notifications)` in `admin/panel.go`.").
		AssertErrorOutputContains("The notifications are at `admin/database_notifications.go` already.").
		AssertErrorOutputContains("The notifications' table has its migration at `database/migrations/")
}

func TestMakeResourceWritesItsSmokeAndSnapshotTests(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "database/factories"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "database/factories/user.go"), []byte("package factories\n\nvar User = 1\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("make:halogen-resource BlogPost").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/blog_posts_test.go`, whose first run writes the schema's snapshot for you to review and commit.").
		AssertErrorOutputContains("`admin/blog_posts_test.go` creates its BlogPost records with `factories.BlogPost`: give BlogPost a factory before you run it.").
		AssertErrorOutputMissing("its User records")
	assertHolds(t, read(t, base, "admin/blog_posts_test.go"),
		"package admin_test",
		`"app/database/factories"`,
		"func TestBlogPostsPassTheSmokeTest(t *testing.T) {",
		`halogentest.AssertResourceSmoke(t, client, "admin", admin.BlogPosts(), &user, func(ctx context.Context) (*models.BlogPost, error) {`,
		"record, err := factories.BlogPost.Create(ctx)",
		"// TestBlogPostsKeepTheirSchema keeps what a user sees of the blog posts'\n// form and table in testdata/snapshots/blog-posts.user.json.",
		`halogentest.AssertSchemaSnapshot(t, client, "admin", admin.BlogPosts(), &user, "user")`,
	)
}

func TestMakeClusterWritesOneSharedClusterInThePanelPackage(t *testing.T) {
	client, base := application(t)
	client.Command("make:halogen-cluster SiteSettingsCluster --dir staff").AssertSuccessful().AssertErrorOutputContains(".Cluster(SiteSettingsCluster)")
	assertHolds(t, read(t, base, "staff/site_settings_cluster.go"), "package staff", "/site-settings", `var SiteSettingsCluster = halogen.NewCluster("Site Settings").NavigationIcon("layout-grid")`)
	client.Command("make:halogen-cluster SiteSettings --dir staff").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-cluster SiteSettings --dir staff --force").AssertSuccessful()
	client.Command("make:halogen-cluster Website --dir ../admin").AssertFailed()
}

func TestMakePanelWritesAnotherPanelAndTheTestThatItBoots(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-panel ContributorPortal --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("Created the Contributor Portal panel in `contributorportal/panel.go`.").
		AssertErrorOutputContains("`contributorportal.Panel()`").
		AssertErrorOutputContains("give it a rule of its own in `contributorportal/panel.go`, then open /contributor-portal")
	assertHolds(t, read(t, base, "contributorportal/panel.go"),
		"package contributorportal",
		`halogen.NewPanel("contributor-portal", viewPanel())`,
		"Renderer(renderer.New())",
		`"app/models"`,
		"The Contributor Portal panel admits nobody",
	)
	assertHolds(t, read(t, base, "contributorportal/panel_test.go"), "halogentest.AssertPanelBoots(t, contributorportal.Panel())")

	client.Command("make:halogen-panel ContributorPortal --renderer example.com/renderer").AssertFailed().
		AssertErrorOutputContains("`contributorportal/panel.go` is there already")
	client.Command("make:halogen-panel ContributorPortal --renderer example.com/renderer --force").AssertSuccessful()
	client.Command("make:halogen-panel Admin --renderer example.com/renderer").AssertFailed().
		AssertErrorOutputContains("halogen:install writes the admin panel")
	client.Command("make:halogen-panel Write").AssertFailed().AssertErrorOutputContains("--renderer names the import path")
}
