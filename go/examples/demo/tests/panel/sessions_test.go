package panel

import (
	"testing"
	"time"

	"demo/tests"
)

func TestTheBellsPollsKeepNoIdleTabLoggedIn(t *testing.T) {
	client := tests.New(t)
	author := client.Client.NewBrowser()
	author.PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).AssertRedirect("/admin")
	page := author.Get("/admin/forge").AssertOK()

	client.Travel(70 * time.Minute)
	page.ReloadOnly("unreadDatabaseNotificationsCount").AssertOK()
	client.Travel(70 * time.Minute)
	// The page loads whole, so that the login leads back to it.
	page.ReloadOnly("unreadDatabaseNotificationsCount").AssertConflict().AssertHeader("X-Inertia-Location", "http://example.com/admin/forge")
	author.WithoutRedirects().Get("/admin/forge").AssertRedirect("/admin/login")
	author.WithoutRedirects().PostJSON("/admin/login", map[string]string{"email": "author@example.com", "password": "password"}).
		AssertRedirect("http://example.com/admin/forge")
}
