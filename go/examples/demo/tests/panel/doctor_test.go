package panel

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"slices"
	"testing"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	"halogenhq.dev/halogen/ai"
	"halogenhq.dev/halogen/halogentest"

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
	if themes := report.Panels[0].Themes; len(themes) != 1 || themes[0].ID != "forge-theme" || themes[0].Contract != 2 {
		t.Fatalf("the themes' report is %+v", themes)
	}
	posts := report.Panels[0].Resources[0]
	if posts.Slug != "posts" || posts.Policy[0].Ability != "view_any" || posts.Policy[0].Method != "PostPolicy::view_any" {
		t.Fatalf("the posts' report is %+v", posts)
	}
}

func TestAWritersPostsWithoutAnIndexAreFlagged(t *testing.T) {
	client := tests.New(t)
	dropWritersIndex(t, client)
	flagged := "`posts.user_id` is a relation's key with no index"
	client.Command("halogen:doctor").AssertSuccessful().AssertErrorOutputContains(flagged)
	client.Command("halogen:doctor --strict").AssertExitCode(1).AssertErrorOutputContains(flagged)
	client.Get("/admin/ready").AssertNoContent()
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
