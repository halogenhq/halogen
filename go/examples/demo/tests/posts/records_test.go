package posts

import (
	"context"
	"errors"
	"net/http"
	"strconv"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/db"
	"go.laravel.com/laraveltest"
	"go.laravel.com/web"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// The posts as code outside the panel's pages reaches them for a staff member:
// the same scope, policy, form and hooks, with a refusal of its own for each
// reason.

func postsOf(t *testing.T, client *laraveltest.Client, user *models.User) (context.Context, *halogen.UserRecords) {
	t.Helper()
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	admin, err := halogen.For[models.User]().Panel(ctx, "admin")
	if err != nil {
		t.Fatal(err)
	}
	if ctx, err = admin.InTenant(ctx, &forge); err != nil {
		t.Fatal(err)
	}
	posts, err := admin.Records(ctx, user, "posts")
	if err != nil {
		t.Fatal(err)
	}

	return ctx, posts
}

func refusedAt(err error, field string) bool {
	invalid, ok := errors.AsType[*web.InputError](err)

	return ok && len(invalid.Fields.Messages(field)) > 0
}

func TestAWritersScriptFilesAPostAndNeverSavesOverAnotherSave(t *testing.T) {
	client := tests.New(t)
	ctx, posts := postsOf(t, client, tests.Staff(t, client.Context(), models.RoleAuthor))

	if err := posts.CheckCreate(ctx, map[string]any{"title": "Pinning in practice"}); err != nil {
		t.Fatal(err)
	}
	filed, err := posts.Create(ctx, map[string]any{"title": "Pinning in practice"})
	if err != nil {
		t.Fatal(err)
	}
	read, err := posts.Read(ctx, filed.Key)
	if err != nil {
		t.Fatal(err)
	}
	if filed.Title != "Pinning in practice" || read.Title != filed.Title {
		t.Fatalf("the filed post is %q and reads %q", filed.Title, read.Title)
	}
	if _, err := posts.Update(ctx, filed.Key, read.Version, map[string]any{"title": "Pinning, in practice"}); err != nil {
		t.Fatal(err)
	}

	_, err = posts.Update(ctx, filed.Key, read.Version, map[string]any{"title": "Pin"})
	stale, ok := errors.AsType[*halogen.StaleRecordError](err)
	if !ok || web.StatusOf(err) != http.StatusConflict || err.Error() != "The post has changed. Reload and try again." {
		t.Fatalf("a save over another answers %v", err)
	}
	if title := string(stale.Values["title"]); title != `"Pinning, in practice"` || stale.Version == read.Version {
		t.Errorf("the conflict holds the title %s at %s", title, stale.Version)
	}
	err = posts.Delete(ctx, filed.Key, read.Version)
	if stale, ok := errors.AsType[*halogen.StaleRecordError](err); !ok || stale.Version == read.Version {
		t.Fatalf("a delete of the post as it was answers %v", err)
	}

	// Without a version, the save goes through whatever came before it.
	if _, err := posts.Update(ctx, filed.Key, schema.StoredVersion{}, map[string]any{"title": "Pin"}); err != nil {
		t.Fatal(err)
	}
	if read, err = posts.Read(ctx, filed.Key); err != nil || read.Title != "Pin" {
		t.Fatalf("the post reads %q: %v", read.Title, err)
	}
	if err := posts.Delete(ctx, filed.Key, read.Version); err != nil {
		t.Fatal(err)
	}
	if _, err := posts.Read(ctx, filed.Key); web.StatusOf(err) != http.StatusNotFound {
		t.Fatalf("a read of the deleted post answers %v", err)
	}
}

func TestAWriterListsAndReadsTheirOwnPostsAlone(t *testing.T) {
	client := tests.New(t)
	author, editor := tests.Staff(t, client.Context(), models.RoleAuthor), tests.Staff(t, client.Context(), models.RoleEditor)
	ctx, theirs := postsOf(t, client, editor)
	other, err := theirs.Create(ctx, map[string]any{"title": "Arenas, the editor's cut"})
	if err != nil {
		t.Fatal(err)
	}
	ctx, posts := postsOf(t, client, author)
	for _, title := range []string{"Arenas without tears", "Arenas again"} {
		if _, err := posts.Create(ctx, map[string]any{"title": title}); err != nil {
			t.Fatal(err)
		}
	}

	if _, err := posts.Read(ctx, other.Key); web.StatusOf(err) != http.StatusNotFound {
		t.Errorf("a read of another's post answers %v", err)
	}
	if _, err := posts.List(ctx, halogen.ListQuery{Sort: "fee"}); !refusedAt(err, "sort") {
		t.Errorf("a sort by the fee answers %v", err)
	}

	if dialect := db.From(ctx).Dialect(); dialect == db.MySQL || dialect == db.MariaDB {
		t.Skip("InnoDB's full-text index finds committed rows alone, and each test runs in a transaction that never commits")
	}
	query := halogen.ListQuery{Search: "Arenas", Sort: "title", PerPage: 10}
	found, err := posts.List(ctx, query)
	if err != nil {
		t.Fatal(err)
	}
	if len(found.Records) != 2 || *found.Records[0].Title != "Arenas again" || found.Count == nil || *found.Count != 2 || found.Next != "" {
		t.Fatalf("the writer's list holds %+v", found)
	}
}

func TestEachRefusalSaysWhyAndWritesNothing(t *testing.T) {
	client := tests.New(t)
	author, editor := tests.Staff(t, client.Context(), models.RoleAuthor), tests.Staff(t, client.Context(), models.RoleEditor)
	live := drafted(t, client.Context(), "Live")
	key := strconv.FormatInt(live.ID, 10)
	ctx, edited := postsOf(t, client, editor)
	if _, err := edited.Run(ctx, "publish", halogen.RunTarget{Key: key}, nil); err != nil {
		t.Fatal(err)
	}
	ctx, posts := postsOf(t, client, author)

	for _, err := range []error{
		posts.CheckDelete(ctx, key, schema.StoredVersion{}),
		posts.Delete(ctx, key, schema.StoredVersion{}),
	} {
		if denial, ok := errors.AsType[*auth.Denial](err); !ok || denial.Message != "Unpublish the post before deleting it" {
			t.Errorf("a delete of a published post answers %v", err)
		}
	}
	if err := posts.CheckCreate(ctx, map[string]any{"title": ""}); !refusedAt(err, "title") {
		t.Errorf("a check of a post without a title answers %v", err)
	}
	if _, err := posts.Create(ctx, map[string]any{"title": ""}); !refusedAt(err, "title") {
		t.Errorf("a post without a title answers %v", err)
	}
	if _, err := posts.Create(ctx, map[string]any{"title": "Paid", "fee": 900}); !refusedAt(err, "fee") {
		t.Errorf("a fee that the form hides answers %v", err)
	}
	if _, err := posts.Run(ctx, "archive", halogen.RunTarget{Key: key}, nil); web.StatusOf(err) != http.StatusNotFound {
		t.Errorf("an action that the posts don't have answers %v", err)
	}
	if post := client.Find[models.Post](live.ID); post.Title != "Live" || !post.Published {
		t.Errorf("the refused calls left %+v", post)
	}
}

func TestAnActionThatRevealsAValueRunsOnThePagesAlone(t *testing.T) {
	client := tests.New(t)
	draft := drafted(t, client.Context(), "Quotes to check")
	ctx, posts := postsOf(t, client, tests.Staff(t, client.Context(), models.RoleEditor))
	target := halogen.RunTarget{Key: strconv.FormatInt(draft.ID, 10)}
	_, checked := posts.CheckRun(ctx, "share-preview", target, nil)
	_, ran := posts.Run(ctx, "share-preview", target, nil)
	for _, err := range []error{checked, ran} {
		if web.StatusOf(err) != http.StatusNotAcceptable {
			t.Errorf("a program's run answers %v", err)
		}
	}
	if logged, err := db.Table("activity_log").WhereEq("event", "share-preview").Count(ctx); err != nil || logged != 0 {
		t.Errorf("the refused runs left %d entries, %v", logged, err)
	}
}

func TestAnActionIsCheckedWithoutRunningAndThenRuns(t *testing.T) {
	client := tests.New(t)
	ready, dropped := drafted(t, client.Context(), "Error handling, revisited"), drafted(t, client.Context(), "Abandoned")
	ctx, posts := postsOf(t, client, tests.Staff(t, client.Context(), models.RoleEditor))
	keys := []string{strconv.FormatInt(ready.ID, 10), strconv.FormatInt(dropped.ID, 10)}
	read, err := posts.Read(ctx, keys[0])
	if err != nil {
		t.Fatal(err)
	}
	target := halogen.RunTarget{Key: keys[0], Version: read.Version}

	publish, err := posts.CheckRun(ctx, "publish", target, nil)
	if err != nil {
		t.Fatal(err)
	}
	if publish.Label != "Publish" || publish.RunsOn != "record" || !publish.RequiresVersion || !publish.RequiresConfirmation {
		t.Errorf("the action is offered as %+v", publish)
	}
	if _, err := posts.CheckRun(ctx, "publish", target, map[string]any{"published_at": "2018-01-01T00:00:00Z"}); !refusedAt(err, "published_at") {
		t.Errorf("a date in the past answers %v", err)
	}
	if client.Find[models.Post](ready.ID).Published {
		t.Fatal("a check published the post")
	}

	ran, err := posts.Run(ctx, "publish", target, nil)
	if err != nil {
		t.Fatal(err)
	}
	if len(ran.Outcomes) != 1 || ran.Outcomes[0].Outcome != schema.OutcomeSucceeded || !client.Find[models.Post](ready.ID).Published {
		t.Errorf("the run answers %+v", ran)
	}
	if _, err := posts.Run(ctx, "publish", target, nil); err == nil {
		t.Error("a published post published again")
	}

	// The published post stays, as the policy has it.
	ran, err = posts.Run(ctx, "delete", halogen.RunTarget{Selection: &halogen.RecordSelection{Keys: keys}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if len(ran.Outcomes) != 2 || ran.Outcomes[0].Outcome != schema.OutcomeRejected || ran.Outcomes[1].Outcome != schema.OutcomeSucceeded {
		t.Errorf("the bulk delete answers %+v", ran.Outcomes)
	}
	if _, err := posts.Read(ctx, keys[1]); web.StatusOf(err) != http.StatusNotFound {
		t.Errorf("a read of the deleted post answers %v", err)
	}
}

func TestTheSchemaOfThePostsIsTheUsersOwn(t *testing.T) {
	client := tests.New(t)
	for role, reads := range map[models.Role]bool{models.RoleAdmin: true, models.RoleEditor: false} {
		ctx, posts := postsOf(t, client, tests.Staff(t, client.Context(), role))
		described, err := posts.Schema(ctx)
		if err != nil {
			t.Fatal(err)
		}
		var fee, publishes bool
		for _, field := range described.Fields {
			fee = fee || field.Name == "fee"
		}
		for _, action := range described.Actions {
			publishes = publishes || action.Name == "publish" && action.RunsOn == "record"
		}
		if fee != reads || !publishes || !described.IsSearchable || len(described.PageSizes) == 0 {
			t.Errorf("a role %v reads the schema %+v", role, described)
		}
	}
}
