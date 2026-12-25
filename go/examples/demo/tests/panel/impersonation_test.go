package panel

import (
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/crypt"
	"go.laravel.com/hash"
	"go.laravel.com/laraveltest"
	"go.laravel.com/model"
	"go.laravel.com/session"
	generator "go.laravel.com/urls"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/halogentest/conformance"

	"demo/models"
	"demo/policies"
	"demo/tests"
)

// The admin acts as the author in the browser that it returns.
func acting(t *testing.T, client *laraveltest.Client) *webtest.Client {
	t.Helper()
	browser := client.Client.NewBrowser().WithoutRedirects()
	as := conformance.ActAsFirst[models.User](t, client.Context(), "role")(browser, "admin")
	link := halogentest.ImpersonationURL(t, as.WithHeader("X-Inertia", "true").PostJSON("/admin/forge/staff/3/actions/impersonate", map[string]any{}))
	as.Get(link).AssertRedirect("/admin")
	halogentest.AssertImpersonating(t, browser.Get("/admin/forge").AssertOK(), "An Pham (Author)", "http://example.com/admin/impersonation")

	return browser
}

func change(t *testing.T, client *laraveltest.Client, values map[string]any) {
	t.Helper()
	if _, err := model.Query[models.User]().WhereEq("id", 1).Update(client.Context(), values); err != nil {
		t.Fatal(err)
	}
}

func TestAnImpersonationEndsOnceItsAdminChangesTheirPassword(t *testing.T) {
	client := tests.New(t)
	browser := acting(t, client)
	changed, err := hash.Make(client.Context(), "another password")
	if err != nil {
		t.Fatal(err)
	}
	change(t, client, map[string]any{"password": changed})

	browser.Delete("/admin/impersonation").AssertRedirect("/admin/login")
	browser.Get("/admin/forge").AssertRedirect("/admin/login")
}

func TestAnImpersonationEndsOnceItsAdminMayNoLongerImpersonate(t *testing.T) {
	client := tests.New(t)
	browser := acting(t, client)
	change(t, client, map[string]any{"role": models.RoleEditor})

	browser.Get("/admin/forge").AssertRedirect("/admin/login")
}

// Halogen 0.5.0 kept no fingerprint of the admin's password.
func TestStoppingAnImpersonationThatHoldsNoFingerprintLogsOut(t *testing.T) {
	client := tests.New(t)
	author := tests.Staff(t, client.Context(), models.RoleAuthor)
	keys, err := crypt.From(client.Context())
	if err != nil {
		t.Fatal(err)
	}
	signed := hmac.New(sha256.New, keys.Keys()[0])
	signed.Write([]byte(author.Password))
	browser := client.WithSession(map[string]any{
		session.UserIDKey:       author.AuthIdentifier(),
		"_auth.web.fingerprint": hex.EncodeToString(signed.Sum(nil)),
		"halogen.impersonator":  map[string]any{"Panel": "/admin", "Actor": "1", "Target": author.AuthIdentifier()},
	}).WithoutRedirects()

	halogentest.AssertImpersonating(t, browser.Get("/admin/forge").AssertOK(), "An Pham (Author)", "http://example.com/admin/impersonation")
	browser.Delete("/admin/impersonation").AssertRedirect("/admin")
	browser.Get("/admin/forge").AssertRedirect("/admin/login")
}

func TestAnImpersonationLinkOpensForTheAdminWhoRanItsActionAlone(t *testing.T) {
	client := tests.New(t)
	as := conformance.ActAsFirst[models.User](t, client.Context(), "role")(client.Client.NewBrowser().WithoutRedirects(), "admin")
	link := halogentest.ImpersonationURL(t, as.WithHeader("X-Inertia", "true").PostJSON("/admin/forge/staff/3/actions/impersonate", map[string]any{}))
	other := tests.Hire(t, client.Context(), models.RoleAdmin, "minh.vo@theforge.example")

	tests.AsUser(client, other).Get(link).AssertForbidden()
	as.Get(link).AssertRedirect("/admin")
}

// The desk asks for no second factor, and the magazine's panel asks its admins for theirs.
func TestAnImpersonationPassesNoSecondFactorOfAnotherPanel(t *testing.T) {
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		renderer := halogentest.NewFixtureRenderer()
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("desk", policies.ViewPanel).Renderer(renderer).Impersonation())
	}))
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/desk/login", map[string]any{"email": "test@example.com", "password": "password"}).AssertRedirect("/desk")
	browser.Get("/admin/forge").AssertRedirect("/admin/multi-factor-authentication/challenge")
	link, err := generator.TemporarySignedURL(client.Context(), "/desk/impersonation/3", time.Minute, map[string][]string{"by": {"1"}})
	if err != nil {
		t.Fatal(err)
	}
	browser.Get(link).AssertRedirect("/desk")
	browser.Get("/desk").AssertOK()
	browser.Delete("/desk/impersonation").AssertRedirect("/desk")

	browser.Get("/admin/forge").AssertRedirect("/admin/multi-factor-authentication/challenge")
}

func TestAnImpersonationEndsInEachPanelOnceItsAdminMayNoLongerOpenTheOneThatItStartedIn(t *testing.T) {
	panels, isOpen := halogen.For[models.User](), true
	view := func() auth.Ability[models.User] {
		return func(ctx context.Context, user *models.User) error {
			return auth.Allow(panels.CurrentPanel(ctx).ID() == "desk" && (isOpen || !user.IsAdmin()))
		}
	}
	client := tests.New(t, laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		renderer := halogentest.NewFixtureRenderer()
		options.Packages = append(options.Packages, renderer, halogen.NewPanel("desk", view).Renderer(renderer).Impersonation())
	}))
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.PostJSON("/desk/login", map[string]any{"email": "test@example.com", "password": "password"}).AssertRedirect("/desk")
	link, err := generator.TemporarySignedURL(client.Context(), "/desk/impersonation/3", time.Minute, map[string][]string{"by": {"1"}})
	if err != nil {
		t.Fatal(err)
	}
	browser.Get(link).AssertRedirect("/desk")
	halogentest.AssertImpersonating(t, browser.Get("/admin/forge").AssertOK(), "An Pham (Author)", "http://example.com/desk/impersonation")

	isOpen = false
	browser.Get("/admin/forge").AssertRedirect("/admin/login")
	browser.Get("/desk").AssertRedirect("/desk/login")
}
