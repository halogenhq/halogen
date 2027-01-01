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

// One link opens the edit page and one Publish on the post in the list, and each marks the notification read.
func reviews(n schema.Notification, post models.Post) bool {
	if n.Title != "You review a post" || len(n.Actions) != 2 {
		return false
	}
	open, review := n.Actions[0], n.Actions[1]
	key := strconv.FormatInt(post.ID, 10)

	return open.URL != nil && strings.HasSuffix(*open.URL, "/admin/forge/posts/"+key+"/edit") &&
		review.Label == "Review now" && review.URL != nil && strings.HasSuffix(*review.URL, "/admin/forge/posts?action=publish&record="+key) &&
		review.MarkAsRead != nil && *review.MarkAsRead
}

func TestTheReviewerThatANewPostNamesIsNotified(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	reviewer := *tests.Staff(t, ctx, models.RoleAdmin)

	editor.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{
		"title": "Review me", "stage": models.StageInReview, "reviewer_id": reviewer.ID,
	}).AssertFound()
	post, err := model.Query[models.Post]().WhereEq("title", "Review me").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, reviewer, func(n schema.Notification) bool { return reviews(n, post) })
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, *tests.Staff(t, ctx, models.RoleEditor))
}

func TestAReviewerReadsTheQueuedNotificationInTheirLanguage(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	admin := tests.As(t, client, models.RoleAdmin)
	reviewer := *tests.Staff(t, ctx, models.RoleEditor)

	admin.WithoutRedirects().PostJSON("/admin/forge/posts", map[string]any{
		"title": "Xem giúp tôi", "stage": models.StageInReview, "reviewer_id": reviewer.ID,
	}).AssertFound()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, reviewer, func(n schema.Notification) bool {
		return n.Title == "Bạn duyệt một bài viết" && len(n.Actions) == 2 && n.Actions[0].Label == "Mở bài viết"
	})
}

func TestTheReviewerAnEditChoosesIsNotifiedUnlessTheyChoseThemselves(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	me := *tests.Staff(t, ctx, models.RoleEditor)
	reviewer := *tests.Staff(t, ctx, models.RoleAdmin)
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post := models.Post{PublicationID: forge.ID, UserID: me.ID, Title: "In review", Stage: models.StageInReview}
	if err := model.Create(ctx, &post); err != nil {
		t.Fatal(err)
	}
	edit := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	editor := tests.As(t, client, models.RoleEditor).WithoutRedirects()

	// Choosing oneself tells nobody.
	notifications := notificationtest.New(client)
	editor.WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"title": "In review", "reviewer_id": me.ID}).AssertFound()
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, me)

	editor.WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"title": "In review", "reviewer_id": reviewer.ID}).AssertFound()
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, reviewer, func(n schema.Notification) bool { return reviews(n, post) })

	// A save that keeps the reviewer tells them nothing again.
	editor.WithHeader("If-Match", "*").PatchJSON(edit, map[string]any{"title": "Retitled", "reviewer_id": reviewer.ID}).AssertFound()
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
	editor := tests.As(t, client, models.RoleEditor)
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
