package panel

import (
	"context"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"strings"
	"sync"
	"sync/atomic"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

	"demo/bootstrap"
	"demo/database/migrations"
	"demo/models"
	"demo/tests"
)

// halogen:doctor and the readiness route, which the deploy checks before a
// release takes traffic: The Forge's tables match its resources, each
// title's lists read indexes after the title's column, a migration that
// drops the index of the posts' writer or the table of notifications is
// caught, for a person and as JSON, and the tokens that the 0.5 upgrade left
// without a panel are counted. The route holds traffic for a missing table alone.

func TestTheForgesTablesMatchItsResources(t *testing.T) {
	client := tests.New(t)
	client.Command("halogen:doctor --strict").
		AssertSuccessful().
		AssertOutputContains("PostPolicy::view_any").
		AssertErrorOutputContains("No problems found.")
	client.Get("/admin/ready").AssertNoContent()

	result := client.Command("halogen:doctor --json").AssertSuccessful()
	var report struct {
		Panels []struct {
			ID       string   `json:"id"`
			Findings []string `json:"findings"`
			Themes   []struct {
				ID       string `json:"id"`
				Contract int    `json:"contract"`
			} `json:"themes"`
			Resources []struct {
				Slug   string `json:"slug"`
				Policy []struct {
					Ability string `json:"ability"`
					Method  string `json:"method"`
				} `json:"policy"`
			} `json:"resources"`
		} `json:"panels"`
		Problems int `json:"problems"`
	}
	if err := json.Unmarshal([]byte(result.Stdout), &report); err != nil {
		t.Fatalf("the report isn't JSON: %v\n%s", err, result.Stdout)
	}
	if report.Problems != 0 || len(report.Panels) != 2 ||
		report.Panels[0].ID != "admin" || len(report.Panels[0].Findings) != 0 ||
		report.Panels[1].ID != "write" || len(report.Panels[1].Findings) != 0 {
		t.Fatalf("the report is %+v", report)
	}
	if themes := report.Panels[0].Themes; len(themes) != 1 || themes[0].ID != "forge-theme" || themes[0].Contract != 3 {
		t.Fatalf("the themes' report is %+v", themes)
	}
	posts := report.Panels[0].Resources[0]
	if posts.Slug != "posts" || posts.Policy[0].Ability != "view_any" || posts.Policy[0].Method != "PostPolicy::view_any" {
		t.Fatalf("the posts' report is %+v", posts)
	}
}

func TestATagThatTwoSavesMayStoreTwiceIsFlagged(t *testing.T) {
	client := tests.New(t)
	dropTagsIndex(t, client)
	flagged := "`post_tags.name` is unique with no unique index"
	client.Command("halogen:doctor").AssertSuccessful().AssertErrorOutputContains(flagged)
	client.Command("halogen:doctor --strict").AssertExitCode(1).AssertErrorOutputContains(flagged)
	client.Get("/admin/ready").AssertNoContent()
}

// The archive's lists slow down only once it is large.
func TestAWritersPostsWithoutAnIndexStopNoRelease(t *testing.T) {
	client := tests.New(t)
	dropWritersIndex(t, client)
	client.Command("halogen:doctor --strict").AssertSuccessful().AssertErrorOutputContains("No problems found.")
}

// The tags' list counts and searches its rows, so its table's growth is worth a note, which stops no release.
func TestATableThatGrewStopsNoRelease(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	stored, err := db.Table("post_tags").Count(ctx)
	if err != nil {
		t.Fatal(err)
	}
	now := time.Now()
	rows := make([]db.Values, 0, 1_000)
	add := func(name string) {
		rows = append(rows, db.Values{"publication_id": forge.ID, "name": name, "handle": name, "created_at": now, "updated_at": now})
	}
	insert := func() {
		if err := db.Table("post_tags").Insert(ctx, rows...); err != nil {
			t.Fatal(err)
		}
		rows = rows[:0]
	}
	for i := range 99_999 - stored {
		if add(fmt.Sprintf("bulk%05d", i)); len(rows) == cap(rows) {
			insert()
		}
	}
	insert()
	counted := "`post_tags` holds 100,000 rows or more, which each page of the list counts"
	client.Command("halogen:doctor --strict").AssertSuccessful().AssertOutputMissing(counted)

	add("last")
	insert()
	client.Command("halogen:doctor --strict").AssertSuccessful().
		AssertOutputContains(counted).
		AssertOutputContains("`post_tags.name` is searched in 100,000 rows or more").
		AssertErrorOutputContains("No problems found.")
}

