package samples

import (
	"context"
	"net/url"
	"slices"
	"strings"
	"testing"

	laravel "go.laravel.com"
	"go.laravel.com/auth/social"
	"go.laravel.com/eventtest"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/halogentest"

	sociallogin "shop/docs/users-and-access/social-login/admin"
	"shop/tests"
)

func TestOnlyVerifiedTeamAddressesSignIn(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{
		"GITHUB_CLIENT_ID": "test", "GITHUB_CLIENT_SECRET": "test",
	}), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{sociallogin.Panel()}
	}))
	events := eventtest.New(client)
	browser := client.Client.NewBrowser().WithoutRedirects()
	browser.Get("/admin/login").AssertOK().AssertProp("socialProviders.0.label", "GitHub").
		AssertProp("socialProviders.0.url", "http://example.com/admin/auth/github/redirect")
	browser.Get("/admin/auth/google/redirect").AssertNotFound()
	const callback = "/admin/auth/github/callback"
	browser.WithContext(func(ctx context.Context) context.Context {
		return social.FakeDenied(ctx, social.GitHub)
	}).Get(callback).AssertRedirect("/admin/login")
	if len(events.Dispatched[halogen.LoginFailed]()) != 0 {
		t.Fatal("cancellation counted as a failed login")
	}
	signIn := func(email string, verified bool) *webtest.Response {
		return browser.WithContext(func(ctx context.Context) context.Context {
			return social.Fake(ctx, social.GitHub, &social.Profile{ID: "42", Email: email, EmailVerified: verified})
		}).Get(callback)
	}
	signIn("staff@example.com", false).AssertRedirect("/admin/login")
	signIn("unknown@example.test", true).AssertRedirect("/admin/login")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoginFailed) bool { return e.Login == "github:42" })
	signIn("staff@example.com", true).AssertRedirect("/admin")
	browser.Get("/admin").AssertOK().AssertProp("auth.user.name", "Sam Rivera")
	halogentest.AssertSecurityEvent(t, events, func(e halogen.LoggedIn) bool { return e.Actor == "2" })
}

func TestWorkAccountButtons(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{
		"MICROSOFT_CLIENT_ID": "test", "MICROSOFT_CLIENT_SECRET": "test",
	}), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{sociallogin.WorkPanel()}
		options.Register = func(app *laravel.Registrar) error {
			app.SocialProvider("gitlab", social.OAuth2{
				AuthorizeURL: "https://gitlab.example.com/oauth/authorize",
				TokenURL:     "https://gitlab.example.com/oauth/token",
				Scopes:       []string{"openid", "profile"},
				ClientID:     "test", ClientSecret: "test",
				User: social.UserInfo("https://gitlab.example.com/oauth/userinfo"),
			})
			return nil
		}
	}))
	client.Get("/admin/login").AssertOK().AssertProp("socialProviders.0.label", "Shop account").
		AssertProp("socialProviders.0.icon", "key-round").AssertProp("socialProviders.1.label", "GitLab")
	redirect := client.WithoutRedirects().Get("/admin/auth/gitlab/redirect").
		AssertRedirectContains("https://gitlab.example.com/oauth/authorize")
	location, err := url.Parse(redirect.Header.Get("Location"))
	if err != nil {
		t.Fatal(err)
	}
	if !slices.Contains(strings.Fields(location.Query().Get("scope")), "read_user") {
		t.Fatal("missing read_user scope")
	}
}

func TestGoogleAsksWhichAccountLogsIn(t *testing.T) {
	client := tests.New(t, laraveltest.Env(map[string]string{
		"GOOGLE_CLIENT_ID": "test", "GOOGLE_CLIENT_SECRET": "test",
	}), laraveltest.OptionFunc(func(_ testing.TB, options *laravel.Options) {
		options.Packages = []laravel.Package{sociallogin.AccountPanel()}
	}))
	client.WithoutRedirects().Get("/admin/auth/google/redirect").AssertRedirectContains("prompt=select_account")
}
