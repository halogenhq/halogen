package halogen_test

import (
	"context"
	"net/url"
	"strings"
	"testing"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth/social"
	"go.laravel.com/laraveltest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/accounts"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/navigation"
)

// passwordless boots a panel whose colleagues log in with GitHub or with the company's own provider.
func passwordless(t *testing.T, env map[string]string) *laraveltest.Client {
	t.Helper()
	panel := halogen.NewPanel("beacon", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).LoginField("username").
		Profile(halogen.NewPage[emailChange]("Profile", letIn[colleague]).
			Form(func(c *emailChange) *form.Form {
				return form.New(
					form.NewTextInput(&c.Email).Required(),
					form.NewTextInput(&c.CurrentPassword).Password().CurrentPassword().RequiredWhen(form.Field(&c.Email).Eq("ada@example.com").Not()),
				)
			}).
			MountFunc(func(_ context.Context, user *colleague) (*emailChange, error) {
				return &emailChange{Email: user.Email}, nil
			}).
			SubmitFunc(func(context.Context, *colleague, emailChange) (*halogen.Notification, error) { return nil, nil })).
		PasswordConfirmation(15*time.Minute).
		UserMenuItems(navigation.NewActionMenuItem(action.NewPanelAction(logOutOtherDevices{}))).
		SocialLogin(accounts.NewProvider(social.GitHub), accounts.NewProvider("okta")).
		WithoutPasswordLogin()

	return laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{panel},
		Register: func(app *laravel.Registrar) error {
			app.SocialProvider("okta", social.OAuth2{
				AuthorizeURL: "https://acme.okta.example.com/authorize", TokenURL: "https://acme.okta.example.com/token",
				Scopes: []string{"openid"}, User: social.UserInfo("https://acme.okta.example.com/userinfo"),
				ClientID: "of-the-application", RedirectURI: "https://login.example.com/okta",
			})
			return nil
		},
		Users: []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(1, "ada")}})},
	}, laraveltest.Env(env))
}

func gitHubKeys() map[string]string {
	return map[string]string{"GITHUB_CLIENT_ID": "the-client", "GITHUB_CLIENT_SECRET": "a-secret"}
}

func comesFromGitHub(browser *webtest.Client) *webtest.Response {
	return browser.WithContext(func(ctx context.Context) context.Context {
		return social.Fake(ctx, social.GitHub, &social.Profile{ID: "1", Provider: social.GitHub})
	}).Get("/beacon/auth/github/callback")
}

func TestAPanelWithoutAPasswordLoginTakesNoPassword(t *testing.T) {
	client := passwordless(t, gitHubKeys()).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()

	page := browser.Get("/beacon/login").AssertOK().AssertPropMissing("form").AssertPropMissing("url").AssertProp("socialProviders.0.name", "github")
	if strings.Contains(page.Body, "<form") || !strings.Contains(page.Body, `data-halogen-shell="auth" data-halogen-auth-page`) {
		t.Errorf("the first paint isn't the outline of a page without a form:\n%s", page.Body)
	}
	if refused := logIn(browser, "beacon", "ada", "password", false); refused.Status != 404 && refused.Status != 405 {
		t.Errorf("a password gets the status %d", refused.Status)
	}
	browser.Get("/beacon").AssertRedirect("/beacon/login")

	comesFromGitHub(browser).AssertRedirect("/beacon")
	browser.Get("/beacon/profile").AssertOK().AssertProp("withoutPasswordLogin", true)
	if refused := browser.PutJSON("/beacon/password", map[string]any{"current_password": "password", "password": "another-password", "password_confirmation": "another-password"}); refused.Status != 404 && refused.Status != 405 {
		t.Errorf("a new password gets the status %d", refused.Status)
	}
}

func TestAPanelWithoutAPasswordLoginConfirmsByAnother(t *testing.T) {
	client := passwordless(t, gitHubKeys()).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects()
	const protected = "/beacon/user-menu/actions/log-out-other-devices"

	comesFromGitHub(browser).AssertRedirect("/beacon")
	browser.From("/beacon").PostJSON(protected, nil).AssertRedirect("/beacon")
	client.Travel(15 * time.Minute)
	browser.From("/beacon").PostJSON(protected, nil).AssertStatus(423)
	browser.Get("/beacon/confirm-password").AssertOK().AssertProp("hasPassword", false)
	for _, password := range []string{"password", ""} {
		halogentest.ConfirmPassword(browser, "/beacon", password).AssertInvalid("password")
	}
	browser.From("/beacon").PostJSON(protected, nil).AssertStatus(423)
}

