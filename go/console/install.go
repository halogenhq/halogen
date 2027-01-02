package console

import (
	"bytes"
	"cmp"
	"context"
	_ "embed"
	"errors"
	"flag"
	"fmt"
	"go/token"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"slices"
	"strings"

	"go.laravel.com/config"
	"go.laravel.com/console"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen/internal/safeurl"
)

// installCommand is halogen:install, which writes the application's admin panel
// for its models.User, drawn by the renderer that --renderer names or that
// the user picks, and the test that it boots, each once, and with the storage flags each
// store of the panel's that keeps its rows in the application's database,
// with its table's migration: the users' notifications (--notifications),
// their saved views of the lists (--saved-views), how they arrange the
// dashboards (--dashboard-layouts), the activity log (--activity-log), the discussions of records and pages (--discussions),
// the collaborative fields' drafts (--collaboration), the personal access
// tokens and the OAuth server with which AI clients act as the users (--ai),
// the assistant's conversations (--assistant), and the tables that run the
// imports (--imports). --agents writes the
// halogen agent skill to .agents/skills/halogen and prints the command that a
// coding agent starts the development server with. Once the panel exists,
// these flags need no --renderer.
type installCommand struct {
	dir      string
	renderer string
	stores   map[string]*bool
	agents   bool
	// The table of the panel's users.
	users string
}

const (
	skillFile     = ".agents/skills/halogen/SKILL.md"
	serverCommand = "go run -tags halogen_dev_mcp . halogen:mcp"
)

//go:embed agents/halogen/SKILL.md
var skill []byte

// Name returns the command's name.
func (*installCommand) Name() string { return "halogen:install" }

// Description returns the command's summary.
func (*installCommand) Description() string { return "Create the admin panel" }

// Flags declares --dir, the panel's package directory, --renderer, which
// names the renderer, and a flag of each store.
func (i *installCommand) Flags(flags *flag.FlagSet) {
	flags.StringVar(&i.dir, "dir", panelDir, "The panel's package directory, which is also its path")
	flags.StringVar(&i.renderer, "renderer", "", rendererUsage)
	i.stores = map[string]*bool{}
	for _, store := range stores {
		if i.stores[store.flag] == nil {
			i.stores[store.flag] = flags.Bool(store.flag, false, store.usage)
		}
	}
	flags.BoolVar(&i.agents, "agents", false, "Write the agent skill, and print the command that a coding agent starts the development server with")
}

type store struct {
	// Two stores may share a flag, whose usage is the first one's.
	flag, usage string
	// With no extension, and "" for the imports, which keep no store of the panel's.
	file, name, doc, constructor string
	// Whether the store's constructor takes the user type.
	user                       bool
	table, function, migration string
	// What the migration is called after, when the store has several tables and table is their prefix.
	tables string
	setter string
}

func (s store) migrationName() string {
	return "create_" + cmp.Or(s.tables, s.table+"_table")
}