// The queries on the catalog bind a table's name, so SQL that names one reads its rows.
func TestReadinessCountsNoRows(t *testing.T) {
	var queries []string
	options := bootstrap.Options()
	options.QueryListener = func(_ context.Context, query db.ExecutedQuery) { queries = append(queries, query.SQL) }
	client := tests.NewOf(t, options)
	queries = nil
	client.Get("/admin/ready").AssertNoContent()
	if len(queries) == 0 {
		t.Error("the readiness route ran no query")
	}
	for _, sql := range queries {
		if strings.Contains(sql, "posts") || strings.Contains(sql, "post_tags") || strings.Contains(sql, "access_tokens") {
			t.Errorf("the readiness route ran %s", sql)
		}
	}
}

func TestAServerKeepsWhatItToldAProbeForTenSeconds(t *testing.T) {
	var queries atomic.Int64
	options := bootstrap.Options()
	options.QueryListener = func(context.Context, db.ExecutedQuery) { queries.Add(1) }
	client := tests.NewOf(t, options)
	restoreAfter(t, client, migrate("0001_01_01_000016_create_notifications_table"))
	queries.Store(0)
	var probes sync.WaitGroup
	for range 8 {
		probes.Go(func() { client.Client.NewBrowser().Get("/admin/ready").AssertNoContent() })
	}
	probes.Wait()
	once := queries.Load()
	client.Travel(11 * time.Second)
	client.Get("/admin/ready").AssertNoContent()
	if again := queries.Load() - once; once == 0 || once != again {
		t.Errorf("eight probes at once ran %d queries, and one ran %d", once, again)
	}

	if err := schema.Drop(client.Context(), "notifications"); err != nil {
		t.Fatal(err)
	}
	client.Get("/admin/ready").AssertNoContent()
	client.Travel(11 * time.Second)
	client.Get("/admin/ready").AssertStatus(http.StatusServiceUnavailable)
}

func TestTheSettingsThatBreakAProductionPanelAreFlagged(t *testing.T) {
	production := func(env map[string]string) *laraveltest.CommandResult {
		env["APP_ENV"] = "production"

		return tests.New(t, laraveltest.Env(env)).Command("halogen:doctor")
	}
	production(map[string]string{"APP_DEBUG": "true", "CACHE_STORE": "discard", "MAIL_MAILER": "log", "APP_URL": "http://forge.example.com"}).
		AssertErrorOutputContains("`APP_DEBUG` is on").
		AssertErrorOutputContains("The default cache store `discard` keeps nothing").
		AssertErrorOutputContains("The default mailer `log` sends nothing").
		AssertErrorOutputContains("`APP_URL` is `http://forge.example.com`")
	production(map[string]string{"APP_DEBUG": "false", "CACHE_STORE": "database", "MAIL_MAILER": "resend", "RESEND_API_KEY": "key", "APP_URL": "https://forge.example.com"}).
		AssertErrorOutputMissing("APP_DEBUG").
		AssertErrorOutputMissing("keeps nothing").
		AssertErrorOutputMissing("sends nothing").
		AssertErrorOutputMissing("APP_URL")
}

func TestTokensWithoutAPanelAreCounted(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.Staff(t, ctx, models.RoleEditor)
	for range 3 {
		halogentest.CreateAccessToken(t, client, "admin", editor, ai.TokenOptions{})
	}
	tokens := func() *db.Query { return db.Table("halogen_access_tokens").WhereEq("user_id", editor.ID) }
	if _, err := tokens().Update(ctx, db.Values{"panel": ""}); err != nil {
		t.Fatal(err)
	}
	// A revoked token works nowhere either way.
	ids, err := tokens().Pluck[string](ctx, "id")
	if err != nil || len(ids) != 3 {
		t.Fatalf("the editor's tokens are %v: %v", ids, err)
	}
	if _, err := db.Table("halogen_access_tokens").WhereEq("id", ids[0]).Update(ctx, db.Values{"revoked_at": time.Now()}); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:doctor --strict").
		AssertExitCode(1).
		AssertErrorOutputContains("2 personal access tokens have no panel, so every panel refuses them: give each token that should keep working to the path of the panel that issued it, as https://halogenhq.dev/go/docs/0.x/prologue/upgrade/0-5#token-panel shows")
	client.Get("/admin/ready").AssertNoContent()
}

