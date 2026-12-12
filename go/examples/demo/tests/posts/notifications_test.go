package posts

import (
	"context"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/broadcasttest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestPublishingAnotherWritersPostNotifiesItsAuthor(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	broadcasts := broadcasttest.New(client)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	post := unpublishedPostOfAnother(t, ctx, "editor@example.com")
	author, err := model.Find[models.User](ctx, post.UserID)
	if err != nil {
		t.Fatal(err)
	}

	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "", "publish")
	page := halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()

	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Published.")
	toast := halogentest.Toasts(t, page)[0]
	if len(toast.Actions) != 1 || toast.Actions[0].Label != "View post" || toast.Actions[0].URL == nil || !strings.HasSuffix(*toast.Actions[0].URL, at) {
		t.Errorf("the toast's actions are %+v, not View post", toast.Actions)
	}
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, author, func(n schema.Notification) bool {
		if len(n.Actions) == 0 {
			return false
		}
		open := n.Actions[0]
		return n.Title == "Published" && n.Status == schema.StatusSuccess && n.Body != nil && *n.Body == post.Title &&
			open.Label == "Open the post" && open.URL != nil && strings.HasSuffix(*open.URL, at+"/edit") && open.ShouldMarkAsRead != nil && *open.ShouldMarkAsRead
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, userWithEmail(t, ctx, "editor@example.com"))
	halogentest.AssertNotificationBroadcast(t, broadcasts, author, "Published")
}

func TestPublishingYourOwnPostNotifiesNobody(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	editor := halogentest.ActAsFirst[models.User](t, ctx, "role")(client.Client.NewBrowser(), "editor")
	me := userWithEmail(t, ctx, "editor@example.com")
	post, err := model.Query[models.Post]().WhereEq("user_id", me.ID).WhereEq("published", false).WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "", "publish")
	halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()
	notifications.AssertNothingSent()
}

func TestTheAuthorReadsAndMarksTheirNotificationInTheDrawer(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	actAs := halogentest.ActAsFirst[models.User](t, ctx, "role")
	editor := actAs(client.Client.NewBrowser(), "editor")
	post := unpublishedPostOfAnother(t, ctx, "editor@example.com")
	author, err := model.Find[models.User](ctx, post.UserID)
	if err != nil {
		t.Fatal(err)
	}
	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "", "publish")
	halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()

	writer := actAs(client.Client.NewBrowser(), string(author.Role))
	page := writer.Get("/admin/forge").AssertOK()
	if unread := page.Prop[*int]("unreadDatabaseNotificationsCount"); unread == nil || *unread != 1 {
		t.Fatalf("the bell counts %v unread", unread)
	}
	drawer := page.ReloadOnly("databaseNotifications").AssertOK().Prop[schema.DatabaseNotificationPage]("databaseNotifications")
	if len(drawer.Data) != 1 || drawer.Data[0].Notification.Title != "Published" || drawer.Data[0].ReadAt != nil {
		t.Fatalf("the drawer holds %+v", drawer.Data)
	}
	id := drawer.Data[0].ID

	// Another staff member can't reach the author's notification.
	editor.WithoutRedirects().PatchJSON("/admin/forge/database-notifications/"+id, map[string]any{"read": true}).AssertNotFound()
	editor.WithoutRedirects().DeleteJSON("/admin/forge/database-notifications/" + id).AssertNotFound()

	writer.WithoutRedirects().PatchJSON("/admin/forge/database-notifications/"+id, map[string]any{"read": true}).AssertFound()
	if unread := writer.Get("/admin/forge").AssertOK().Prop[*int]("unreadDatabaseNotificationsCount"); unread == nil || *unread != 0 {
		t.Fatalf("a read notification leaves %v unread", unread)
	}
	writer.WithoutRedirects().PatchJSON("/admin/forge/database-notifications/"+id, map[string]any{"read": false}).AssertFound()
	writer.WithoutRedirects().PatchJSON("/admin/forge/database-notifications", nil).AssertFound()
	if unread := writer.Get("/admin/forge").AssertOK().Prop[*int]("unreadDatabaseNotificationsCount"); *unread != 0 {
		t.Fatalf("marking all read leaves %d unread", *unread)
	}
	writer.WithoutRedirects().DeleteJSON("/admin/forge/database-notifications").AssertFound()
	drawer = writer.Get("/admin/forge").AssertOK().ReloadOnly("databaseNotifications").Prop[schema.DatabaseNotificationPage]("databaseNotifications")
	if len(drawer.Data) != 0 {
		t.Fatalf("clearing the drawer leaves %+v", drawer.Data)
	}
}

// unpublishedPostOfAnother returns The Forge's first draft whose writer
// isn't the staff member whose email is email.
func unpublishedPostOfAnother(t *testing.T, ctx context.Context, email string) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().
		WhereEq("published", false).
		WhereEq("publication_id", 1).
		WhereNe("user_id", userWithEmail(t, ctx, email).ID).
		OrderBy("id").
		First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

// userWithEmail returns the staff member whose email is email.
func userWithEmail(t *testing.T, ctx context.Context, email string) models.User {
	t.Helper()
	user, err := model.Query[models.User]().WhereEq("email", email).First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return user
}
