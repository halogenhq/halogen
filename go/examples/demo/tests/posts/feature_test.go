package posts

import (
	"strconv"
	"testing"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestOneActionFeaturesAPostOrUnfeaturesIt(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	editor, err := model.Query[models.User]().WhereEq("role", models.RoleEditor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	posts := []models.Post{
		{PublicationID: forge.ID, UserID: editor.ID, Title: "Rust 2027", Published: true},
		{PublicationID: forge.ID, UserID: editor.ID, Title: "Pinned of the week", Published: true, Featured: true},
		{PublicationID: forge.ID, UserID: editor.ID, Title: "A draft to feature"},
	}
	for i := range posts {
		if err := model.Create(ctx, &posts[i]); err != nil {
			t.Fatal(err)
		}
	}
	post, pinned, draft := posts[0], posts[1], posts[2]
	key := func(p models.Post) string { return strconv.FormatInt(p.ID, 10) }
	browser := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")

	// The trigger reads, draws and colors itself by the post, and a draft
	// has nothing to feature.
	list := browser.Get("/admin/forge/posts?per_page=100").AssertOK()
	halogentest.AssertActionHasLabel(t, list, "feature", "Feature")
	list.AssertProp("recordActions."+key(post)+".feature", map[string]any{"label": "Feature", "icon": "pin", "color": "primary"}).
		AssertProp("recordActions."+key(pinned)+".feature", map[string]any{"label": "Unfeature", "icon": "pin-off", "color": "gray"})
	halogentest.AssertRecordActionHidden(t, list, key(draft), "feature")

	for _, run := range []struct {
		post     models.Post
		featured bool
		toast    string
	}{{post, true, "Featured on the home page."}, {pinned, false, "Taken off the home page."}} {
		ran := halogentest.CallAction(browser.From("/admin/forge/posts"), "/admin/forge/posts/"+key(run.post), "feature", nil)
		halogentest.AssertNotified(t, ran, schema.StatusSuccess, run.toast)
		if stored := postWithID(t, ctx, run.post.ID); stored.Featured != run.featured {
			t.Errorf("%s is featured %v", run.post.Title, stored.Featured)
		}
	}
}

func TestAWriterLearnsWhoFeaturesPosts(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	author, err := model.Query[models.User]().WhereEq("role", models.RoleAuthor).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: author.ID, Title: "An author's published post", Published: true}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	key := strconv.FormatInt(post.ID, 10)
	browser := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "author")

	// The policy's refusal has no words of its own, so the action's
	// fallback tells the writer.
	browser.Get("/admin/forge/posts?per_page=100").AssertOK().
		AssertProp("recordActions."+key+".feature.authorizationNotification", "An editor features posts on the home page.")
	halogentest.CallAction(browser, "/admin/forge/posts/"+key, "feature", nil).AssertForbidden()
	if postWithID(t, ctx, post.ID).Featured {
		t.Error("the author featured their post")
	}
}
