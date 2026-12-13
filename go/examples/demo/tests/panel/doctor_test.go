package panel

import (
	"encoding/json/v2"
	"net/http"
	"testing"

	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/schema"

	"demo/tests"
)

// halogen:doctor and the readiness route, which the deploy checks before a
// release takes traffic: The Forge's tables match its resources, each
// title's lists read indexes after the title's column, and a migration that
// drops the index of the posts' writer or the table of notifications is
// caught, for a person and as JSON.

func TestTheForgesTablesMatchItsResources(t *testing.T) {
	client := tests.New(t)
	client.Command("halogen:doctor --strict").
		AssertSuccessful().
		AssertOutputContains("policies.ViewAnyPosts").
		AssertErrorOutputContains("No problems found.")
	client.Get("/admin/ready").AssertNoContent()

	result := client.Command("halogen:doctor --json").AssertSuccessful()
	var report struct {
		Panels []struct {
			ID        string   `json:"id"`
			Findings  []string `json:"findings"`
			Resources []struct {
				Slug   string `json:"slug"`
				Policy []struct {
					Ability  string `json:"ability"`
					Function string `json:"function"`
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
	posts := report.Panels[0].Resources[0]
	if posts.Slug != "posts" || posts.Policy[0].Ability != "viewAny" || posts.Policy[0].Function != "policies.ViewAnyPosts" {
		t.Fatalf("the posts' report is %+v", posts)
	}
}

func TestAWritersPostsWithoutAnIndexAreFlagged(t *testing.T) {
	client := tests.New(t)
	// A migration that drops the index which the writer's posts and drafts
	// read. MySQL keeps a foreign key's index, so the key goes too, but
	// SQLite changes a key only by rebuilding the table.
	ctx := client.Context()
	err := schema.Alter(ctx, "posts", func(table *schema.Blueprint) {
		if db.From(ctx).Dialect() != db.SQLite {
			table.DropForeign("posts_user_id_foreign")
		}
		table.DropIndex("posts_user_id_published_index")
	})
	if err != nil {
		t.Fatal(err)
	}

	flagged := "`posts.user_id` is a relation's key with no index"
	client.Command("halogen:doctor").AssertSuccessful().AssertErrorOutputContains(flagged)
	client.Command("halogen:doctor --strict").AssertExitCode(1).AssertErrorOutputContains(flagged)
	client.Get("/admin/ready").AssertStatus(http.StatusServiceUnavailable)
}

func TestAMissingTableOfNotificationsIsFlagged(t *testing.T) {
	client := tests.New(t)
	if err := schema.Drop(client.Context(), "notifications"); err != nil {
		t.Fatal(err)
	}

	client.Command("halogen:doctor").
		AssertSuccessful().
		AssertErrorOutputContains("The database has no table of notifications")
}

func TestTheImportsTablesAreFlaggedWhenTheDatabaseLacksThem(t *testing.T) {
	// The workflows run in the database, as WORKFLOW_STORE=database or no
	// store outside the tests keeps them.
	client := tests.New(t, laraveltest.Env(map[string]string{"WORKFLOW_STORE": "database"}))
	client.Command("halogen:doctor --strict").AssertSuccessful()

	ctx := client.Context()
	for _, table := range []string{"imported_rows", "workflow_waits"} {
		if err := schema.Drop(ctx, table); err != nil {
			t.Fatal(err)
		}
	}
	client.Command("halogen:doctor --strict").
		AssertExitCode(1).
		AssertErrorOutputContains("The database has no imported_rows table, which the `posts` import records its written rows in: run `halogen:install --imports` and migrate.").
		AssertErrorOutputContains("The database has no `workflow_waits` table, which the imports' workflow runs in: run `halogen:install --imports` and migrate.")
}
