package panel

import (
	"fmt"
	"net/http"
	"strconv"
	"strings"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/model"
	"go.laravel.com/notificationtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"

	"demo/models"
	"demo/tests"
)

func TestADeniedRequestIsASecurityEvent(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	viewer := tests.As(t, client, models.RoleViewer)
	id, err := model.Query[models.User]().WhereEq("role", models.RoleViewer).OrderBy("id").Pluck[int64](ctx, "id")
	if err != nil || len(id) == 0 {
		t.Fatal(id, err)
	}
	forge, err := model.Query[models.Publication]().WhereEq("slug", "forge").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	post, err := model.Query[models.Post]().WhereEq("publication_id", forge.ID).WhereNe("user_id", id[0]).OrderBy("id").First(ctx)
	if err != nil {
		t.Fatal(err)
	}
	denied := func(method, path string) func(halogen.AuthorizationDenied) bool {
		return func(e halogen.AuthorizationDenied) bool {
			return e.Panel == "/admin" && e.Actor == fmt.Sprint(id[0]) && e.Method == method && e.Path == path
		}
	}

	viewer.Get("/admin/forge/posts/create").AssertForbidden()
	halogentest.AssertSecurityEvent(t, events, denied("GET", "/admin/forge/posts/create"))

	// A denied save goes back to its form with the denial as a toast, and
	// is still on the trail.
	viewer.From("/admin/forge/posts/create").WithoutRedirects().
		PostJSON("/admin/forge/posts", map[string]any{"title": "Not mine to write"}).
		AssertRedirect("/admin/forge/posts/create")
	halogentest.AssertSecurityEvent(t, events, denied("POST", "/admin/forge/posts"))
	record := "/admin/forge/posts/" + strconv.FormatInt(post.ID, 10)
	viewer.From(record+"/edit").WithoutRedirects().
		WithHeader("If-Match", "*").PatchJSON(record, map[string]any{"title": "Not mine to edit"}).
		AssertRedirect(record + "/edit")
	halogentest.AssertSecurityEvent(t, events, denied("PATCH", record))
	viewer.PostJSON(record+"/actions/publish", map[string]any{}).AssertForbidden()
	halogentest.AssertSecurityEvent(t, events, denied("POST", record+"/actions/publish"))

	if dispatched := events.Dispatched[halogen.AuthorizationDenied](); len(dispatched) != 4 {
		t.Errorf("the panel dispatched %d denials: %+v", len(dispatched), dispatched)
	}
}

func TestAnExportsDownloadAndAnImportAreOnTheTrail(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	events := eventtest.New(client)
	editor := tests.As(t, client, models.RoleEditor)
	id, err := model.Query[models.User]().WhereEq("role", models.RoleEditor).OrderBy("id").Pluck[int64](ctx, "id")
	if err != nil || len(id) == 0 {
		t.Fatal(id, err)
	}
	actor := fmt.Sprint(id[0])

	halogentest.ExportRows(t, editor, "/admin/forge/posts", halogentest.ExportChoice{Columns: []string{"title"}})
	halogentest.AssertSecurityEvent(t, events, func(e halogen.ExportDownloaded) bool {
		return e.Panel == "/admin" && e.Resource == "posts" && e.Actor == actor && e.File == ""
	})

	feed := "Title;Original URL\r\nAsync traits land;https://partner.example/async-traits\r\nTrait upcasting;https://partner.example/upcasting\r\n"
	halogentest.Import(editor.From("/admin/forge/posts"), "/admin/forge/posts", "feed.csv", []byte(feed), nil).
		AssertRedirect("/admin/forge/posts")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.ImportStarted) bool {
		return e.Panel == "/admin" && e.Resource == "posts" && e.Actor == actor && e.Rows == 2
	})
	halogentest.AssertSecurityEvent(t, events, func(e halogen.ImportEnded) bool {
		return e.Panel == "/admin" && e.Resource == "posts" && e.Actor == actor && e.End == halogen.ImportEndFinished && e.Written+e.Refused == 2
	})
}

func TestFailedLoginsFromOneAddressAreThrottledWhateverTheirLogin(t *testing.T) {
	client := tests.New(t)
	events := eventtest.New(client)
	guest := client.Client.NewBrowser()

	for i := range 5 {
		guest.PostJSON("/admin/login", map[string]any{"email": fmt.Sprintf("reader%d@example.com", i), "password": "guess"}).
			AssertStatus(http.StatusUnprocessableEntity)
	}
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool {
		return e.Panel == "/admin" && e.Login == "reader0@example.com" && e.IP != ""
	})
	// The sixth waits out the minute, even at an account with its right
	// password, since the address sprayed five others.
	guest.PostJSON("/admin/login", map[string]any{"email": "author@example.com", "password": "password"}).
		AssertStatus(http.StatusUnprocessableEntity)
	halogentest.AssertSecurityEvent(t, events, func(e halogen.Lockout) bool {
		return e.Login == "author@example.com"
	})
	if logged := events.Dispatched[halogen.LoggedIn](); len(logged) != 0 {
		t.Errorf("the throttled login logged in: %+v", logged)
	}
}

func TestStaffHearOnceOfAPasswordGuessedAtEitherLogin(t *testing.T) {
	client := tests.New(t)
	ctx := client.Context()
	notifications := notificationtest.New(client)
	author, moderator := tests.Staff(t, ctx, models.RoleAuthor), tests.Staff(t, ctx, models.RoleModerator)

	for _, guessed := range []struct{ path, email, ip, refusal string }{
		{"/login", author.Email, "203.0.113.7", "credentials"},
		{"/admin/login", moderator.Email, "203.0.113.8", "login details"},
		{"/login", "nobody@example.com", "203.0.113.9", "credentials"},
	} {
		guest := client.Client.NewBrowser().WithIP(guessed.ip)
		for range 5 {
			guest.PostJSON(guessed.path, map[string]any{"email": guessed.email, "password": "guess"}).
				AssertInvalidMessage("email", guessed.refusal)
		}
		// The right password waits too, and a second attempt sends no second warning.
		for range 2 {
			guest.PostJSON(guessed.path, map[string]any{"email": strings.ToUpper(guessed.email), "password": "password"}).
				AssertInvalidMessage("email", "again in")
		}
	}

	// Each reads the warning in their own language: the moderator in Vietnamese.
	warned := map[*models.User][2]string{author: {"203.0.113.7", "Your login was held off"}, moderator: {"203.0.113.8", "Đăng nhập của bạn đã bị tạm chặn"}}
	for member, warning := range warned {
		halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, member, func(n schema.Notification) bool {
			return n.Title == warning[1] && n.Body != nil && strings.Contains(*n.Body, warning[0])
		})
	}
	notifications.AssertSentTimes[*halogen.Notification](2)
}
