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
	// The editor reads the panel in Vietnamese, and the author in English.
	editor := tests.As(t, client, models.RoleEditor)
	post := unpublishedPostOf(t, ctx, models.RoleAuthor)
	author := client.Find[models.User](post.UserID)

	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "publish")
	page := halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()

	halogentest.AssertNotified(t, page, schema.StatusSuccess, "Đã xuất bản.")
	toast := halogentest.Toasts(t, page)[0]
	if len(toast.Actions) != 1 || toast.Actions[0].Label != "Xem bài viết" || toast.Actions[0].URL == nil || !strings.HasSuffix(*toast.Actions[0].URL, at) {
		t.Errorf("the toast's actions are %+v, not View post", toast.Actions)
	}
	// The author reads it in their own language, whichever the editor reads.
	published, openThePost := words(author)
	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, author, func(n schema.Notification) bool {
		if len(n.Actions) == 0 {
			return false
		}
		open := n.Actions[0]
		return n.Title == published && n.Status == schema.StatusSuccess && n.Body != nil && *n.Body == post.Title &&
			open.Label == openThePost && open.URL != nil && strings.HasSuffix(*open.URL, at+"/edit") && open.MarkAsRead != nil && *open.MarkAsRead
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, *tests.Staff(t, ctx, models.RoleEditor))
	halogentest.AssertNotificationBroadcast(t, broadcasts, author, published)
}

func TestPublishingYourOwnPostNotifiesNobody(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	me := *tests.Staff(t, ctx, models.RoleEditor)
	post, err := model.Query[models.Post]().WhereEq("user_id", me.ID).WhereEq("published", false).WhereEq("publication_id", 1).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "publish")
	halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()
	notifications.AssertNothingSent()
}

func TestTheAuthorReadsAndMarksTheirNotificationInTheDrawer(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	editor := tests.As(t, client, models.RoleEditor)
	post := unpublishedPostOfAnother(t, ctx, models.RoleEditor)
	author := client.Find[models.User](post.UserID)
	at := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	state := halogentest.AssertRecordActionVisible(t, editor.Get(at+"/edit").AssertOK(), "publish")
	halogentest.CallActionAsShown(editor, at, "publish", *state.Version, nil).AssertOK()

	writer := tests.As(t, client, author.Role)
	page := writer.Get("/admin/forge").AssertOK()
	if unread := page.Prop[*int]("unreadDatabaseNotificationsCount"); unread == nil || *unread != 1 {
		t.Fatalf("the bell counts %v unread", unread)
	}
	drawer := page.ReloadOnly("databaseNotifications").AssertOK().Prop[schema.DatabaseNotificationPage]("databaseNotifications")
	if published, _ := words(author); len(drawer.Data) != 1 || drawer.Data[0].Notification.Title != published || drawer.Data[0].ReadAt != nil {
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

// words returns the title and the action's label of the notification that
// an author of a published post reads.
func words(author models.User) (published, openThePost string) {
	if author.Locale == "vi" {
		return "Đã xuất bản", "Mở bài viết"
	}

	return "Published", "Open the post"
}

func unpublishedPostOf(t *testing.T, ctx context.Context, role models.Role) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().
		WhereEq("published", false).
		WhereEq("publication_id", 1).
		WhereEq("user_id", tests.Staff(t, ctx, role).ID).
		OrderBy("id").
		First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}

func unpublishedPostOfAnother(t *testing.T, ctx context.Context, role models.Role) models.Post {
	t.Helper()
	post, err := model.Query[models.Post]().
		WhereEq("published", false).
		WhereEq("publication_id", 1).
		WhereNe("user_id", tests.Staff(t, ctx, role).ID).
		OrderBy("id").
		First(ctx)
	if err != nil {
		t.Fatal(err)
	}

	return post
}