var stores = []store{
	{
		flag: "notifications", usage: "Keep the users' notifications in the database, where the panel's bell reads them",
		file: "database_notifications", name: "Notifications", constructor: "databasenotifications.New",
		doc:   "keeps the users' notifications in the notifications table, which\n// the panel's bell shows. Each panel of the application takes the same.",
		table: "notifications", function: "createNotificationsTable", migration: "notifications_migration.go.stub",
		setter: ".DatabaseNotifications(Notifications)",
	},
	{
		flag: "saved-views", usage: "Keep the users' saved views of the lists in the database",
		file: "saved_views", name: "SavedViews", constructor: "savedviews.New",
		doc:   "keeps the views that users save of the panel's lists in the\n// saved_views table.",
		table: "saved_views", function: "createSavedViewsTable", migration: "saved_views_migration.go.stub",
		setter: ".SavedViews(SavedViews)",
	},
	{
		flag: "dashboard-layouts", usage: "Keep how each user arranges the dashboards in the database",
		file: "dashboard_layouts", name: "DashboardLayouts", constructor: "dashboardlayouts.New",
		doc:   "keeps how each user arranges the panel's dashboards in the\n// dashboard_layouts table.",
		table: "dashboard_layouts", function: "createDashboardLayoutsTable", migration: "dashboard_layouts_migration.go.stub",
		setter: ".DashboardLayouts(DashboardLayouts)",
	},
	{
		flag: "activity-log", usage: "Keep the panel's activity log in the database",
		file: "activity_log", name: "ActivityLog", constructor: "activitylog.New[models.User]", user: true,
		doc:   "keeps the history of the panel's writes in the activity_log\n// table.",
		table: "activity_log", function: "createActivityLogTable", migration: "activity_log_migration.go.stub",
		setter: ".ActivityLog(ActivityLog)",
	},
	{
		flag: "discussions", usage: "Keep the discussions of records and pages in the database",
		file: "discussions", name: "Discussions", constructor: "discussions.New[models.User]", user: true,
		doc:   "keeps the discussions of the panel's records and pages in the\n// halogen_discussion_messages table. Each panel of the application takes the\n// same.",
		table: "halogen_discussion_messages", function: "createDiscussionMessagesTable", migration: "discussions_migration.go.stub",
		setter: ".Discussions(Discussions)",
	},
	{
		flag: "discussions",
		file: "discussion_mutes", name: "DiscussionMutes", constructor: "discussions.NewMutes",
		doc:   "keeps the threads that users muted and the users who get no\n// email of the discussions in the halogen_discussion_mutes table.",
		table: "halogen_discussion_mutes", function: "createDiscussionMutesTable", migration: "discussion_mutes_migration.go.stub",
		setter: ".DiscussionMutes(DiscussionMutes)",
	},
	{
		flag: "collaboration", usage: "Keep the collaborative fields' drafts in the database",
		file: "collaboration_drafts", name: "CollaborationDrafts", constructor: "collaboration.New",
		doc:   "keeps the shared drafts of the panel's collaborative fields in\n// the halogen_collaboration_drafts table, one for each field of a record.",
		table: "halogen_collaboration_drafts", function: "createCollaborationDraftsTable", migration: "collaboration_migration.go.stub",
		setter: ".CollaborationDrafts(CollaborationDrafts)",
	},
	{
		flag: "ai", usage: "Serve the panel to AI clients over MCP, with personal access tokens and OAuth",
		file: "access_tokens", name: "AccessTokens", constructor: "ai.NewAccessTokens",
		doc:   "keeps the personal access tokens with which AI clients act\n// as the panel's users in the halogen_access_tokens table, hashed.",
		table: "halogen_access_tokens", function: "createAccessTokensTable", migration: "access_tokens_migration.go.stub",
		setter: ".AccessTokens(AccessTokens)",
	},
	{
		flag: "ai",
		file: "oauth", name: "OAuth", constructor: "ai.NewOAuthServer",
		doc:   "keeps the clients, consents, codes, tokens and identities of the\n// panel's OAuth server in the tables that start with halogen_oauth.",
		table: "halogen_oauth", tables: "halogen_oauth_tables", function: "createOAuthTables", migration: "oauth_migration.go.stub",
		setter: ".OAuth(OAuth)",
	},
	{
		flag: "assistant", usage: "Turn the panel's assistant on, and keep its conversations in the database",
		file: "conversations", name: "Conversations", constructor: "assistant.NewConversations",
		doc:   "keeps the users' conversations with the panel's assistant in the\n// halogen_conversations and halogen_conversation_messages tables, encrypted,\n// and the tokens that their steps spent in halogen_conversation_tokens.",
		table: "halogen_conversations", tables: "halogen_conversations_tables", function: "createConversationsTables", migration: "conversations_migration.go.stub",
		setter: ".Conversations(Conversations)",
	},
	{
		flag: "assistant",
		file: "screens", name: "Screens", constructor: "assistant.NewScreens",
		doc:   "keeps the screens that the panel's assistant composed and the users\n// saved in the halogen_screens table, as their queries.",
		table: "halogen_screens", function: "createScreensTable", migration: "screens_migration.go.stub",
		setter: ".Screens(Screens)",
	},
	{
		flag: "imports", usage: "Create the tables of the workflows that run the imports and of the rows that each import has written",
		table: "imported_rows", function: "createImportedRowsTable", migration: "imported_rows_migration.go.stub",
	},
}

func (i *installCommand) on(store store) bool {
	set, ok := i.stores[store.flag]

	return ok && *set
}

