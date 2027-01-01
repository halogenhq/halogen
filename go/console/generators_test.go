package console

import (
	"context"
	"io/fs"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
	"testing/fstest"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/laraveltest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
)

type operator struct{ ID int64 }

func (operator) AuthIdentifier() string    { return "" }
func (operator) AuthPassword() string      { return "" }
func (operator) AuthRememberToken() string { return "" }

const blogPost = "package models\n\ntype BlogPost struct {\n\tID int64\n\tTitle string\n\tSummary *string\n}\n"

func application(t *testing.T) (*laraveltest.Client, string) {
	t.Helper()
	panel := halogen.NewPanel[operator]("admin", func() auth.Ability[operator] { return func(context.Context, *operator) error { return nil } }).Renderer(halogentest.NewFixtureRenderer())

	return applicationOf(t, New[operator](), panel)
}

func applicationOf(t *testing.T, packages ...laravel.Package) (*laraveltest.Client, string) {
	t.Helper()

	return applicationAt(t, "http://localhost", packages...)
}

func applicationAt(t *testing.T, address string, packages ...laravel.Package) (*laraveltest.Client, string) {
	t.Helper()
	base := t.TempDir()
	if err := os.WriteFile(filepath.Join(base, "go.mod"), []byte("module app\n\ngo 1.27\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client := laraveltest.New(t, laravel.Options{Packages: packages}, laraveltest.Env(map[string]string{"APP_BASE_PATH": base, "APP_URL": address}))

	return client, base
}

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

func TestInstallPrintsTheAddressBelowTheApplicationsPath(t *testing.T) {
	client, _ := applicationAt(t, "https://ann:secret@example.com/shop?theme=dark", New[operator]())

	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("Then open https://example.com/shop/admin\n")
}

func TestInstallWritesTheTestThatThePanelBootsOnce(t *testing.T) {
	client, base := application(t)

	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("Test created at `admin/panel_test.go`.").
		AssertErrorOutputContains("Your panel is ready. Next:\n\n  1. go mod tidy\n  2. laravel migrate\n  3. laravel make:halogen-user\n  4. laravel dev\n\n" +
			"Then open http://localhost/admin\nDocs: https://halogenhq.dev/go/docs/0.x/getting-started/quickstart\n")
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

func TestInstallAsksForTheRendererByItsName(t *testing.T) {
	for id, name := range map[string]string{"react": "React", "vue": "Vue", "svelte": "Svelte"} {
		client, base := application(t)
		client.Command("halogen:install", laraveltest.Answer("Which renderer draws the panel?", name)).AssertSuccessful()
		client.Command("halogen:install --dir desk --renderer " + id).AssertSuccessful()
		for _, panel := range []string{"admin/panel.go", "desk/panel.go"} {
			assertHolds(t, read(t, base, panel), `"halogenhq.dev/halogen/`+id+`"`, "Renderer("+id+".New())")
		}
	}

	client, _ := application(t)
	client.Command("halogen:install --renderer not-a-package").AssertFailed().AssertErrorOutputContains("pass react, vue or svelte, or the import path")
}

func TestStubsCopiesTheTemplatesThatTheGeneratorsPrefer(t *testing.T) {
	client, base := application(t)
	templates := len(halogentest.NewFixtureRenderer().Bundle().Stubs)
	if err := fs.WalkDir(stubs, "stubs", func(_ string, entry fs.DirEntry, err error) error {
		if err == nil && !entry.IsDir() {
			templates++
		}

		return err
	}); err != nil {
		t.Fatal(err)
	}
	count := strconv.Itoa(templates)

	client.Command("halogen:stubs").AssertSuccessful().
		AssertErrorOutputContains("Copied " + count + " templates to stubs/halogen. The `make:halogen-*` commands write from them.")
	client.Command("halogen:stubs").AssertSuccessful().
		AssertErrorOutputContains("stubs/halogen has every template already. Pass --force to replace them with Halogen's.")

	license := filepath.Join(base, "stubs/halogen/plugin/license.stub")
	if err := os.WriteFile(license, []byte("Ours, all rights reserved.\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-plugin Feeds --module --element --repository github.com/acme/acme-halogen-feeds").AssertSuccessful()
	if got := read(t, base, "packages/halogen-feeds/LICENSE"); got != "Ours, all rights reserved.\n" {
		t.Errorf("the plugin's license isn't the application's template: %s", got)
	}
	stub := filepath.Join(base, "stubs/halogen/plugin.go.stub")
	if err := os.WriteFile(stub, []byte("// The application's own.\n"+read(t, base, "stubs/halogen/plugin.go.stub")), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-plugin Redirects").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/plugins/redirects.go"), "// The application's own.")
	field := filepath.Join(base, "stubs/halogen/component.field.js.stub")
	if err := os.WriteFile(field, []byte("// The application's field.\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("make:halogen-component MapPicker").AssertSuccessful()
	assertHolds(t, read(t, base, "resources/js/halogen/components/map-picker.js"), "// The application's field.")

	client.Command("halogen:stubs -F").AssertSuccessful().AssertErrorOutputContains("Copied " + count + " templates")
	if strings.Contains(read(t, base, "stubs/halogen/plugin.go.stub"), "The application's own.") {
		t.Error("--force kept the application's template")
	}
}

func TestMakePageWritesACustomPageAndItsPropsSchema(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-page ReportsPage --custom").AssertSuccessful().
		AssertErrorOutputContains("Page created at `admin/reports.go`.").
		AssertErrorOutputContains("Its props' schema created at `resources/js/halogen/reports.schema.json`.").
		AssertErrorOutputContains("List it with `.CustomPages(halogen.NewCustomPage(ReportsPage{}))` on the panel.").
		AssertErrorOutputContains("Load the module with `.AssetModules(halogen.NewAssetModule(halogentest.New(), \"/build/halogen-extensions/extensions.js\").Pages(\"Reports\"))` on the panel.").
		AssertErrorOutputContains("Registered Reports in `resources/js/halogen-extensions.ts`.")
	assertHolds(t, read(t, base, "admin/reports.go"),
		"type ReportsProps struct{}",
		`func (ReportsPage) Component() string { return "Reports" }`,
		`func (ReportsPage) Slug() string { return "reports" }`,
		"return viewPanel()(ctx, user)",
		"func (ReportsPage) Props(context.Context, *models.User, struct{}) (ReportsProps, error) {",
	)
	assertHolds(t, read(t, base, "resources/js/halogen/reports.schema.json"), `"title": "ReportsProps"`, "What the `Reports` component receives")

	assertHolds(t, read(t, base, "resources/js/halogen/pages/reports.js"), "The `Reports` page.")
	assertHolds(t, read(t, base, "resources/js/halogen-extensions.ts"), "registerHalogenPage('Reports', () => import('./halogen/pages/reports'));")

	client.Command("make:halogen-page Reports --custom").AssertFailed().AssertErrorOutputContains("`admin/reports.go` is there already")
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
		AssertErrorOutputContains("Run: createNotificationsTable}` to `All` in `database/migrations/migrations.go`.").
		AssertErrorOutputContains("List it with `admin.Panel()` in Packages in `bootstrap/app.go`")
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
	assertHolds(t, string(migration), "func createNotificationsTable(ctx context.Context) error", `table.ForeignID("user_id").References("operators").CascadeOnDelete()`)

	client.Command("halogen:install --renderer example.com/renderer --notifications").AssertSuccessful().
		AssertErrorOutputContains("Give the panel its store with `.DatabaseNotifications(Notifications)` in `admin/panel.go`.").
		AssertErrorOutputContains("The notifications are at `admin/database_notifications.go` already.").
		AssertErrorOutputContains("The notifications table has its migration at `database/migrations/")
}

func TestInstallAddsToAPanelThatExistsWithoutItsRenderer(t *testing.T) {
	client, base := application(t)

	client.Command("halogen:install --imports").AssertFailed().
		AssertErrorOutputContains("name the renderer that draws the panel with --renderer: react, vue or svelte")

	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful()
	panel := read(t, base, "admin/panel.go")
	// What the doctor and the skill's warning tell the user to run.
	client.Command("halogen:install --imports").AssertSuccessful().
		AssertErrorOutputContains("Run: createImportedRowsTable}").
		AssertErrorOutputMissing("The panel is at")
	client.Command("halogen:install --agents").AssertSuccessful().
		AssertErrorOutputContains("Created `.agents/skills/halogen/SKILL.md`")
	if kept := read(t, base, "admin/panel.go"); kept != panel {
		t.Errorf("the panel was written again:\n%s", kept)
	}
}

func TestInstallWritesTheAgentSkillOnceAndKeepsAnEditedOne(t *testing.T) {
	client, base := application(t)
	const register = "go run -tags halogen_dev_mcp . halogen:mcp"

	client.Command("halogen:install --renderer example.com/renderer --agents").AssertSuccessful().
		AssertErrorOutputContains("Created `.agents/skills/halogen/SKILL.md`").
		AssertErrorOutputContains(register)
	written := read(t, base, skillFile)
	assertHolds(t, written, "name: halogen\n", register, "https://halogenhq.dev/llms.mdx/go/docs/0.x/llms.txt")

	client.Command("halogen:install --renderer example.com/renderer --agents").AssertSuccessful().
		AssertErrorOutputMissing("SKILL.md").
		AssertErrorOutputContains(register)

	edited := written + "\n## Our conventions\n\nPosts are articles.\n"
	if err := os.WriteFile(filepath.Join(base, skillFile), []byte(edited), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("halogen:install --renderer example.com/renderer --agents").AssertSuccessful().
		AssertErrorOutputContains("Left `.agents/skills/halogen/SKILL.md` as it is")
	if kept := read(t, base, skillFile); kept != edited {
		t.Errorf("the edited skill was written again:\n%s", kept)
	}
}

func TestInstallNamesTheAgentSkillWhereTheApplicationKeepsSkills(t *testing.T) {
	client, base := application(t)
	const offered = "For your coding agent: laravel halogen:install --agents"

	client.Command("halogen:install --renderer example.com/renderer").AssertSuccessful().AssertErrorOutputMissing(offered)
	if err := os.MkdirAll(filepath.Join(base, ".agents", "skills", "validation-and-input"), 0o755); err != nil {
		t.Fatal(err)
	}
	client.Command("halogen:install --renderer example.com/renderer --dir office").AssertSuccessful().
		AssertErrorOutputContains(offered + " --dir office\n")
	client.Command("halogen:install --renderer example.com/renderer --dir desk --agents").AssertSuccessful().
		AssertErrorOutputMissing(offered)
}

func TestInstallWritesEachStoreWithItsMigration(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "models/user.go"), []byte("package models\n\ntype User struct {\n\tID string\n}\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:install --renderer example.com/renderer --saved-views --dashboard-layouts --activity-log --discussions --collaboration --imports").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/saved_views.go`.").
		AssertErrorOutputContains("Run: createSavedViewsTable}").
		AssertErrorOutputContains("Run: createDashboardLayoutsTable}").
		AssertErrorOutputContains("Run: createActivityLogTable}").
		AssertErrorOutputContains("Run: createDiscussionMessagesTable}").
		AssertErrorOutputContains("Run: createCollaborationDraftsTable}").
		AssertErrorOutputContains("Run: createImportedRowsTable}").
		AssertErrorOutputContains("_create_workflow_tables\", Run: workflow.CreateTables}` to `All`").
		AssertErrorOutputContains("List it with `admin.Panel()` in Packages in `bootstrap/app.go`")
	assertHolds(t, read(t, base, "admin/panel.go"),
		"Renderer(renderer.New()).\n\t\tSavedViews(SavedViews).\n\t\tDashboardLayouts(DashboardLayouts).\n\t\tActivityLog(ActivityLog).\n\t\tDiscussions(Discussions).\n\t\tDiscussionMutes(DiscussionMutes).\n\t\tCollaborationDrafts(CollaborationDrafts)\n}",
	)
	assertHolds(t, read(t, base, "admin/saved_views.go"), `var SavedViews = savedviews.New("saved_views")`)
	assertHolds(t, read(t, base, "admin/dashboard_layouts.go"), `var DashboardLayouts = dashboardlayouts.New("dashboard_layouts")`)
	assertHolds(t, read(t, base, "admin/activity_log.go"), `"app/models"`, `var ActivityLog = activitylog.New[models.User]("activity_log")`)
	assertHolds(t, read(t, base, "admin/discussions.go"), `var Discussions = discussions.New[models.User]("halogen_discussion_messages")`)
	assertHolds(t, read(t, base, "admin/collaboration_drafts.go"), `var CollaborationDrafts = collaboration.New("halogen_collaboration_drafts")`)
	migration := func(table string) string {
		found, err := filepath.Glob(filepath.Join(base, "database/migrations/*_create_"+table+"_table.go"))
		if err != nil || len(found) != 1 {
			t.Fatalf("the migrations of %s are %v", table, found)
		}
		source, err := os.ReadFile(found[0])
		if err != nil {
			t.Fatal(err)
		}
		return string(source)
	}
	assertHolds(t, migration("saved_views"), `table.String("user_id").References("operators").CascadeOnDelete()`)
	assertHolds(t, migration("dashboard_layouts"), `table.String("user_id").References("operators").CascadeOnDelete()`, `table.Unique("user_id", "panel", "dashboard")`)
	assertHolds(t, migration("activity_log"), `table.String("user_id").Nullable().References("operators").NullOnDelete()`)
	assertHolds(t, migration("activity_log"), `table.Text("record_title").Nullable()`)
	assertHolds(t, migration("activity_log"), `table.JSON("origin").Nullable()`)
	assertHolds(t, migration("activity_log"), `table.ULID("restored_from").Nullable()`)
	assertHolds(t, migration("halogen_discussion_messages"), `Name("halogen_discussion_messages_context_index")`)
	assertHolds(t, migration("halogen_discussion_messages"), `table.JSON("answer_read").Nullable()`)
	assertHolds(t, read(t, base, "admin/discussion_mutes.go"), `var DiscussionMutes = discussions.NewMutes("halogen_discussion_mutes")`)
	assertHolds(t, migration("halogen_discussion_mutes"), `table.String("user_id").References("operators").CascadeOnDelete()`, `table.Unique("user_id", "panel", "thread_id")`)
	assertHolds(t, migration("halogen_collaboration_drafts"), `db.Exec(ctx, "ALTER TABLE halogen_collaboration_drafts MODIFY state longblob NOT NULL")`)
	assertHolds(t, migration("imported_rows"), `table.Primary("import_id", "line")`)

	if err := os.WriteFile(filepath.Join(base, "database/migrations/migrations.go"), []byte("package migrations\n\nvar All = []db.Migration{{Run: workflow.CreateTables}}\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("halogen:install --renderer example.com/renderer --imports").AssertSuccessful().
		AssertErrorOutputMissing("workflow.CreateTables").
		AssertErrorOutputContains("The imported_rows table has its migration at `database/migrations/")
}

func TestInstallOpensThePanelToAIClientsWithAI(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "models/user.go"), []byte("package models\n\ntype User struct {\n\tID int64\n}\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:install --renderer example.com/renderer --ai").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/access_tokens.go`.").
		AssertErrorOutputContains("Created `admin/oauth.go`.").
		AssertErrorOutputContains("Run: createAccessTokensTable}").
		AssertErrorOutputContains("Run: createOAuthTables}")
	assertHolds(t, read(t, base, "admin/panel.go"),
		`"halogenhq.dev/halogen/mcp"`,
		"Renderer(renderer.New()).\n\t\tAccessTokens(AccessTokens).\n\t\tOAuth(OAuth).\n\t\tMCP(mcp.New())\n}",
	)
	assertHolds(t, read(t, base, "admin/access_tokens.go"), `var AccessTokens = ai.NewAccessTokens("halogen_access_tokens")`)
	assertHolds(t, read(t, base, "admin/oauth.go"), `var OAuth = ai.NewOAuthServer("halogen_oauth")`)
	for pattern, want := range map[string][]string{
		"*_create_halogen_access_tokens_table.go": {"func createAccessTokensTable(ctx context.Context) error", `table.ForeignID("user_id").References("operators").CascadeOnDelete()`},
		"*_create_halogen_oauth_tables.go":        {"func createOAuthTables(ctx context.Context) error", `table.String("resource")`, `table.Unique("user_id", "oauth_client_id", "resource")`},
	} {
		found, err := filepath.Glob(filepath.Join(base, "database/migrations", pattern))
		if err != nil || len(found) != 1 {
			t.Fatalf("the migrations of %s are %v", pattern, found)
		}
		source, err := os.ReadFile(found[0])
		if err != nil {
			t.Fatal(err)
		}
		assertHolds(t, string(source), want...)
	}

	client.Command("halogen:install --renderer example.com/renderer --ai").AssertSuccessful().
		AssertErrorOutputContains("The halogen_access_tokens table has its migration at `database/migrations/").
		AssertErrorOutputContains("The halogen_oauth tables have their migration at `database/migrations/")
}

func TestInstallTurnsTheAssistantOnWithAssistant(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "models/user.go"), []byte("package models\n\ntype User struct {\n\tID int64\n}\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:install --renderer example.com/renderer --assistant").AssertSuccessful().
		AssertErrorOutputContains("Created `admin/conversations.go`.").
		AssertErrorOutputContains("Run: createConversationsTables}").
		AssertErrorOutputContains("Created `admin/screens.go`.").
		AssertErrorOutputContains("Run: createScreensTable}")
	assertHolds(t, read(t, base, "admin/panel.go"),
		`"halogenhq.dev/halogen/assistant"`,
		"Renderer(renderer.New()).\n\t\tConversations(Conversations).\n\t\tScreens(Screens).\n\t\tAssistant(assistant.New())\n}",
	)
	assertHolds(t, read(t, base, "admin/conversations.go"), `var Conversations = assistant.NewConversations("halogen_conversations")`)
	assertHolds(t, read(t, base, "admin/screens.go"), `var Screens = assistant.NewScreens("halogen_screens")`)
	screens, err := filepath.Glob(filepath.Join(base, "database/migrations", "*_create_halogen_screens_table.go"))
	if err != nil || len(screens) != 1 {
		t.Fatalf("the screens' migrations are %v", screens)
	}
	table, err := os.ReadFile(screens[0])
	if err != nil {
		t.Fatal(err)
	}
	assertHolds(t, string(table), "func createScreensTable(ctx context.Context) error",
		`table.ForeignID("user_id").References("operators").CascadeOnDelete()`, `table.Index("panel", "shared")`)
	found, err := filepath.Glob(filepath.Join(base, "database/migrations", "*_create_halogen_conversations_tables.go"))
	if err != nil || len(found) != 1 {
		t.Fatalf("the conversations' migrations are %v", found)
	}
	source, err := os.ReadFile(found[0])
	if err != nil {
		t.Fatal(err)
	}
	assertHolds(t, string(source), "func createConversationsTables(ctx context.Context) error",
		`table.ForeignID("user_id").References("operators").CascadeOnDelete()`, `table.Unique("conversation_id", "position")`,
		`schema.Create(ctx, "halogen_conversation_tokens"`, `table.Index("user_id", "created_at")`)

	client.Command("halogen:install --renderer example.com/renderer --assistant").AssertSuccessful().
		AssertErrorOutputContains("The halogen_conversations tables have their migration at `database/migrations/")
}

func TestMakeResourceWritesItsSmokeTest(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "database/factories"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "database/factories/user.go"), []byte("package factories\n\nvar User = 1\n"), 0o644); err != nil {
		t.Fatal(err)
	}

	put(t, base, "models/blog_post.go", blogPost)
	client.Command("make:halogen-resource BlogPost", laraveltest.Answer("Who may view, create, update and delete blog posts?", "Everyone who may open the panel")).AssertSuccessful().
		AssertErrorOutputContains("`ViewAnyBlogPost`, `CreateBlogPost`, `UpdateBlogPost`, `DeleteBlogPost` let every panel user in: narrow them to the application's rules before you deploy.").
		AssertErrorOutputContains("Created `admin/blog_posts_test.go`.").
		AssertErrorOutputContains("`admin/blog_posts_test.go` creates its BlogPost records with `factories.BlogPost`: give BlogPost a factory before you run it.").
		AssertErrorOutputMissing("its User records")
	assertHolds(t, read(t, base, "admin/blog_posts_test.go"),
		"package admin_test",
		`"app/database/factories"`,
		"func TestBlogPostsPassTheSmokeTest(t *testing.T) {",
		`halogentest.AssertResourceSmoke(t, client, "admin", admin.BlogPosts(), &user, func(ctx context.Context) (*models.BlogPost, error) {`,
		"record, err := factories.BlogPost.Create(ctx)",
	)
	if tests := read(t, base, "admin/blog_posts_test.go"); strings.Contains(tests, "t.Skip") {
		t.Errorf("a test of an open policy is skipped:\n%s", tests)
	}
}

func TestMakeResourceWritesAPolicyThatRefusesEveryoneWithoutAnAnswer(t *testing.T) {
	client, base := application(t)
	put(t, base, "models/blog_post.go", blogPost)
	client.Command("make:halogen-resource BlogPost --view").AssertSuccessful().
		AssertErrorOutputContains("The fields of BlogPost go without the lengths, the unique checks and the long text that its table would give").
		AssertErrorOutputContains("Nobody passes `ViewAnyBlogPost`, `CreateBlogPost`, `UpdateBlogPost`, `DeleteBlogPost`, `ViewBlogPost` until you write the rules.").
		AssertErrorOutputContains("It is skipped while the policy refuses everyone: write the policy, then remove `t.Skip`.")
	assertHolds(t, read(t, base, "admin/blog_posts.go"), "form.NewTextInput(&p.Title).Required(),\n\t\tform.NewTextInput(&p.Summary),\n", "table.NewTextColumn(&p.Title).Searchable().Sortable(),")
	policy := read(t, base, "policies/blog_post.go")
	assertHolds(t, policy, `return auth.Deny("Nobody may list blog posts yet.")`)
	if strings.Contains(policy, "return nil") || strings.Count(policy, "auth.Deny(") != 5 {
		t.Errorf("the policy lets someone in:\n%s", policy)
	}
	if tests := read(t, base, "admin/blog_posts_test.go"); !strings.Contains(tests, "\tt.Skip(") {
		t.Errorf("a test of a policy that refuses everyone isn't skipped:\n%s", tests)
	}
}

func TestMakeResourceSearchesTheTitleInThePalette(t *testing.T) {
	client, base := application(t)
	if err := os.MkdirAll(filepath.Join(base, "models"), 0o755); err != nil {
		t.Fatal(err)
	}
	source := "package models\n\ntype Tag struct {\n\tID    int64  `json:\"id\"`\n\tName  string `json:\"name\"`\n\tRank  int    `json:\"rank\"`\n\tToken string `json:\"-\"`\n}\n"
	if err := os.WriteFile(filepath.Join(base, "models/tag.go"), []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("make:halogen-resource Tag").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/tags.go"),
		"RecordTitleAttribute(func(p *models.Tag) *string { return &p.Name }).\n\t\tGloballySearchableAttributes(func(p *models.Tag) []any { return []any{&p.Name} }).\n",
	)

	for _, column := range []string{"rank", "token"} {
		dir := "by" + column
		client.Command("make:halogen-resource Tag --dir " + dir + " --record-title-attribute " + column).AssertSuccessful()
		if written := read(t, base, dir+"/tags.go"); !strings.Contains(written, "RecordTitleAttribute(") || strings.Contains(written, "GloballySearchableAttributes") {
			t.Errorf("the resource that the %s names is\n%s", column, written)
		}
	}
}

func TestMakeClusterWritesOneSharedClusterInThePanelPackage(t *testing.T) {
	client, base := application(t)
	client.Command("make:halogen-cluster SiteSettingsCluster --dir staff").AssertSuccessful().AssertErrorOutputContains(".Cluster(SiteSettingsCluster)")
	assertHolds(t, read(t, base, "staff/site_settings_cluster.go"), "package staff", "/site-settings", `var SiteSettingsCluster = halogen.NewCluster("Site Settings").NavigationIcon(schema.IconLayoutGrid)`, `"halogenhq.dev/halogen/schema"`)
	client.Command("make:halogen-cluster SiteSettings --dir staff").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-cluster SiteSettings --dir staff --force").AssertSuccessful()
	client.Command("make:halogen-cluster Website --dir ../admin").AssertFailed()
}

func TestMakeDashboardListsItOnThePanel(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer react").AssertSuccessful()

	client.Command("make:halogen-dashboard SalesReport").AssertSuccessful().
		AssertErrorOutputContains("Dashboard created at `admin/sales_report_dashboard.go`.").
		AssertErrorOutputContains("Listed it in the panel's Dashboards in `admin/panel.go`.").
		AssertErrorOutputMissing("Widget created")
	assertHolds(t, read(t, base, "admin/sales_report_dashboard.go"),
		"func SalesReportDashboard() *halogen.Dashboard[models.User, struct{}] {",
		"return panels.NewDashboard[struct{}](\"sales-report\").\n\t\tTitle(\"Sales Report\")\n}",
	)
	assertHolds(t, read(t, base, "admin/panel.go"), "Dashboards(SalesReportDashboard())\n}")
	client.Command("make:halogen-dashboard SalesReportDashboard").AssertFailed().AssertErrorOutputContains("is there already")
	client.Command("make:halogen-dashboard SalesReport --force").AssertSuccessful()
	client.Command("make:halogen-dashboard Dashboard").AssertFailed().AssertErrorOutputContains("isn't an exported Go name")
}

func TestTheHomeOpensOnTheFiguresOfThePanelsRecords(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer react").AssertSuccessful()
	for _, model := range []string{"Order", "Customer"} {
		put(t, base, "models/"+strings.ToLower(model)+".go", "package models\n\ntype "+model+" struct {\n\tID int64\n}\n")
		client.Command("make:halogen-resource " + model).AssertSuccessful()
	}

	client.Command("make:halogen-dashboard Home --home").AssertSuccessful().
		AssertErrorOutputContains("Widget created at `admin/widgets/home_stats.go`.")
	assertHolds(t, read(t, base, "admin/home_dashboard.go"),
		"HomeDashboard is the panel's home.",
		"panels.NewDashboard[struct{}](\"\").\n\t\tWidgets(halogenwidgets.New(widgets.HomeStats{}))\n}",
	)
	assertHolds(t, read(t, base, "admin/widgets/home_stats.go"),
		"// HomeStats counts the customers and orders that the user may list.",
		"if auth.Authorize(ctx, policies.ViewAnyCustomer()) == nil {",
		"if auth.Authorize(ctx, policies.ViewAnyOrder()) == nil {",
	)
	client.Command("make:halogen-dashboard Home --home --force").AssertSuccessful().AssertErrorOutputMissing("Widget created")
}

func TestAPanelHasOneHome(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer react").AssertSuccessful()
	put(t, base, "admin/home_dashboard.go", "package admin\n\nvar notes = 1\n")
	client.Command("make:halogen-dashboard Home --home --force").AssertFailed().
		AssertErrorOutputContains("`admin/home_dashboard.go` holds something other than HomeDashboard. Move it first")
	put(t, base, "admin/home_dashboard.go", "package admin\n\nfunc HomeDashboard() *halogen.Dashboard[models.User, struct{}] {\n\treturn panels.NewDashboard[struct{}](\"\")\n}\n")

	client.Command("make:halogen-dashboard Home --home --force").AssertSuccessful()
	assertHolds(t, read(t, base, "admin/widgets/home_stats.go"), "return widgets.NewStatsOverview(userCount), nil")
	panel := read(t, base, "admin/panel.go")
	for _, command := range []string{"make:halogen-dashboard Start --home", "make:halogen-dashboard Start --home --force"} {
		client.Command(command).AssertFailed().
			AssertErrorOutputContains("the panel has a home, HomeDashboard in `admin/home_dashboard.go`, and a panel has one")
	}
	for _, file := range []string{"admin/start_dashboard.go", "admin/widgets/start_stats.go"} {
		if _, err := os.Stat(filepath.Join(base, file)); err == nil {
			t.Errorf("the refused home writes %s", file)
		}
	}
	if read(t, base, "admin/panel.go") != panel {
		t.Error("the refused home changes the panel")
	}
}

func TestAHomeThatCannotBeWrittenLeavesNoFile(t *testing.T) {
	client, base := application(t)
	client.Command("halogen:install --renderer react").AssertSuccessful()
	put(t, base, "admin/widgets", "")

	client.Command("make:halogen-dashboard Home --home").AssertFailed()
	if _, err := os.Stat(filepath.Join(base, "admin/home_dashboard.go")); err == nil {
		t.Error("the dashboard is written without its widget")
	}
}

func TestMakePanelWritesAnotherPanelAndTheTestThatItBoots(t *testing.T) {
	client, base := application(t)

	client.Command("make:halogen-panel ContributorPortal --renderer example.com/renderer").AssertSuccessful().
		AssertErrorOutputContains("Created the Contributor Portal panel in `contributorportal/panel.go`.").
		AssertErrorOutputContains("`contributorportal.Panel()`").
		AssertErrorOutputContains("give it a rule of its own in `contributorportal/panel.go`, then open /contributor-portal")
	assertHolds(t, read(t, base, "contributorportal/panel.go"),
		"package contributorportal",
		`halogen.NewPanel("contributor-portal", viewPanel)`,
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
	client.Command("make:halogen-panel Write").AssertFailed().AssertErrorOutputContains("with --renderer: react, vue or svelte")
	client.Command("make:halogen-panel Write --renderer svelte").AssertSuccessful()
	assertHolds(t, read(t, base, "write/panel.go"), `"halogenhq.dev/halogen/svelte"`, "Renderer(svelte.New())")
}

func TestLangAddsHalogensMessagesAndKeepsTheTranslations(t *testing.T) {
	client, base := application(t)

	client.Command("halogen:lang vi").AssertSuccessful().AssertErrorOutputContains("Halogen has its own messages for `vi`.")
	client.Command("halogen:lang ru").AssertSuccessful().
		AssertErrorOutputContains("messages added to `lang/ru.json`.").
		AssertErrorOutputContains("Register your translations with `Translations: lang.Files`")
	assertHolds(t, read(t, base, "lang/lang.go"), "//go:embed *.json")
	written := read(t, base, "lang/ru.json")
	assertHolds(t, written, `"Save": ""`, "\"one\": \"\",\n        \"few\": \"\",\n        \"many\": \"\",\n        \"other\": \"\"")

	translated := strings.Replace(written, `"Save": ""`, `"Save": "Сохранить"`, 1)
	if err := os.WriteFile(filepath.Join(base, "lang/ru.json"), []byte(translated), 0o644); err != nil {
		t.Fatal(err)
	}
	client.Command("halogen:lang ru").AssertSuccessful().AssertErrorOutputContains("No messages to add to `lang/ru.json`.")
	if got := read(t, base, "lang/ru.json"); got != translated {
		t.Errorf("the file was rewritten:\n%s", got)
	}
}

func TestLangFillsInTheCommunitysTranslations(t *testing.T) {
	client, base := application(t)
	if err := os.Mkdir(filepath.Join(base, "lang"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(base, "lang/es_MX.json"), []byte(`{"Save": "Grabar", "Cancel": ""}`), 0o644); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:lang es-mx").AssertSuccessful().
		AssertErrorOutputContains("messages added to `lang/es_MX.json`.").
		AssertErrorOutputContains("Nobody who reads the language has reviewed them.")
	assertHolds(t, read(t, base, "lang/es_MX.json"), `"Save": "Grabar"`, `"Cancel": "Cancelar"`, `"other": ":count registros"`)
}

// A plugin's texts, one of which Vietnamese writes as English does.
type album struct{}

func (album) Register(app *laravel.Registrar) error {
	app.Translations(fstest.MapFS{"vi.json": {Data: []byte(`{"Video": "Video"}`)}})

	return nil
}

func TestLangFillsInThePluginsOfTheApplication(t *testing.T) {
	client, base := applicationOf(t, New[operator](), album{})

	client.Command("halogen:lang es").AssertSuccessful()
	written := read(t, base, "lang/es.json")
	assertHolds(t, written, `"Video": "Vídeo"`)
	if strings.Contains(written, `"No archives"`) {
		t.Error("the file holds a text of a plugin that the application lacks")
	}
}
