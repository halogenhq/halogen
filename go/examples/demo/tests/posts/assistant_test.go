package posts

import (
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

// An editor asks The Forge's scripted assistant to publish the posts that are
// ready, and it publishes them in one batch once he approves the card that
// names them.
func TestAnEditorPublishesTheReadyPostsOnceHeApprovesThem(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge := tests.Forge(t, ctx)
	editor := tests.Staff(t, ctx, models.RoleEditor)
	ready := func() int {
		t.Helper()
		count, err := model.Query[models.Post]().
			WhereEq("publication_id", forge.ID).
			WhereEq("stage", models.StageReady).
			WhereEq("published", false).
			Count(ctx)
		if err != nil {
			t.Fatal(err)
		}
		return int(count)
	}
	if got := ready(); got != 8 {
		t.Fatalf("the seed holds %d posts that are ready, not 8", got)
	}
	assistant := halogentest.NewAssistant(t, client, "/admin/forge", editor)

	asked := assistant.Send("Publish the ready ones").AssertToolCalled("list-records").AssertProposed("run-action")
	if got := ready(); got != 8 {
		t.Errorf("%d posts are ready before he approves, not 8", got)
	}

	assistant.Approve(asked).AssertText("Published the 8 posts that were ready.")
	if got := ready(); got != 0 {
		t.Errorf("%d posts stay ready after he approves", got)
	}
}