// Run writes the panel's package and says how to list it.
func (i *installCommand) Run(ctx context.Context, c *console.Console) error {
	if !token.IsIdentifier(i.dir) || token.IsKeyword(i.dir) {
		return console.Usagef("--dir %q isn't a Go package name, such as admin", i.dir)
	}
	base := config.From(ctx).App.BasePath
	display := filepath.ToSlash(filepath.Join(i.dir, "panel.go"))
	_, err := os.Stat(filepath.Join(base, i.dir, "panel.go"))
	hasPanel := err == nil
	if i.renderer != "" || !hasPanel {
		if i.renderer, err = rendererPackage(ctx, c, i.renderer); err != nil {
			return err
		}
	}
	module, err := modulePath(base)
	if err != nil {
		return err
	}
	var setters []string
	for _, store := range stores {
		if i.on(store) && store.setter != "" {
			setters = append(setters, store.setter)
		}
	}
	var imports []string
	if set := i.stores["ai"]; set != nil && *set {
		imports, setters = append(imports, "halogenhq.dev/halogen/mcp"), append(setters, ".MCP(mcp.New())")
	}
	if set := i.stores["assistant"]; set != nil && *set {
		imports, setters = append(imports, "halogenhq.dev/halogen/assistant"), append(setters, ".Assistant(assistant.New())")
	}
	data := map[string]any{
		"Package":      i.dir,
		"ID":           i.dir,
		"Title":        panelDir,
		"Module":       module,
		"Imports":      imports,
		"Renderer":     i.renderer,
		"RendererName": path.Base(i.renderer),
		"Setters":      setters,
	}
	// A flag for a panel that exists writes what the flag adds alone.
	created := fs.ErrExist
	if i.renderer != "" {
		source, err := render(base, "panel.go.stub", data)
		if err != nil {
			return err
		}
		created = create(filepath.Join(base, i.dir, "panel.go"), source)
	}
	switch {
	case exists(created):
		if i.renderer != "" {
			c.Warnf("The panel is at `%s` already.", display)
		}
		for _, setter := range setters {
			c.Warnf("Give the panel its store with `%s` in `%s`.", setter, display)
		}
	case created != nil:
		return created
	default:
		c.Successf("Panel created at `%s`.", display)
	}
	for _, store := range stores {
		if i.on(store) {
			if err := i.installStore(ctx, c, base, module, store); err != nil {
				return err
			}
		}
	}
	test := filepath.Join(i.dir, "panel_test.go")
	if err := write(base, test, "panel_test.go.stub", data); err == nil {
		c.Successf("Test created at `%s`.", filepath.ToSlash(test))
	} else if !exists(err) {
		return err
	}
	if i.agents {
		if err := installSkill(c, base); err != nil {
			return err
		}
	}
	if created != nil {
		return nil
	}
	// The console keeps standard input only when it's a terminal, and a test answers through its own reader.
	if _, ok := c.Input.(*os.File); ok {
		offerStar(ctx, c)
	}
	if err := listPanel(c, base, module, i.dir); err != nil {
		return err
	}
	steps := []string{"go mod tidy", "laravel migrate", "laravel make:halogen-user", "laravel dev"}
	if !i.migrates() && i.hasUsers(ctx) {
		steps = slices.Delete(steps, 1, 2)
	}
	for at, step := range steps {
		steps[at] = fmt.Sprintf("  %d. %s", at+1, step)
	}
	agents := ""
	if hasOtherSkills(base) {
		agents = "\nFor your coding agent: laravel halogen:install --agents"
		if i.dir != panelDir {
			agents += " --dir " + i.dir
		}
	}
	extension := ""
	if db.From(ctx).Dialect() == db.Postgres {
		extension = "\nThe search needs an extension of PostgreSQL: https://halogenhq.dev/go/docs/0.x/reference/databases#turning-on-accents-in-postgresql"
	}
	c.Successf("Your panel is ready. Next:\n\n%s\n\nThen open %s\nDocs: https://halogenhq.dev/go/docs/0.x/getting-started/quickstart%s%s",
		strings.Join(steps, "\n"), safeurl.Address(config.From(ctx).App.URL, "", "/"+i.dir), extension, agents)

	return nil
}

// Whether the application keeps skills for coding agents, and Halogen's isn't one.
func hasOtherSkills(base string) bool {
	if _, err := os.Stat(filepath.Join(base, ".agents", "skills")); err != nil {
		return false
	}
	_, err := os.Stat(filepath.Join(base, filepath.FromSlash(skillFile)))

	return errors.Is(err, fs.ErrNotExist)
}

