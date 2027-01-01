package panel

import (
	"testing"
	"time"

	"go.laravel.com/webtest"

	"demo/tests"
)

func TestSearchesOnAListKeepTheirUserLoggedIn(t *testing.T) {
	client := tests.New(t)
	author := client.Client.NewBrowser()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	// The header goes with each of the list's visits that the user starts.
	list := author.WithHeader("X-Halogen-Save-Session", "true").Get("/admin/forge/posts?search=async").AssertOK()
	for range 2 {
		client.Travel(20 * time.Minute)
		list.ReloadOnly("records").AssertOK().AssertInertia("Halogen/Resources/Index")
	}
}

func TestTheBellsPollsKeepNoIdleTabLoggedIn(t *testing.T) {
	client := tests.New(t)
	author := client.Client.NewBrowser()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	page := author.Get("/admin/forge").AssertOK()

	client.Travel(20 * time.Minute)
	page.ReloadOnly("unreadDatabaseNotificationsCount").AssertOK()
	client.Travel(20 * time.Minute)
	page.ReloadOnly("unreadDatabaseNotificationsCount").AssertUnauthorized()
}

func TestTheLoginAfterAnEndedSessionLeadsBackToThePage(t *testing.T) {
	client := tests.New(t)
	author := client.Client.NewBrowser().WithoutRedirects()
	login := map[string]string{"email": "author@example.com", "password": "password"}
	author.PostJSON("/admin/login", login).AssertRedirect("/admin")
	client.Travel(3 * time.Hour)
	author.Get("/admin/forge").AssertRedirect("/admin/login")
	author.PostJSON("/admin/login", login).AssertRedirect("http://example.com/admin/forge")
}

func TestASaveRefusedInAnEndedSessionPassesOnceTheUserLogsInAgain(t *testing.T) {
	client := tests.New(t)
	author := client.Client.NewBrowser().WithoutRedirects()
	login := map[string]string{"email": "author@example.com", "password": "password"}
	author.PostJSON("/admin/login", login).AssertRedirect("/admin")
	edit := "/admin/forge/posts/5/edit"
	author.Get(edit).AssertOK()

	client.Travel(3 * time.Hour)
	save := func() *webtest.Response {
		return author.WithHeader("X-Inertia", "true").From(edit).
			WithHeader("If-Match", "*").PatchBody("/admin/forge/posts/5", "application/json", []byte(`{"title":"TypeScript 6 at work"}`))
	}
	save().AssertUnauthorized()
	author.PostJSON("/admin/login", login).AssertRedirect("/admin")
	save().AssertRedirect(edit)
	author.Get(edit).AssertOK().AssertProp("record.title", "TypeScript 6 at work")
}