func TestAMissingTableOfNotificationsIsFlagged(t *testing.T) {
	client := tests.New(t)
	restoreAfter(t, client, migrate("0001_01_01_000016_create_notifications_table"))
	if err := schema.Drop(client.Context(), "notifications"); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:doctor").
		AssertSuccessful().
		AssertErrorOutputContains("The database has no table of notifications")
	client.Get("/admin/ready").AssertStatus(http.StatusServiceUnavailable)
}

func TestTheImportsTablesAreFlaggedWhenTheDatabaseLacksThem(t *testing.T) {
	// The workflows run in the database, as WORKFLOW_STORE=database or no
	// store outside the tests keeps them.
	client := tests.New(t, laraveltest.Env(map[string]string{"WORKFLOW_STORE": "database"}))
	client.Command("halogen:doctor --strict").AssertSuccessful()

	ctx := client.Context()
	restoreAfter(t, client, migrate("0001_01_01_000021_create_workflow_tables", "0001_01_01_000022_create_imported_rows_table"))
	for _, table := range []string{"imported_rows", "workflow_runs", "workflow_steps", "workflow_waits", "workflow_resumes", "workflow_attributes"} {
		if err := schema.Drop(ctx, table); err != nil {
			t.Fatal(err)
		}
	}
	client.Command("halogen:doctor --strict").
		AssertExitCode(1).
		AssertErrorOutputContains("The database has no imported_rows table, which the `posts` import records its written rows in: run `halogen:install --imports` and migrate.").
		AssertErrorOutputContains("The database has no `workflow_waits` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.")
}

// A migration that drops the index which the writer's posts and drafts read. MySQL keeps a foreign key's index, so the
// key goes too, but SQLite changes a key only by rebuilding the table.
func dropWritersIndex(t *testing.T, client *laraveltest.Client) {
	t.Helper()
	ctx := client.Context()
	restoreAfter(t, client, func(ctx context.Context) error {
		return schema.Alter(ctx, "posts", func(table *schema.Blueprint) {
			table.Index("user_id", "published")
			table.Foreign("user_id").References("users").CascadeOnDelete()
		})
	})
	err := schema.Alter(ctx, "posts", func(table *schema.Blueprint) {
		if db.From(ctx).Dialect() != db.SQLite {
			table.DropForeign("posts_user_id_foreign")
		}
		table.DropIndex("posts_user_id_published_index")
	})
	if err != nil {
		t.Fatal(err)
	}
}

func dropTagsIndex(t *testing.T, client *laraveltest.Client) {
	t.Helper()
	restoreAfter(t, client, func(ctx context.Context) error {
		return schema.Alter(ctx, "post_tags", func(table *schema.Blueprint) { table.Unique("publication_id", "name") })
	})
	err := schema.Alter(client.Context(), "post_tags", func(table *schema.Blueprint) { table.DropUnique("post_tags_publication_id_name_unique") })
	if err != nil {
		t.Fatal(err)
	}
}

// A schema change commits the test's transaction on MySQL and MariaDB, so what the test drops would outlive it in the
// package's copy of the database.
func restoreAfter(t *testing.T, client *laraveltest.Client, restore func(context.Context) error) {
	t.Helper()
	ctx := client.Context()
	if dialect := db.From(ctx).Dialect(); dialect != db.MySQL && dialect != db.MariaDB {
		return
	}
	t.Cleanup(func() {
		if err := restore(context.WithoutCancel(ctx)); err != nil {
			t.Errorf("restoring the schema: %v", err)
		}
	})
}

func migrate(names ...string) func(context.Context) error {
	return func(ctx context.Context) error {
		for _, migration := range migrations.All {
			if !slices.Contains(names, migration.Name) {
				continue
			}
			if err := migration.Run(ctx); err != nil {
				return err
			}
		}

		return nil
	}
}