func (i *installCommand) migrates() bool {
	return slices.ContainsFunc(stores, i.on)
}

// Without a database yet, the migrations come first too.
func (i *installCommand) hasUsers(ctx context.Context) bool {
	has, err := schema.HasTable(ctx, i.users)

	return err == nil && has
}

func (i *installCommand) installStore(ctx context.Context, c *console.Console, base, module string, store store) error {
	if store.file != "" {
		file := filepath.Join(i.dir, store.file+".go")
		imported := strings.SplitN(store.constructor, ".", 2)[0]
		err := write(base, file, "store.go.stub", map[string]any{
			"Package": i.dir, "Module": module, "Import": imported, "User": store.user,
			"Var": store.name, "Doc": store.doc, "Constructor": store.constructor, "Table": store.table,
		})
		switch {
		case exists(err):
			c.Warnf("The %s are at `%s` already.", store.flag, filepath.ToSlash(file))
		case err != nil:
			return err
		default:
			c.Successf("Created `%s`.", filepath.ToSlash(file))
		}
	}
	stamp := date.Now(ctx).UTC().Format("2006_01_02_150405")
	if store.flag == "imports" {
		// Laravel Go's workflow.CreateTables creates the tables of the workflows that run the imports.
		if err := listMigration(c, base, stamp+"_create_workflow_tables", "workflow.CreateTables", "go.laravel.com/workflow"); err != nil {
			return err
		}
	}
	written, err := filepath.Glob(filepath.Join(base, "database", "migrations", "*_"+store.migrationName()+".go"))
	if err != nil {
		return err
	}
	if len(written) > 0 {
		rel, err := filepath.Rel(base, written[0])
		if err != nil {
			return err
		}
		what := store.table + " table has its"
		if store.tables != "" {
			what = store.table + " tables have their"
		}
		c.Warnf("The %s migration at `%s` already.", what, filepath.ToSlash(rel))

		return listMigration(c, base, strings.TrimSuffix(filepath.Base(rel), ".go"), store.function, "")
	}
	key := "ForeignID"
	if store.migration != "imported_rows_migration.go.stub" {
		// A models package that doesn't parse leaves the key to the warning.
		models, _ := readModels(filepath.Join(base, "models"))
		if key, err = userKey(models); err != nil {
			return err
		}
		if key == "" {
			c.Warnf("Can't read models.User's key, so the %s table's user_id is a ForeignID.", store.table)
			key = "ForeignID"
		}
	}
	reference := "Constrained()"
	// Constrained finds the table by the column's name.
	if i.users != "" && i.users != "users" {
		reference = fmt.Sprintf("References(%q)", i.users)
	}
	name := stamp + "_" + store.migrationName()
	migration := filepath.Join("database", "migrations", name+".go")
	if err := write(base, migration, store.migration, map[string]string{"UserKey": key, "UserReference": reference}); err != nil {
		return err
	}
	c.Successf("Created `%s`. Run `migrate` to create its tables.", filepath.ToSlash(migration))

	return listMigration(c, base, name, store.function, "")
}

func installSkill(c *console.Console, base string) error {
	path := filepath.Join(base, filepath.FromSlash(skillFile))
	switch err := create(path, skill); {
	case err == nil:
		c.Successf("Created `%s`, the skill that points coding agents at Halogen's documentation.", skillFile)
	case !exists(err):
		return err
	default:
		written, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		if !bytes.Equal(written, skill) {
			c.Warnf("Left `%s` as it is, which differs from this Halogen's. Delete it and run `halogen:install --agents` again to replace it.", skillFile)
		}
	}
	c.Note("Register the server `halogen` with your coding agent, to start from the application's root", serverCommand)

	return nil
}

func userKey(models map[string]modelStruct) (string, error) {
	for _, field := range models["User"].fields {
		if field.column != "id" {
			continue
		}
		switch field.goType {
		case "int", "int16", "int32", "int64", "uint", "uint16", "uint32", "uint64":
			return "ForeignID", nil
		case "string":
			return "String", nil
		default:
			return "", fmt.Errorf("can't tell the column of models.User's %s key: write the migration by hand", field.goType)
		}
	}

	return "", nil
}