func TestAPanelWithoutAPasswordLoginConfirmsWhatAFormAsksThePasswordFor(t *testing.T) {
	client := passwordless(t, gitHubKeys()).Freeze()
	browser := client.Client.NewBrowser().WithoutRedirects().WithHeader("Referer", "/beacon/profile")
	save := func(email string, more map[string]string) *webtest.Response {
		values := map[string]any{"email": email}
		for name, value := range more {
			values[name] = value
		}
		return browser.PatchJSON("/beacon/profile", values)
	}

	comesFromGitHub(browser).AssertRedirect("/beacon")
	if page := browser.Get("/beacon/profile").AssertOK(); strings.Contains(page.Body, "current_password") {
		t.Error("the profile asks for a password that the panel doesn't take")
	}
	save("new@example.com", nil).AssertRedirect("/beacon/profile")

	client.Travel(15 * time.Minute)
	for _, given := range []map[string]string{nil, {"current_password": ""}, {"current_password": "password"}} {
		save("new@example.com", given).AssertStatus(423)
	}
	save("ada@example.com", nil).AssertRedirect("/beacon/profile")
	browser.WithHeader("Precognition", "true").PatchJSON("/beacon/profile", map[string]any{"email": "new@example.com"}).AssertNoContent()
	browser.WithHeader("X-Inertia", "true").PatchJSON("/beacon/profile", map[string]any{"email": "new@example.com"}).AssertRedirect("/beacon/confirm-password")
}

func TestAPageConfirmsWithTheCurrentPasswordOfItsForm(t *testing.T) {
	page := halogen.NewPage[emailChange]("Email", letIn[colleague]).
		Form(func(c *emailChange) *form.Form {
			return form.New(form.NewTextInput(&c.Email), form.NewTextInput(&c.CurrentPassword).Password().CurrentPassword())
		}).
		SubmitFunc(func(ctx context.Context, _ *colleague, _ emailChange) (*halogen.Notification, error) {
			return nil, accounts.RequirePasswordConfirmation(ctx)
		})
	client := laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{halogen.NewPanel("admin", letIn[colleague]).Renderer(halogentest.NewFixtureRenderer()).LoginField("username").Pages(page)},
		Users:    []laravel.UserProvider{laravel.Users[colleague](&colleagues{rows: []*colleague{newColleague(1, "ada")}})},
	})
	browser := client.Client.NewBrowser().WithoutRedirects()
	logIn(browser, "admin", "ada", "password", false)

	for _, blank := range []map[string]any{{"email": "a"}, {"email": "a", "current_password": ""}, {"email": "a", "current_password": "wrong"}} {
		browser.PatchJSON("/admin/email", blank).AssertUnprocessable().AssertInvalid("current_password")
	}
	browser.PatchJSON("/admin/email", map[string]any{"email": "a", "current_password": "password"}).AssertRedirect("/admin/email")
}

func TestAPanelWithoutAPasswordLoginRefusesWhatNeedsOne(t *testing.T) {
	reset := accounts.NewRegistration(
		func(p *signUp) *form.Form { return form.New(form.NewTextInput(&p.Username)) },
		func(context.Context, signUp, string) (*user, error) { return nil, nil },
	)
	for want, panel := range map[string]*halogen.Panel[user]{
		"has no way to log in: add SocialLogin or PasskeyLogin":                   halogen.NewPanel("beacon", everyone),
		"resets a password that it never asks for: drop PasswordReset":            halogen.NewPanel("beacon", everyone).PasswordReset(),
		"asks for a password at the sign-up: drop Registration":                   halogen.NewPanel("beacon", everyone).Registration(reset),
		"never shows the form of its Login page: drop Login":                      halogen.NewPanel("beacon", everyone).Login(accounts.NewLogin[struct{}]()),
		"has no login page of its own: drop WithoutPasswordLogin or WithoutLogin": halogen.NewPanel("beacon", everyone).WithoutLogin(),
	} {
		if message := boot(t, panel.WithoutPasswordLogin()); !strings.Contains(message, "halogen: the beacon panel has WithoutPasswordLogin and "+want) {
			t.Errorf("the boot error doesn't say %q:\n%s", want, message)
		}
	}
}

func TestAProviderOfTheApplicationsReturnsToThePanel(t *testing.T) {
	for _, c := range []struct {
		env              map[string]string
		client, callback string
	}{
		{map[string]string{"OKTA_CLIENT_ID": "acme", "OKTA_CLIENT_SECRET": "secret"}, "acme", "/beacon/auth/okta/callback"},
		{map[string]string{"OKTA_CLIENT_ID": "acme"}, "of-the-application", "https://login.example.com/okta"},
	} {
		browser := passwordless(t, c.env).Client.NewBrowser().WithoutRedirects()
		sent := browser.Get("/beacon/auth/okta/redirect")
		location, err := url.Parse(sent.Header.Get("Location"))
		if err != nil || location.Host != "acme.okta.example.com" || location.Query().Get("client_id") != c.client {
			t.Fatalf("the button leads to %s", location)
		}
		if callback := location.Query().Get("redirect_uri"); !strings.HasSuffix(callback, c.callback) {
			t.Errorf("the provider returns the user to %s, not %s", callback, c.callback)
		}
	}
}
