package posts

import (
	"slices"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"

	"demo/models"
	"demo/tests"
)

func TestOnlyAdminsSeeWhatTheMagazinePaysForAPost(t *testing.T) {
	client := tests.New(t)
	as := halogentest.ActAsFirst[models.User](t, client.Context(), "role")

	admin := as(client.Client.NewBrowser(), "admin").Get("/admin/forge/posts?per_page=100").AssertOK()
	halogentest.AssertTableColumnExists(t, admin, "fee")
	paid := slices.ContainsFunc(admin.Prop[[]map[string]any]("records.data"), func(row map[string]any) bool {
		fee, ok := row["fee"].(float64)
		return ok && fee > 0
	})
	if !paid {
		t.Error("an admin sees no fee among the posts, though contributors are paid for theirs")
	}

	// A sort by the fee from an editor's address bar sorts nothing.
	editor := as(client.Client.NewBrowser(), "editor").Get("/admin/forge/posts?per_page=100&sort=-fee").AssertOK()
	for _, column := range editor.Prop[[]map[string]any]("resource.table.columns") {
		if column["name"] == "fee" {
			t.Error("an editor's list has the fee column")
		}
	}
	for _, row := range editor.Prop[[]map[string]any]("records.data") {
		if _, ok := row["fee"]; ok {
			t.Errorf("an editor's list sends the fee of post %v", row["id"])
		}
	}
}

func TestAPostPinnedToTheHomePageShowsAPinBeforeItsTitle(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	featured, err := model.Query[models.Post]().WhereEq("featured", true).Get(ctx)
	if err != nil {
		t.Fatal(err)
	}
	var pinned []float64
	for _, post := range featured {
		pinned = append(pinned, float64(post.ID))
	}

	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	shown := 0
	for _, row := range editor.Get("/admin/forge/posts?per_page=100").AssertOK().Prop[[]map[string]any]("records.data") {
		cells, _ := row["$cells"].(map[string]any)
		title, _ := cells["title"].(map[string]any)
		hasPin := title["icon"] == "pin"
		if want := slices.Contains(pinned, row["id"].(float64)); hasPin != want {
			t.Errorf("post %v shows a pin %t, but the home page pins it %t", row["id"], hasPin, want)
		}
		if hasPin {
			shown++
		}
	}
	if shown == 0 {
		t.Error("the list pins no post, though the seed features some")
	}
}
