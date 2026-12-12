// Package tests holds the test of the Go edition's page "Require verified
// email addresses" (docs/go/users-and-access/email-verification.md).
package tests

import (
	"net/url"
	"os"
	"testing"

	"go.laravel.com/auth"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/mailtest"
	"go.laravel.com/model"

	"shop/docs/users-and-access/email-verification/bootstrap"
	"shop/models"
)

// newMember returns a member of the team who hasn't verified their address,
// and logs in with the password "password".
func newMember(t *testing.T, client *laraveltest.Client) models.User {
	t.Helper()
	password, err := hash.Make(client.Context(), "password")
	if err != nil {
		t.Fatal(err)
	}
	member := models.User{Name: "Lucia Gomez", Email: "lucia@example.com", Password: password, Role: models.RoleStaff}
	if err := model.Create(client.Context(), &member); err != nil {
		t.Fatal(err)
	}

	return member
}

// #region users-and-access/email-verification/6
func TestAMemberOpensThePanelOnceTheirAddressIsVerified(t *testing.T) {
	client := start(t)
	mail := mailtest.New(client)
	member := newMember(t, client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/admin/login", map[string]any{"email": member.Email, "password": "password"}).AssertRedirect("/admin")

	browser.Get("/admin").AssertRedirect("/admin/verify-email")
	browser.WithHeader("Accept", "application/json").Get("/admin").AssertForbidden()
	browser.WithHeader("Referer", "/admin/verify-email").PostJSON("/admin/verify-email", map[string]any{}).
		AssertRedirect("/admin/verify-email")

	links := mail.Queued[auth.VerificationEmail]()
	if len(links) != 1 {
		t.Fatalf("%d verification links are queued", len(links))
	}
	link, err := url.Parse(links[0].Mailable.URL)
	if err != nil {
		t.Fatal(err)
	}
	browser.Get(link.Path + "?" + link.RawQuery).AssertRedirect("/admin/verify-email")
	browser.Get("/admin/verify-email").AssertRedirect("/admin")
	browser.Get("/admin").AssertOK()
}

// start starts the application of the page on Shop's seed.
func start(t *testing.T) *laraveltest.Client {
	env := map[string]string{"APP_ENV": "testing"}
	if os.Getenv("DATABASE_URL") == "" {
		env["DATABASE_URL"] = "sqlite::memory:"
	}

	return laraveltest.New(t, bootstrap.Options(), laraveltest.Env(env), laraveltest.RefreshDatabase, laraveltest.SeedOnce("database"))
}
