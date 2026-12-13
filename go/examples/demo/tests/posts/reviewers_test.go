package posts

import (
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

// reviews reports whether n tells its reader that they review post, with
// a link to its edit page and one that opens Publish on it in the list, each
// marking the notification read.
func reviews(n schema.Notification, post models.Post) bool {
	if n.Title != "You review a post" || len(n.Actions) != 2 {
		return false
	}
	open, review := n.Actions[0], n.Actions[1]
	key := strconv.FormatInt(post.ID, 10)

	return open.URL != nil && strings.HasSuffix(*open.URL, "/admin/forge/posts/"+key+"/edit") &&
		review.Label == "Review now" && review.URL != nil && strings.HasSuffix(*review.URL, "/admin/forge/posts?action=publish&record="+key) &&
		review.ShouldMarkAsRead != nil && *review.ShouldMarkAsRead
}

func TestTheReviewerThatANewPostNamesIsNotified(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	reviewer := userWithEmail(t, ctx, "test@example.com")

	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{
		"title": "Review me", "stage": models.StageInReview, "reviewer_id": reviewer.ID,
	}).AssertFound()
	post, err := model.Query[models.Post]().WhereEq("title", "Review me").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, reviewer, func(n schema.Notification) bool { return reviews(n, post) })
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, userWithEmail(t, ctx, "editor@example.com"))
}

func TestTheReviewerAnEditChoosesIsNotifiedUnlessTheyChoseThemselves(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	me := userWithEmail(t, ctx, "editor@example.com")
	reviewer := userWithEmail(t, ctx, "test@example.com")
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: me.ID, Title: "In review", Stage: models.StageInReview}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor").WithoutRedirects()

	// Choosing oneself tells nobody.
	notifications := notificationtest.New(client)
	editor.PatchJSON(edit, map[string]any{"title": "In review", "reviewer_id": me.ID}).AssertFound()
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, me)

	editor.PatchJSON(edit, map[string]any{"title": "In review", "reviewer_id": reviewer.ID}).AssertFound()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, reviewer, func(n schema.Notification) bool { return reviews(n, post) })

	// A save that keeps the reviewer tells them nothing again.
	editor.PatchJSON(edit, map[string]any{"title": "Retitled", "reviewer_id": reviewer.ID}).AssertFound()
	told := 0
	for _, sent := range notifications.Sent[*halogen.Notification]() {
		if sent.To(reviewer) {
			told++
		}
	}
	if told != 1 {
		t.Errorf("the reviewer heard of the post %d times", told)
	}
}

func TestOnlyVerifiedStaffReviewWhomTheEditorTellsApartByTheirEmails(t *testing.T) {
	client := tests.New(t)
	editor := halogentest.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser(), "editor")
	options := func(search string) []map[string]any {
		return editor.Get("/admin/forge/posts/fields/reviewer_id/options?search=" + search).AssertOK().JSON[[]map[string]any]()
	}
	if found := options("test@"); len(found) != 1 || found[0]["label"] != "Linh Tran (test@example.com)" {
		t.Errorf("a search by email finds %v", found)
	}
	// Hai Do never verified the invitation's address.
	if found := options("invited"); len(found) != 0 {
		t.Errorf("an unverified colleague reviews: %v", found)
	}
}
